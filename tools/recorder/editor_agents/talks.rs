//! Whole conversations between plugins, red's editor and Codex, for `red/editor/fixtures/agent_talks.jsonl`. The editor and
//! red's side of Codex are the real ones. The recorder plays the plugins and the app-server.
//!
//! Each line is `[[step, heard, frames, state], ...]`. A step is `["ask", name, ...]` for a request of a plugin, `["message", …]`
//! from the app-server, or `["end", status, words on stderr]`. After it come what plugins heard, as `[topic, payload]`, the
//! requests that red sent to the app-server, and the state of the editor, where a conversation that didn't change is null.
//! `HERE` is the current folder, `turn1` red's first turn.
use std::{cell::RefCell, collections::BTreeMap, path::PathBuf, time::Duration};

use serde_json::{json, Value};

use super::{pick, Buffer, Config, Editor, Random, Theme};
use crate::{
    agent_backend::types::{ModelQuery, ModelSelection, SessionPreviewRequest, SessionQuery, SessionScope},
    editor::RenderBuffer,
    plugin::{host::PluginRequest, Runtime},
    recorder::providers::wire::{Wire, PATIENCE},
};

const TALKS: usize = 60;
const STEPS: usize = 24;
/// Where `state` has the conversation.
const CONVERSATION: usize = 3;

thread_local! { static HEARD: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) } }

/// `copy-agents` puts calls of this where the editor notifies plugins.
pub fn hear(topic: &str, payload: &Value) { HEARD.with(|heard| heard.borrow_mut().push(json!([topic, payload]))) }

pub async fn talks() -> anyhow::Result<Vec<Value>> {
    let home = std::env::temp_dir().join(format!("red-talks-{}", std::process::id()));
    let mut rows = Vec::new();
    for number in 0..TALKS {
        let folder = home.join(number.to_string());
        let mut talk = Talk::new(folder.clone(), Random(5000 + number as u64))?;
        let mut steps = Vec::new();
        for _ in 0..STEPS {
            let step = talk.next_step();
            talk.take(&step).await.map_err(|error| error.context(format!("talk {number} at {step}")))?;
            let heard = HEARD.with(|heard| std::mem::take(&mut *heard.borrow_mut()));
            let frames = std::mem::take(&mut talk.frames);
            steps.push(json!([step, heard, frames, talk.state()]));
        }
        talk.editor.agent_manager.agents_mut().shutdown();
        rows.push(talk.shown(json!(steps)));
        std::fs::remove_dir_all(&folder)?;
    }
    Ok(rows)
}

struct Talk {
    random: Random,
    editor: Editor,
    runtime: Runtime,
    buffer: RenderBuffer,
    wire: Wire,
    signed_in: bool,
    barriers: u64,
    /// Requests of red that the app-server hasn't answered.
    open: Vec<Value>,
    frames: Vec<Value>,
    /// How many frames came at all, to see when red has nothing more to say.
    seen: usize,
    /// Every conversation that exists, with its running turn.
    threads: BTreeMap<String, Option<String>>,
    named: usize,
    asked: i64,
    known: Value,
    /// Red's own turns. Their random numbers get replaced.
    turns: Vec<String>,
}

impl Talk {
    fn new(folder: PathBuf, random: Random) -> anyhow::Result<Self> {
        let wire = Wire::new(&folder, "codex-cli 0.150.0")?;
        let mut config = Config::default();
        config.agent.command = Some(wire.program.display().to_string());
        // Without the question about the workspace, which has a test of its own.
        config.agent.native_codex = false;
        config.agent.follow_tool_calls = random.0 % 2 == 1;
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let buffer = Buffer::new(None, "one\ntwo\n".into());
        let mut editor = Editor::with_size(lsp, 80, 24, config, Theme::default(), vec![buffer])?;
        editor.test_disable_terminal_output();
        Ok(Self {
            random, editor, runtime: Runtime::new(), buffer: RenderBuffer::new(80, 24, &crate::theme::Style::default()), wire,
            signed_in: false, barriers: 0, open: vec![], frames: vec![], seen: 0, threads: BTreeMap::new(), named: 0, asked: 0,
            known: Value::Null, turns: vec![],
        })
    }

    fn state(&mut self) -> Value {
        let manager = &self.editor.agent_manager;
        let mut state = json!([
            manager.root(), self.editor.last_error, manager.queued_prompt_count(), manager.conversation_snapshot(), manager.next_model(),
            manager.is_running(), self.editor.statusline_agent_activity(),
        ]);
        let conversation = state[CONVERSATION].take();
        if conversation != self.known {
            // Null means "as before", so a conversation that's gone needs another word.
            state[CONVERSATION] = if conversation.is_null() { json!("none") } else { conversation.clone() };
            self.known = conversation;
        }
        state
    }

    fn shown(&self, value: Value) -> Value {
        let mut text = value.to_string().replace(&*std::env::current_dir().unwrap().to_string_lossy(), "HERE");
        for (number, turn) in self.turns.iter().enumerate() { text = text.replace(turn, &format!("turn{}", number + 1)) }
        serde_json::from_str(&text).unwrap()
    }

    // What red does.

    async fn take(&mut self, step: &Value) -> anyhow::Result<()> {
        match step[0].as_str().unwrap() {
            "ask" => {
                let request = self.request(step);
                self.runtime.send_request(request);
            }
            "message" => self.wire.send(&step[1])?,
            _ => {
                self.wire.end(step[1].as_u64().unwrap() as u8, step[2].as_str().unwrap())?;
                let began = std::time::Instant::now();
                while !self.editor.agent_manager.has_ended() {
                    anyhow::ensure!(began.elapsed() < PATIENCE, "red doesn't notice the end");
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
                while let Some(frame) = self.wire.try_frame() { let _ = frame; }
                self.wire.renew()?;
                self.signed_in = false;
                self.open.clear();
                self.threads.values_mut().for_each(|turn| *turn = None);
            }
        }
        // The editor's turns and red's answers go back and forth until both are quiet.
        let mut quiet = 0;
        while quiet < 2 {
            let before = (self.seen, HEARD.with(|heard| heard.borrow().len()));
            self.settle().await?;
            self.editor.service_background(&mut self.buffer, &mut self.runtime).await?;
            self.settle().await?;
            quiet = if before == (self.seen, HEARD.with(|heard| heard.borrow().len())) { quiet + 1 } else { 0 };
        }
        HEARD.with(|heard| {
            for note in heard.borrow_mut().iter_mut() {
                if note[1].get("elapsed_ms").is_some() { note[1]["elapsed_ms"] = json!(0) }
                if note[0] == "agent:turn_started" { self.turns.push(note[1]["turn_id"].as_str().unwrap().into()) }
            }
        });
        self.turns.dedup();
        Ok(())
    }

    /// Waits until red has read everything and written what it wants.
    async fn settle(&mut self) -> anyhow::Result<()> {
        let mut quiet = 0;
        while quiet < 2 {
            tokio::time::sleep(Duration::from_millis(2)).await;
            if !self.editor.agent_manager.is_running() || self.editor.agent_manager.has_ended() { return Ok(()) }
            let before = self.seen;
            if !self.signed_in { self.sign_in().await? }
            self.pass_barrier().await?;
            quiet = if before == self.seen { quiet + 1 } else { 0 };
        }
        Ok(())
    }

    async fn sign_in(&mut self) -> anyhow::Result<()> {
        let hello = self.wire.frame().await?.unwrap();
        self.wire.send(&json!({"id": hello["id"], "result": {"userAgent": "codex/0.150.0 (test)"}}))?;
        anyhow::ensure!(self.wire.frame().await?.unwrap()["method"] == "initialized", "a new handshake");
        let account = self.wire.frame().await?.unwrap();
        self.wire.send(&json!({"id": account["id"], "result": {"account": {"type": "test"}, "requiresOpenaiAuth": true}}))?;
        self.signed_in = true;
        self.seen += 1;
        Ok(())
    }

    /// Red answers messages in order, also one that it doesn't know.
    async fn pass_barrier(&mut self) -> anyhow::Result<()> {
        self.barriers += 1;
        let mark = format!("barrier{}", self.barriers);
        self.wire.send(&json!({"id": mark, "method": "recorder/barrier"}))?;
        loop {
            let Some(frame) = self.wire.frame().await? else { return Ok(()) };
            if frame["id"] == mark.as_str() { return Ok(()) }
            self.seen += 1;
            match frame["method"].as_str() {
                // The same answers each time, so they aren't steps.
                Some("config/read") => self.wire.send(&json!({"id": frame["id"], "result": {"config": {"mcp_servers": {}}}}))?,
                Some("configRequirements/read") => self.wire.send(&json!({"id": frame["id"], "result": {"requirements": null}}))?,
                Some(_) => {
                    self.frames.push(short(&frame));
                    self.open.push(frame);
                }
                None => {}
            }
        }
    }

    fn request(&mut self, step: &Value) -> PluginRequest {
        let text = |index: usize| step[index].as_str().unwrap().to_string();
        let folder = || PathBuf::from(text(2));
        let request_id = crate::plugin::RequestId::from_raw(self.asked);
        match step[1].as_str().unwrap() {
            "submit" => PluginRequest::AgentSubmit { text: text(2), transcript: text(3) },
            "stop" => PluginRequest::AgentStop,
            "send queued" => PluginRequest::AgentSendQueued { transcript: text(2) },
            "discard queued" => PluginRequest::AgentDiscardQueued,
            "reset" => PluginRequest::AgentReset { start: step[2] == true },
            "prepare" => PluginRequest::AgentPrepare,
            "resolve" => PluginRequest::AgentResolveInterruption { choice: text(2), transcript: text(3) },
            "new" => PluginRequest::AgentNewSession { cwd: folder() },
            "resume" => PluginRequest::AgentResumeSession { cwd: folder(), session_id: text(3) },
            "switch" => PluginRequest::AgentSwitchSession { cwd: folder(), session_id: text(3), resume: step[4] == true },
            "prompt" => PluginRequest::AgentPromptWithContext { session_id: text(2), text: text(3), uri: "file:///a.rs".into(), context: "fn a() {}\n".into() },
            "cancel" => PluginRequest::AgentCancel { session_id: text(2) },
            "close" => PluginRequest::AgentCloseSession { session_id: text(2) },
            "archive" => PluginRequest::AgentArchiveSession { session_id: text(2) },
            "forget" => PluginRequest::AgentForgetSession { session_id: text(2) },
            "models" => PluginRequest::AgentModelRequest { request_id, request: ModelQuery::List },
            "default model" => PluginRequest::AgentModelRequest {
                request_id, request: ModelQuery::ReadDefault { cwd: crate::utils::get_workspace_path() },
            },
            "set model" => PluginRequest::AgentModelRequest {
                request_id, request: ModelQuery::Set { session_id: text(2), selection: ModelSelection { model: text(3), effort: Some("high".into()) } },
            },
            "sessions" => PluginRequest::AgentSessionRequest {
                request_id, request: SessionQuery { cwd: folder(), scope: SessionScope::All, query: String::new(), exclude_session_id: None, search_contents: false },
            },
            "preview" => PluginRequest::AgentSessionPreview { request_id, request: SessionPreviewRequest { cwd: folder(), session_id: text(3) } },
            other => panic!("no request {other}"),
        }
    }

    // What the user and the app-server do next.

    fn chance(&mut self, one_in: usize) -> bool { self.random.below(one_in) == 0 }

    fn name(&mut self, kind: &str) -> String {
        self.named += 1;
        format!("{kind}{}", self.named)
    }

    /// Mostly the conversation of the pane.
    fn session(&mut self) -> String {
        let current = self.known["thread_id"].as_str().map(str::to_string);
        if self.chance(6) { return pick(&mut self.random, &["ghost", "saved1"]).into() }
        let any: Vec<String> = self.threads.keys().cloned().collect();
        match current {
            Some(current) if !self.chance(5) => current,
            _ if !any.is_empty() => pick(&mut self.random, &any),
            _ => "ghost".into(),
        }
    }

    fn next_step(&mut self) -> Value {
        if !self.open.is_empty() && self.random.below(10) < 7 {
            let request = self.open.remove(0);
            return json!(["message", self.answer(&request)]);
        }
        let running = self.threads.iter().any(|(_, turn)| turn.is_some());
        if running && self.random.below(10) < 6 { return json!(["message", self.speech()]) }
        if self.editor.agent_manager.is_running() && self.chance(9) {
            return json!(["end", self.random.below(2) * 7, pick(&mut self.random, &["", "it broke\n"])]);
        }
        self.wish()
    }

    fn wish(&mut self) -> Value {
        let transcript = pick(&mut self.random, &["You: hi\nAgent: hello\n", ""]);
        let session = self.session();
        // Another folder than the one where the agent runs is an error.
        let folder = if self.chance(12) { "/".to_string() } else { std::env::current_dir().unwrap().to_string_lossy().into_owned() };
        self.asked += 1;
        if self.chance(6) {
            // Also puts a conversation away whose turn still runs.
            let busy: Vec<String> = self.threads.iter().filter(|(_, turn)| turn.is_some()).map(|(thread, _)| thread.clone()).collect();
            if !busy.is_empty() { return json!(["ask", pick(&mut self.random, &["forget", "archive"]), pick(&mut self.random, &busy)]) }
        }
        match self.random.below(32) {
            0..=8 => json!(["ask", "submit", pick(&mut self.random, &["fix it", "and test é\nit"]), transcript]),
            9 | 10 => json!(["ask", "stop"]),
            11 => json!(["ask", "send queued", transcript]),
            12 => json!(["ask", "discard queued"]),
            13 => json!(["ask", "reset", self.chance(2)]),
            14 => json!(["ask", "prepare"]),
            15..=17 => json!(["ask", "resolve", pick(&mut self.random, &["retry", "continue", "dismiss", "what"]), transcript]),
            18 => json!(["ask", "new", folder]),
            19 => json!(["ask", "resume", folder, session]),
            20 | 21 => json!(["ask", "switch", folder, pick(&mut self.random, &["saved1", "saved2"]), self.chance(2)]),
            22 | 23 => json!(["ask", "prompt", session, "directly"]),
            24 => json!(["ask", "cancel", session]),
            25 => json!(["ask", "close", session]),
            26 => json!(["ask", pick(&mut self.random, &["forget", "archive"]), session]),
            27 | 30 | 31 => match self.random.below(3) {
                0 => json!(["ask", "models"]),
                1 => json!(["ask", "default model"]),
                // Without a conversation, red answers at once, and the recorder doesn't hear that.
                _ if self.known.is_null() => json!(["ask", "models"]),
                _ => json!(["ask", "set model", self.known["thread_id"], pick(&mut self.random, &["gpt-a", "gpt-b"])]),
            },
            28 => json!(["ask", "sessions", folder]),
            _ => json!(["ask", "preview", folder, session]),
        }
    }

    fn answer(&mut self, request: &Value) -> Value {
        let id = request["id"].clone();
        let params = &request["params"];
        let method = request["method"].as_str().unwrap();
        let fails = match method { "turn/interrupt" => 3, "thread/start" => 10, "turn/start" => 9, _ => 5 };
        if self.chance(fails) { return json!({"id": id, "error": {"code": -1, "message": "it broke"}}) }
        let thread = params["threadId"].as_str().unwrap_or_default().to_string();
        let result = match method {
            "thread/start" => {
                let thread = self.name("thread");
                self.threads.insert(thread.clone(), None);
                let mut result = json!({"thread": {"id": thread}});
                if self.chance(2) { result["model"] = json!("gpt-a") }
                result
            }
            "thread/resume" => {
                self.threads.insert(thread.clone(), None);
                json!({"thread": {"id": thread, "turns": self.history()}})
            }
            "thread/read" => json!({"thread": {"id": thread, "turns": self.history()}}),
            "thread/turns/list" => json!({"data": self.history(), "nextCursor": null}),
            "turn/start" => {
                let turn = self.name("codex-turn");
                self.threads.insert(thread, Some(turn.clone()));
                json!({"turn": {"id": turn}})
            }
            "model/list" => json!({"data": [{"id": "gpt-a", "model": "gpt-a", "displayName": "A"}], "nextCursor": null}),
            "thread/list" => json!({"data": [], "nextCursor": null}),
            _ => json!({}),
        };
        json!({"id": id, "result": result})
    }

    fn history(&mut self) -> Value {
        let count = self.random.below(3);
        Value::Array((0..count).map(|_| {
            let (turn, question, answer) = (self.name("old"), self.name("item"), self.name("item"));
            json!({"id": turn, "items": [
                {"type": "userMessage", "id": question, "content": [{"type": "text", "text": "earlier"}]}, {"type": "agentMessage", "id": answer, "text": "done"},
            ]})
        }).collect())
    }

    /// Something that a running turn says.
    fn speech(&mut self) -> Value {
        let running: Vec<(String, String)> = self.threads.iter().filter_map(|(thread, turn)| Some((thread.clone(), turn.clone()?))).collect();
        let (thread, turn) = pick(&mut self.random, &running);
        match self.random.below(9) {
            0..=2 => json!({"method": "item/agentMessage/delta", "params": {
                "threadId": thread, "turnId": turn, "itemId": "m1", "delta": pick(&mut self.random, &["Hel", "lo\n", "é"]),
            }}),
            3 => json!({"method": "item/completed", "params": {"threadId": thread, "turnId": turn, "item": {"type": "agentMessage", "id": "m1", "text": "Hello\n"}}}),
            4 => json!({"method": "item/started", "params": {"threadId": thread, "turnId": turn, "item": {"type": "reasoning", "id": "r1"}}}),
            _ => {
                self.threads.insert(thread.clone(), None);
                let status = pick(&mut self.random, &["completed", "completed", "completed", "interrupted", "failed", "odd"]);
                json!({"method": "turn/completed", "params": {"threadId": thread, "turn": {"id": turn, "status": status, "error": {"message": "no luck"}}}})
            }
        }
    }
}

/// The parts of a request that depend on the editor.
fn short(frame: &Value) -> Value {
    let params = &frame["params"];
    let mut told = json!({"id": frame["id"], "method": frame["method"]});
    for key in ["threadId", "turnId", "cwd", "model", "effort", "input"] {
        if params.get(key).is_some_and(|value| !value.is_null()) { told[key] = params[key].clone() }
    }
    told
}
