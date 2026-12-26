//! What the editor and the app-server do next in a random conversation. Mostly what a real one would, and sometimes not.
use std::{collections::HashMap, path::Path, time::Duration};

use serde_json::{json, Value};
use uuid::Uuid;

use super::{super::super::{agents::images, Random}, Policy, Session, NOW};
use crate::{
    agent_backend::{backend::*, ids::*, types::*},
    config::AgentCodexFeature,
};

const SESSIONS: usize = 320;
/// From this one on, prompts bring pictures and Codex shows some. A prompt then has a list of them at its end.
const PICTURES: usize = 260;

pub async fn sessions(work: &Path) -> anyhow::Result<Vec<Value>> {
    let mut rows = vec![];
    for number in 0..SESSIONS {
        let random = Random(9000 + number as u64);
        rows.push(conversation(work, number, random).await.map_err(|error| error.context(format!("conversation {number}")))?);
    }
    Ok(rows)
}

#[derive(Clone, Copy, PartialEq)]
enum Kind { Agent, Inline, Commit }

/// What the stand-in and the editor remember.
struct Script {
    random: Random,
    session: Session,
    steps: Vec<Value>,
    /// red's requests without an answer yet.
    open: Vec<Value>,
    threads: Vec<(String, Kind)>,
    /// The turn that each thread runs, as the app-server calls it.
    running: HashMap<String, String>,
    /// red's turn of each thread.
    sent: HashMap<String, u64>,
    turns: u64,
    named: u64,
    asked: i64,
    native: bool,
    pictures: bool,
    /// Calls of tools that a thread may still answer to.
    approvals: Vec<(String, Value)>,
}

async fn conversation(work: &Path, number: usize, mut random: Random) -> anyhow::Result<Value> {
    use AgentCodexFeature::*;
    let native = random.below(2) == 0;
    let policy = Policy {
        native, sensitive: random.below(4) == 0,
        servers: if random.below(2) == 0 { vec!["docs".into()] } else { vec![] },
        features: [Apps, Connectors, Plugins, RemotePlugin, SkillMcpDependencyInstall, OrchestratorMcp].into_iter().filter(|_| random.below(3) == 0).collect(),
    };
    let mut session = Session::new(work, &format!("session{number}"), &policy)?;
    session.sign_in().await?;
    let mut script = Script {
        random, session, steps: vec![], open: vec![], threads: vec![], running: HashMap::new(), sent: HashMap::new(),
        turns: 0, named: 0, asked: 0, native, pictures: number >= PICTURES, approvals: vec![],
    };
    // Half of them start with a conversation that works, so that the rest has something to talk about.
    if number % 4 > 0 { script.open_conversation(number).await? }
    let length = 15 + script.random.below(45);
    for _ in 0..length {
        if script.session.over { break }
        script.step().await?;
    }
    script.session.backend.shutdown();
    Ok(json!({"policy": policy.told(), "steps": script.steps}))
}

impl Script {
    fn chance(&mut self, one_in: usize) -> bool { self.random.below(one_in) == 0 }

    fn pick<'a, T: ?Sized>(&mut self, choices: &[&'a T]) -> &'a T { choices[self.random.below(choices.len())] }

    fn one_of(&mut self, mut choices: Vec<Value>) -> Value {
        let index = self.random.below(choices.len());
        choices.swap_remove(index)
    }

    async fn note(&mut self, step: Value, refused: Option<String>) -> anyhow::Result<()> {
        let mut noted = self.session.note(step).await?;
        if let Some(message) = refused { noted["refused"] = self.session.shown(json!(message)) }
        for frame in noted["frames"].as_array().into_iter().flatten() {
            if frame.get("method").is_some() { self.open.push(frame.clone()) }
        }
        self.steps.push(noted);
        Ok(())
    }

    async fn tell(&mut self, message: Value) -> anyhow::Result<()> {
        self.session.wire.send(&message)?;
        self.note(json!(["message", message]), None).await
    }

    async fn open_conversation(&mut self, number: usize) -> anyhow::Result<()> {
        match number % 8 {
            1 | 2 | 3 | 5 => self.command_new(false).await?,
            6 => self.command_inline().await?,
            _ => self.command_restore().await?,
        }
        for _ in 0..6 {
            if self.open.is_empty() { break }
            let request = self.open.remove(0);
            let answer = self.answer_to(&request, true);
            self.tell(answer).await?;
        }
        if self.threads.last().is_some_and(|(_, kind)| *kind == Kind::Agent) {
            let thread = self.threads.last().unwrap().0.clone();
            self.command_prompt(Some(thread)).await?;
            if let Some(request) = self.open.pop() {
                let answer = self.answer_to(&request, true);
                self.tell(answer).await?;
            }
        }
        Ok(())
    }

    async fn step(&mut self) -> anyhow::Result<()> {
        if !self.open.is_empty() && self.random.below(10) < 6 {
            let index = if self.chance(4) { self.random.below(self.open.len()) } else { 0 };
            let request = self.open.remove(index);
            let good = self.random.below(8) > 0;
            let answer = self.answer_to(&request, good);
            return self.tell(answer).await;
        }
        if !self.session.held.is_empty() && self.random.below(10) < 4 { return self.answer_tool().await }
        if self.running.is_empty() && !self.chance(6) { return self.start_work().await }
        if self.random.below(10) < 2 { return self.command().await }
        self.speak().await
    }

    /// Something that leads to a turn, because little happens without one.
    async fn start_work(&mut self) -> anyhow::Result<()> {
        let idle = self.threads.iter().find(|(id, kind)| *kind == Kind::Agent && !self.sent.contains_key(id)).map(|(id, _)| id.clone());
        match (idle, self.random.below(8)) {
            (Some(thread), 0..=4) => self.command_prompt(Some(thread)).await,
            (_, 0..=5) => self.command_new(false).await,
            (_, 6) => self.command_inline().await,
            _ => self.command_commit().await,
        }
    }

    // Commands of the editor.

    fn thread(&mut self) -> String {
        if self.threads.is_empty() || self.chance(12) { return "ghost".into() }
        let index = self.random.below(self.threads.len());
        self.threads[index].0.clone()
    }

    fn folder(&mut self) -> String {
        let name = self.pick(&["w", "w", "w", "link", "other"]);
        self.session.work.join(name).display().to_string()
    }

    fn selection(&mut self) -> ModelSelection {
        let effort = if self.chance(2) { Some("high".to_string()) } else { None };
        ModelSelection { model: self.pick(&["gpt-a", "gpt-b", " "]).into(), effort }
    }

    async fn command(&mut self) -> anyhow::Result<()> {
        match self.random.below(16) {
            0 => self.command_new(true).await,
            1 => self.command_restore().await,
            2..=5 => self.command_prompt(None).await,
            6 | 7 => {
                let thread = self.thread();
                let turn = if self.chance(8) { 999 } else { self.sent.get(&thread).copied().unwrap_or(0) };
                let result = self.session.backend.stop(&SessionId::from_raw(thread.clone()), turn_id(turn));
                self.note(json!(["command", "stop", thread, turn]), refusal(result)).await
            }
            8 => {
                let thread = self.thread();
                let result = self.session.backend.close(&SessionId::from_raw(thread.clone()));
                if !self.chance(4) {
                    self.threads.retain(|(id, _)| *id != thread);
                    self.running.remove(&thread);
                    self.sent.remove(&thread);
                }
                self.note(json!(["command", "close", thread]), refusal(result)).await
            }
            9 => self.command_inline().await,
            10 => {
                let (thread, request) = (self.thread(), self.name("request"));
                let result = InlineAssist::followup(
                    &mut self.session.backend, request.clone(), &SessionId::from_raw(thread.clone()), "and more".into(), "target 2".into(),
                );
                self.note(json!(["command", "inline follow-up", request, thread, "and more", "target 2"]), refusal(result)).await
            }
            11 => {
                let folder = self.folder();
                let result = self.session.backend.ensure(Path::new(&folder));
                self.note(json!(["command", "ensure", folder]), refusal(result)).await
            }
            _ => self.command_ask().await,
        }
    }

    fn name(&mut self, kind: &str) -> String {
        self.named += 1;
        format!("{kind}{}", self.named)
    }

    async fn command_new(&mut self, any: bool) -> anyhow::Result<()> {
        let folder = if any { self.folder() } else { self.session.work.join("w").display().to_string() };
        let model = if self.chance(3) { Some(self.selection()) } else { None };
        let result = self.session.backend.new_session(Path::new(&folder), model.clone());
        self.note(json!(["command", "new", folder, model]), refusal(result)).await
    }

    async fn command_restore(&mut self) -> anyhow::Result<()> {
        let folder = self.folder();
        let current = self.session.backend.contract();
        let contract = if self.chance(2) { Some(current) } else if self.chance(2) { Some(ContractStamp::new(1)) } else { None };
        let backend = if self.chance(10) { BackendKind::Claude } else { BackendKind::Codex };
        let session = self.name("saved");
        let saved = SavedSession { backend, session: SessionId::from_raw(session.clone()), contract, model: None };
        let result = self.session.backend.restore(Path::new(&folder), &saved);
        self.note(json!(["command", "restore", folder, saved]), refusal(result)).await
    }

    async fn command_prompt(&mut self, given: Option<String>) -> anyhow::Result<()> {
        let any = given.is_none();
        let thread = match given { Some(thread) => thread, None => self.thread() };
        // The editor waits for the turn before, but the worker has rules for when it doesn't.
        if any && self.sent.contains_key(&thread) && !self.chance(4) { return self.speak().await }
        self.turns += 1;
        let context = self.chance(3).then(|| EditorContext { uri: "file:///w/a.rs".into(), text: "fn a() {}\n".into() });
        let recap = self.chance(5).then(|| "You: hi\nAgent: hello".to_string());
        let mut told = json!(["command", "prompt", thread, self.turns, "Please é", context.as_ref().map(|context| json!([context.uri, context.text])), recap]);
        let images = if self.pictures { images::some(&self.session.work, &mut self.random) } else { vec![] };
        if self.pictures { told.as_array_mut().unwrap().push(json!(images)) }
        let prompt = Prompt { text: "Please é".into(), context, recap, images };
        let result = self.session.backend.prompt(&SessionId::from_raw(thread.clone()), turn_id(self.turns), prompt);
        self.sent.insert(thread, self.turns);
        self.note(told, refusal(result)).await
    }

    async fn command_inline(&mut self) -> anyhow::Result<()> {
        let (folder, request) = (self.folder(), self.name("request"));
        let result = InlineAssist::start(&mut self.session.backend, request.clone(), Path::new(&folder), "make it so".into(), "target 1".into());
        self.note(json!(["command", "inline", request, folder, "make it so", "target 1"]), refusal(result)).await
    }

    async fn command_ask(&mut self) -> anyhow::Result<()> {
        self.asked += 1;
        let (id, folder, thread) = (QueryId(self.asked), self.folder(), self.thread());
        let session = SessionId::from_raw(thread.clone());
        let path = Path::new(&folder).to_path_buf();
        let backend = &mut self.session.backend;
        let (told, result) = match self.random.below(10) {
            0 => (json!(["DefaultModel", folder]), backend.default_model(id, &path)),
            1 => (json!(["ListModels"]), backend.list_models(id)),
            2 | 3 => {
                let selection = self.selection();
                (json!(["SetModel", thread, selection]), self.session.backend.set_model(id, &session, selection.clone()))
            }
            4..=6 => {
                let scope = [SessionScope::Red, SessionScope::Workspace, SessionScope::All][self.random.below(3)];
                let query = self.pick(&["", "", "fix É", "  "]).to_string();
                let search_contents = self.chance(2);
                let exclude_session_id = self.chance(3).then(|| "l1".to_string());
                let told = json!(["ListSessions", folder, scope, query, exclude_session_id, search_contents]);
                let query = SessionQuery { cwd: path, scope, query, exclude_session_id, search_contents };
                (told, self.session.backend.list_sessions(id, query))
            }
            7 | 8 => (json!(["PreviewSession", folder, thread]), backend.preview_session(id, &path, &session)),
            _ => { self.asked -= 1; return self.command_commit().await }
        };
        self.note(json!(["command", "ask", id.0, told]), refusal(result)).await
    }

    async fn command_commit(&mut self) -> anyhow::Result<()> {
        self.asked += 1;
        let (id, folder) = (QueryId(self.asked), self.folder());
        let result = CommitMessages::generate(&mut self.session.backend, id, Path::new(&folder), "diff".into());
        self.note(json!(["command", "ask", id.0, ["CommitMessage", folder, "diff"]]), refusal(result)).await
    }

    async fn answer_tool(&mut self) -> anyhow::Result<()> {
        let index = self.random.below(self.session.held.len());
        let (number, call) = self.session.held.remove(index);
        let approval = matches!(call.request.call, crate::agent_tools::EditorToolCall::ApproveNative { .. });
        let answer = if approval {
            [Ok(json!({"approved": true})), Ok(json!({"approved": false})), Err("no window".to_string())][self.random.below(3)].clone()
        } else {
            match self.random.below(6) {
                0 => Err("the editor refused".to_string()),
                1 => Ok(json!({"ok": false, "error": "stale", "declined": self.chance(2)})),
                2 => Ok(json!({"path": "src/one.rs", "revision": 4, "content": "a", "source": "editor", "applied": true, "saved": true})),
                3 => Ok(json!("x".repeat(960 * 1024))),
                _ => Ok(json!({"path": "src/one.rs", "revision": 3, "content": "fn", "matches": [1, 2], "files": ["a"]})),
            }
        };
        let told = match &answer {
            Ok(Value::String(_)) => json!({"long": 960 * 1024}),
            Ok(value) => json!({"ok": value}),
            Err(message) => json!({"error": message}),
        };
        let _ = call.response.send(answer);
        // An answer to a question that was withdrawn leaves no trace to wait for.
        tokio::time::sleep(Duration::from_millis(4)).await;
        self.note(json!(["answer", number, told]), None).await
    }

    // Answers of the app-server.

    fn answer_to(&mut self, request: &Value, good: bool) -> Value {
        let id = request["id"].clone();
        let method = request["method"].as_str().unwrap_or_default();
        // red has a way around both of these.
        if matches!(method, "thread/turns/list" | "thread/list" | "thread/search") && self.chance(6) {
            let code = if self.chance(2) { -32601 } else { -32099 };
            return json!({"id": id, "error": {"code": code, "message": "not like this"}});
        }
        if method == "turn/interrupt" && self.chance(3) { return json!({"id": id, "error": {"message": "still busy"}}) }
        if !good && self.chance(2) {
            return self.one_of(vec![
                json!({"id": id, "error": {"code": -1, "message": "it broke"}}), json!({"id": id, "error": {}}),
                json!({"id": id, "error": {"code": -32601, "message": "no such method"}}),
                json!({"id": id, "error": {"code": -32099, "message": "too large"}}), json!({"id": id, "error": null}),
            ]);
        }
        if !good { return json!({"id": id, "result": self.one_of(vec![json!(null), json!({}), json!([]), json!("text")])}) }
        let params = &request["params"];
        let result = match method {
            "config/read" => self.config(),
            "configRequirements/read" => self.requirements(),
            "thread/start" => {
                let kind = match (&params["ephemeral"], &params["dynamicTools"]) {
                    (Value::Bool(false), _) => Kind::Agent,
                    (_, Value::Array(_)) => Kind::Commit,
                    _ => Kind::Inline,
                };
                let thread = self.name("thread");
                self.threads.push((thread.clone(), kind));
                self.started(json!({"id": thread}))
            }
            "thread/resume" => {
                let thread = params["threadId"].as_str().unwrap().to_string();
                let returned = if self.chance(8) { "another".to_string() } else { thread.clone() };
                self.threads.push((thread, Kind::Agent));
                let mut told = json!({"id": returned});
                if self.chance(4) { told["turns"] = self.turns_of_history() }
                self.started(told)
            }
            "thread/turns/list" => self.page_of_turns(),
            "thread/read" => {
                let id = if self.chance(8) { json!("another") } else { params["threadId"].clone() };
                json!({"thread": {"id": id, "turns": self.turns_of_history()}})
            }
            "thread/list" | "thread/search" => self.page_of_threads(request["method"] == "thread/search"),
            "model/list" => self.page_of_models(),
            "turn/start" => {
                let thread = params["threadId"].as_str().unwrap().to_string();
                let turn = self.name("turn");
                self.running.insert(thread, turn.clone());
                if self.chance(20) { json!({"turn": {}}) } else { json!({"turn": {"id": turn}}) }
            }
            _ => json!({}),
        };
        json!({"id": id, "result": result})
    }

    fn started(&mut self, thread: Value) -> Value {
        let mut result = json!({"thread": thread});
        if self.chance(4) { return result }
        result["model"] = json!(self.pick(&["gpt-a", " gpt-b ", ""]));
        result["modelProvider"] = self.one_of(vec![json!("openai"), json!(null)]);
        result[self.pick(&["reasoningEffort", "effort"])] = self.one_of(vec![json!("high"), json!(null)]);
        result
    }

    fn config(&mut self) -> Value {
        let mut config = json!({"mcp_servers": self.one_of(vec![json!({}), json!({"docs": {"command": "x"}, "shell": {}}), json!({"docs": {}})])});
        if self.chance(2) { config["model"] = json!(self.pick(&["gpt-a", " "])) }
        if self.chance(2) { config["model_provider"] = json!("openai") }
        if self.chance(2) { config["model_reasoning_effort"] = json!(self.pick(&["low", ""])) }
        json!({"config": config})
    }

    fn requirements(&mut self) -> Value {
        if !self.chance(5) { return json!({"requirements": null}) }
        let features = self.one_of(vec![
            json!(null), json!({"hooks": true}), json!({"codex_hooks": true, "apps": false}), json!({"apps": true}), json!({"remote_plugin": true, "hooks": true}), json!([1]),
        ]);
        self.one_of(vec![json!({}), json!({"requirements": {}}), json!({"requirements": {"featureRequirements": features}})])
    }

    fn text(&mut self) -> String {
        self.pick(&[
            "", "short", "fix é\n  and more", "Active editor context from file:///a:\n\nx", "typedActive editor context from file:///a:\n\nx",
            "Previous conversation (the last turn was interrupted):\nYou: a\n\nFollow-up:\nnow this", "Previous conversation (the last turn was interrupted):\nYou: a", "\u{a0}padded\u{a0}",
        ]).into()
    }

    fn turns_of_history(&mut self) -> Value {
        let count = self.random.below(4);
        Value::Array((0..count).map(|_| self.turn_of_history()).collect())
    }

    fn turn_of_history(&mut self) -> Value {
        let count = self.random.below(5);
        let items = (0..count).map(|_| self.item_of_history()).collect::<Vec<_>>();
        let id = if self.chance(8) { json!("") } else { json!(self.name("old")) };
        if self.chance(20) { return json!({"id": id}) }
        json!({"id": id, "items": items})
    }

    fn item_of_history(&mut self) -> Value {
        let id = self.name("item");
        if self.pictures && self.chance(2) {
            if self.chance(2) { return self.picture_item(&id) }
            let mut content = vec![json!({"type": "text", "text": self.text()})];
            content.extend(images::some(&self.session.work, &mut self.random).iter().map(|path| json!({"type": "localImage", "path": path})));
            if self.chance(4) { content.push(json!({"type": "localImage"})) }
            return json!({"type": "userMessage", "id": id, "content": content});
        }
        match self.random.below(7) {
            0..=2 => {
                let first = json!({"type": "text", "text": self.text()});
                let second = json!({"type": self.pick(&["text", "image"]), "text": self.text()});
                let content = if self.chance(5) { json!([]) } else if self.chance(3) { json!([first, second]) } else { json!([first]) };
                json!({"type": "userMessage", "id": id, "content": content})
            }
            3 | 4 => json!({"type": "agentMessage", "id": id, "text": self.text()}),
            5 => {
                let output = self.one_of(vec![
                    json!({"ok": true, "path": "a.rs", "annotations": [{"id": "n1", "start_line": 1, "end_line": 2, "message": "look"}, {"start_line": 1}, {"id": "n2"}]}),
                    json!({"ok": true, "annotations": [{"id": "n3", "start_line": -1, "message": 5}]}), json!({"ok": false}), json!({"ok": true, "dismissed": ["n1", 2]}),
                ]);
                let mut item = json!({
                    "type": "dynamicToolCall", "id": id, "tool": self.pick(&["add_annotations", "dismiss_annotations", "read_file"]), "status": "completed", "success": true,
                    "arguments": {"path": "asked.rs"}, "contentItems": [{"type": "inputText", "text": "not json"}, {"type": "inputText", "text": output.to_string()}],
                });
                if self.chance(6) { item["success"] = json!(false) }
                item
            }
            _ => json!({"type": "reasoning", "id": id}),
        }
    }

    /// A picture that Codex looked at or made.
    fn picture_item(&mut self, id: &str) -> Value {
        let (kind, field) = [("imageView", "path"), ("imageGeneration", "savedPath")][self.random.below(2)];
        let mut item = json!({"type": kind, "id": id});
        let name = self.pick(&["small.png", "a café shot.png", "missing.png"]);
        match self.random.below(6) {
            0 => {}
            1 => item[field] = json!("pictures/small.png"),
            _ => item[field] = json!(images::path(&self.session.work, name)),
        }
        match self.random.below(6) {
            0 => item["status"] = json!("failed"),
            1 => item["failure"] = json!({"message": "it broke"}),
            2 => item["status"] = json!("completed"),
            _ => {}
        }
        item
    }

    fn cursor(&mut self) -> Value { self.one_of(vec![json!(null), json!(null), json!("next"), json!("again"), json!("")]) }

    fn page_of_turns(&mut self) -> Value { json!({"data": self.turns_of_history(), "nextCursor": self.cursor()}) }

    fn page_of_models(&mut self) -> Value {
        let model = |name: &str, default: bool| json!({
            "id": name, "model": name, "displayName": name.to_uppercase(), "description": "A model", "hidden": name == "hidden", "isDefault": default,
            "supportedReasoningEfforts": [{"reasoningEffort": "low", "description": "Fast", "extra": 1}, {"reasoningEffort": "high"}],
            "defaultReasoningEffort": "medium", "upgrade": null, "inputModalities": ["text"],
        });
        let odd = self.one_of(vec![
            json!({"model": ""}), json!({"model": "plain"}), json!({"model": "odd", "displayName": 5, "isDefault": "yes", "supportedReasoningEfforts": [{}]}), json!("text"),
            json!({"model": "blank", "defaultReasoningEffort": " ", "isDefault": true}),
        ]);
        let name = self.pick(&["gpt-a", "gpt-b", "hidden"]);
        let default = self.chance(2);
        json!({"data": [model(name, default), odd, model("gpt-c", false)], "nextCursor": self.cursor()})
    }

    fn page_of_threads(&mut self, found: bool) -> Value {
        let count = self.random.below(5);
        let threads = (0..count).map(|_| {
            let thread = self.listed_thread();
            if found { json!({"thread": thread, "snippet": self.one_of(vec![json!("a  snippet\n of it"), json!(null)])}) } else { thread }
        }).collect::<Vec<_>>();
        json!({"data": threads, "nextCursor": self.cursor()})
    }

    fn listed_thread(&mut self) -> Value {
        // Whole ages that a slow recording can't move into the next one.
        let age = [20, 90, 4_000, 50_000, 100_000, 700_000, 3_000_000, 90_000_000, -500][self.random.below(9)];
        let folder = self.folder();
        let mut thread = json!({
            "id": self.pick(&["l1", "l2", "l3", "l4", "l5", "rollout", ""]), "cwd": folder, "preview": self.text(), "name": self.one_of(vec![json!(null), json!("fix  É it"), json!(" ")]),
            "updatedAt": now() - age, "source": self.one_of(vec![json!("cli"), json!("vscode"), json!("appServer"), json!("exec"), json!("unknown"), json!(null), json!({"custom": "mine"}), json!("new")]),
        });
        match self.random.below(6) {
            0 => thread["threadSource"] = json!("red"),
            1 => thread["originator"] = json!(self.pick(&["red", "codex_vscode"])),
            2 | 3 => {
                thread["source"] = json!("vscode");
                let file = self.pick(&["by-red.jsonl", "by-other.jsonl", "missing.jsonl"]);
                thread["path"] = json!(self.session.work.join(file));
            }
            4 if self.chance(2) => thread["ephemeral"] = json!(true),
            _ => {}
        }
        thread
    }

    // What the app-server says on its own.

    async fn speak(&mut self) -> anyhow::Result<()> {
        let running: Vec<(String, String)> = {
            let mut list: Vec<_> = self.running.iter().map(|(thread, turn)| (thread.clone(), turn.clone())).collect();
            list.sort();
            list
        };
        let (thread, turn) = if running.is_empty() || self.chance(15) { (self.thread(), "turn0".to_string()) } else {
            let (thread, turn) = running[self.random.below(running.len())].clone();
            (thread, if self.chance(20) { "turn0".into() } else { turn })
        };
        let kind = self.threads.iter().find(|(id, _)| *id == thread).map(|(_, kind)| *kind);
        match self.random.below(24) {
            0..=2 => {
                let text = if kind == Some(Kind::Commit) { self.pick(&["```\nfeat: a\n```", " subject\n", "```text\nx```"]).to_string() } else { self.text() };
                let text = if kind == Some(Kind::Commit) && self.chance(6) { "y".repeat(9000) } else { text };
                self.tell(json!({"method": "item/agentMessage/delta", "params": {"threadId": thread, "turnId": turn, "delta": text}})).await
            }
            3..=8 => {
                let message = self.item_message(&thread, &turn);
                self.tell(message).await
            }
            9..=14 => self.call_tool(&thread, &turn, kind).await,
            15..=17 if self.native => self.ask_approval(&thread, &turn).await,
            15..=19 => {
                let message = self.other_message(&thread, &turn);
                self.tell(message).await
            }
            20 => {
                let answer = self.one_of(vec![json!({"id": "red-1", "result": {}}), json!({"id": "nobody", "error": {"message": "x"}}), json!({"id": null}), json!({"id": 7, "result": 1}), json!({})]);
                self.tell(answer).await
            }
            _ => {
                let status = self.pick(&["completed", "completed", "completed", "interrupted", "failed", ""]);
                let mut ended = json!({"id": turn, "status": status});
                if self.chance(10) { ended.as_object_mut().unwrap().remove("status"); }
                if self.running.get(&thread) == Some(&turn) {
                    self.running.remove(&thread);
                    self.sent.remove(&thread);
                }
                self.tell(json!({"method": "turn/completed", "params": {"threadId": thread, "turn": ended}})).await
            }
        }
    }

    fn item_message(&mut self, thread: &str, turn: &str) -> Value {
        let item_id = self.pick(&["c1", "c2", "f1"]);
        let mut params = json!({"threadId": thread, "turnId": turn});
        if self.chance(5) {
            params["itemId"] = json!(item_id);
            if self.chance(2) {
                params["delta"] = json!(self.pick(&["line\n", "\u{1b}[31mred", "", "é"]));
                return json!({"method": "item/commandExecution/outputDelta", "params": params});
            }
            params["changes"] = self.changes();
            return json!({"method": "item/fileChange/patchUpdated", "params": params});
        }
        if self.pictures && self.chance(2) {
            let id = self.pick(&["p1", "p2", "p3", ""]);
            params["item"] = self.picture_item(id);
            return json!({"method": self.pick(&["item/started", "item/completed"]), "params": params});
        }
        params["item"] = match self.random.below(8) {
            0 => json!({"type": "reasoning", "id": "r1"}),
            1 => json!({"type": "agentMessage", "id": "m1", "text": self.text()}),
            2 => json!({"type": self.pick(&["webSearch", ""]), "id": item_id}),
            3 | 4 => {
                let mut item = json!({
                    "type": "commandExecution", "id": item_id, "command": self.pick(&["cargo test", "echo 'a\nb'", ""]), "status": self.pick(&["completed", "declined", "failed", "inProgress"]),
                });
                if self.chance(2) { item["exitCode"] = json!(self.random.below(2)) }
                if self.chance(2) { item["aggregatedOutput"] = json!("all\u{7} good\n") }
                item
            }
            5 => json!({"type": "fileChange", "id": item_id, "status": self.pick(&["completed", "failed"]), "changes": self.changes()}),
            _ => {
                let mut item = json!({
                    "type": "dynamicToolCall", "id": self.pick(&["d1", ""]), "tool": self.pick(&["read_file", "write_file", "apply_edits", "list_files", "lsp_apply_edit"]),
                    "arguments": {"path": self.session.work.join("w/src/one.rs"), "start_line": 3}, "status": self.pick(&["completed", "failed", "cancelled", "declined"]),
                });
                if self.chance(2) { item["durationMs"] = json!(12) }
                if self.chance(3) { item["success"] = json!(self.chance(2)) }
                if self.chance(2) {
                    let text = self.pick(&["{\"applied\":true,\"saved\":true,\"path\":\"src/one.rs\"}", "{\"ok\":false,\"error\":\"stale\"}", "{\"ok\":false,\"declined\":true}", "plain words", "{\"files\":[],\"applied\":true}"]);
                    item["contentItems"] = json!([{"type": "inputText", "text": text}]);
                }
                item
            }
        };
        json!({"method": self.pick(&["item/started", "item/completed"]), "params": params})
    }

    fn changes(&mut self) -> Value {
        let change = |path: &str, kind: Value, diff: &str| json!({"path": path, "diff": diff, "kind": kind});
        self.one_of(vec![
            json!([]), json!(null), json!([change("a.rs", json!({"type": "update"}), "@@ -1 +1 @@\n-a\n+\tb")]),
            json!([change("a.rs", json!({"type": "update", "move_path": "b\u{1b}.rs"}), "x"), change("c", json!({"type": "add"}), "é\u{1b}[0m")]),
            json!([change("a.rs", json!({"type": "chmod"}), "x")]), json!([{"path": 1}]), json!([change("big", json!({"type": "delete"}), &"z".repeat(17_000))]),
        ])
    }

    async fn call_tool(&mut self, thread: &str, turn: &str, kind: Option<Kind>) -> anyhow::Result<()> {
        let position = json!({"line": 0, "character": 0});
        let calls: Vec<(&str, Value)> = if kind == Some(Kind::Inline) {
            vec![
                ("submit_comments", json!({"comments": []})), ("submit_replacement", json!({"replacement": "x\n", "comments": [{"start_line": 1, "end_line": 1, "message": "why"}]})),
                ("request_agent", json!({"reason": "too wide"})), ("submit_comments", json!({"comments": 5})), ("list_files", json!({})), ("read_file", json!({"path": "src/one.rs"})),
                ("search_files", json!({"query": "needle"})), ("read_git_diff", json!({"path": "src/one.rs"})), ("write_file", json!({"path": "a", "expected_revision": 0, "content": ""})),
            ]
        } else {
            vec![
                ("list_files", json!({})), ("list_files", json!({"limit": 0})), ("search_files", json!({"query": "needle"})), ("search_files", json!({})), ("read_file", json!({"path": "src/one.rs"})),
                ("read_file", json!({"path": "src/one.rs", "start_line": 2, "expected_revision": 3})), ("read_file", json!({"path": 1})),
                ("write_file", json!({"path": "src/one.rs", "expected_revision": 3, "content": "new"})), ("get_editor_state", json!({})), ("get_editor_state", json!({"more": 1})),
                ("apply_edits", json!({"path": "a", "expected_revision": 1, "edits": [{"start": position, "end": position, "old_text": "", "new_text": "x"}]})), ("format_disk", json!({})),
            ]
        };
        let (tool, arguments) = calls[self.random.below(calls.len())].clone();
        let id = json!(self.name("call"));
        let mut message = json!({"id": id, "method": "item/tool/call", "params": {"threadId": thread, "turnId": turn, "callId": "x", "tool": tool, "arguments": arguments}});
        if self.chance(25) { message["params"].as_object_mut().unwrap().remove("arguments"); }
        if self.chance(40) { message.as_object_mut().unwrap().remove("id"); return self.tell(message).await }
        let editor = kind == Some(Kind::Inline) || !matches!(tool, "list_files" | "search_files");
        self.session.unanswered.push((id, editor));
        self.tell(message).await?;
        // So that the next call can't get ahead of this one at the editor.
        if !self.session.unanswered.is_empty() { tokio::time::sleep(Duration::from_millis(2)).await }
        Ok(())
    }

    async fn ask_approval(&mut self, thread: &str, turn: &str) -> anyhow::Result<()> {
        let id = if self.chance(2) { json!(self.name("ask")) } else { self.named += 1; json!(self.named) };
        let (method, mut params) = if self.chance(2) {
            if !self.chance(4) {
                let item = json!({"type": "fileChange", "id": "f1", "status": "inProgress", "changes": self.changes()});
                self.tell(json!({"method": "item/started", "params": {"threadId": thread, "turnId": turn, "item": item}})).await?;
            }
            ("item/fileChange/requestApproval", json!({"itemId": "f1", "reason": self.one_of(vec![json!(null), json!("needs it")])}))
        } else {
            ("item/commandExecution/requestApproval", json!({"itemId": "c1", "command": self.pick(&["rm -r x", "make", "cargo test", "", "a\u{202e}b"]), "cwd": "/w", "networkApprovalContext": self.one_of(vec![json!(null), json!({"host": "h", "a": 1})])}))
        };
        if self.chance(6) { params["kind"] = json!("network") }
        if self.chance(4) { params["availableDecisions"] = self.one_of(vec![json!(["accept", "decline"]), json!(["decline"]), json!("accept")]) }
        params["threadId"] = json!(thread);
        params["turnId"] = json!(turn);
        self.approvals.push((thread.into(), id.clone()));
        self.tell(json!({"id": id, "method": method, "params": params})).await?;
        tokio::time::sleep(Duration::from_millis(2)).await;
        Ok(())
    }

    fn other_message(&mut self, thread: &str, turn: &str) -> Value {
        match self.random.below(6) {
            0 => json!({"method": "thread/settings/updated", "params": {"threadId": thread, "threadSettings": {"model": self.pick(&["gpt-a", "gpt-z", ""]), "effort": "low"}}}),
            1 => json!({"method": "model/rerouted", "params": {"threadId": thread, "turnId": turn, "toModel": self.pick(&["gpt-r", ""])}}),
            2 => {
                let (thread, id) = self.approvals.pop().unwrap_or((thread.into(), json!(1)));
                json!({"method": "serverRequest/resolved", "params": {"threadId": thread, "requestId": id}})
            }
            3 => json!({"id": "p1", "method": "item/permissions/requestApproval", "params": {"threadId": thread}}),
            4 => json!({"id": 12, "method": "item/fileChange/requestApproval", "params": {"threadId": thread, "turnId": turn, "itemId": "f1"}}),
            _ => json!({"id": {"odd": 1}, "method": "something/else"}),
        }
    }
}

fn refusal(result: Result<(), AgentError>) -> Option<String> { result.err().map(|error| error.to_string()) }

fn turn_id(number: u64) -> TurnId { TurnId::from_uuid(Uuid::from_u128(number as u128)) }

pub fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64 }

/// Moves the times of sessions onto the recorder's clock. A slow Mac can be a second off, so they round to ten.
pub fn rewrite_times(value: &mut Value) {
    match value {
        Value::Object(map) => for (key, value) in map {
            if matches!(key.as_str(), "updatedAt" | "updated_at") && value.as_i64().is_some_and(|time| time > 1_000_000_000) {
                *value = json!(NOW + (value.as_i64().unwrap() - now() + 5).div_euclid(10) * 10);
            } else { rewrite_times(value) }
        },
        Value::Array(list) => list.iter_mut().for_each(rewrite_times),
        _ => {}
    }
}
