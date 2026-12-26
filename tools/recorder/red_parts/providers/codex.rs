//! Random conversations between an editor, red's Codex worker and a stand-in for the app-server, step by step.
//!
//! Each line of `codex_sessions.jsonl` is `{"policy": …, "steps": [{"do": …, "frames": …, "events": …, "commands": …, "asks": …, "stale": …}]}`.
//! `do` is `["command", …]`, `["message", …]` from the app-server, `["answer", number, …]` to an editor tool, or
//! `["oversized", id, bytes]`. The rest is what red did about it: frames it wrote, events, new calls of editor tools, and
//! the numbers of the calls that the editor may drop. `WORK` stands for the folder that `folders` makes.
mod script;

use std::{fs, path::{Path, PathBuf}, time::Duration};

use serde_json::{json, Value};
use tokio::sync::mpsc::Receiver;

use super::{told, wire::{Wire, PATIENCE}};
use crate::{
    agent_backend::{backend::*, events::*, ids::*, types::*},
    agent_tools::{editor_tool_channel, EditorToolCall, EditorToolHost, PendingEditorTool},
    codex::CodexBackend,
    config::{AgentCodexFeature, AgentConfig, Config},
};

pub use script::sessions;

/// The clock of the recordings, in seconds. Ages count from here.
pub const NOW: i64 = 1_800_000_000;

/// Long texts that the recordings only name.
pub fn texts() -> Value {
    let commit = "Draft one Git commit message";
    let source = include_str!("../../codex/mod.rs");
    let constant = |name: &str| {
        let start = source.find(&format!("const {name}: &str = ")).unwrap();
        let line = source[start..].lines().next().unwrap();
        serde_json::from_str::<Value>(line.split_once("= ").unwrap().1.trim_end_matches(';')).unwrap()
    };
    assert!(constant("COMMIT_MESSAGE_INSTRUCTIONS").as_str().unwrap().starts_with(commit));
    let native = include_str!("../../codex/native.rs");
    let guidance = native[native.find("const NATIVE_GUIDANCE").unwrap()..].lines().next().unwrap();
    json!({
        "agent": crate::agent_tools::dispatch::INSTRUCTIONS,
        "inline": constant("INLINE_INSTRUCTIONS"),
        "commit": constant("COMMIT_MESSAGE_INSTRUCTIONS"),
        "native": serde_json::from_str::<Value>(guidance.split_once("= ").unwrap().1.trim_end_matches(';')).unwrap(),
    })
}

/// How the stand-in runs, and the settings of red.
#[derive(Clone)]
pub struct Policy {
    native: bool,
    sensitive: bool,
    servers: Vec<String>,
    features: Vec<AgentCodexFeature>,
}

impl Policy {
    fn config(&self, program: &Path) -> AgentConfig {
        let mut config = Config::default().agent;
        config.command = Some(program.display().to_string());
        config.args = vec!["--extra".into(), "two words".into()];
        config.env = [("RED_TEST_GIVEN".to_string(), "yes".to_string())].into();
        config.native_codex = self.native;
        config.allow_sensitive_paths = self.sensitive;
        config.enabled_mcp_servers = self.servers.clone();
        config.enabled_codex_features = self.features.clone();
        config
    }

    fn told(&self) -> Value {
        json!({"native": self.native, "sensitive": self.sensitive, "servers": self.servers, "features": self.features})
    }
}

/// red's side of a conversation, and everything the recorder knows about it.
pub struct Session {
    pub backend: CodexBackend<EditorToolHost>,
    pub wire: Wire,
    requests: Receiver<PendingEditorTool>,
    /// Calls that the editor hasn't answered.
    pub held: Vec<(u64, PendingEditorTool)>,
    asked: u64,
    /// Ids of tool calls that red hasn't answered, and whether each needs the editor.
    pub unanswered: Vec<(Value, bool)>,
    barriers: i64,
    pub over: bool,
    work: PathBuf,
}

/// What red did about one step.
#[derive(Default)]
struct Seen {
    frames: Vec<Value>,
    events: Vec<Value>,
    asks: Vec<Value>,
}

impl Session {
    pub fn new(work: &Path, name: &str, policy: &Policy) -> anyhow::Result<Self> {
        let wire = Wire::new(&work.join(name), "codex-cli 0.150.0")?;
        let (sender, requests) = editor_tool_channel(64);
        let backend = CodexBackend::new(&policy.config(&wire.program), EditorToolHost::new(sender));
        Ok(Self {
            backend, wire, requests, held: vec![], asked: 0, unanswered: vec![], barriers: 0, over: false, work: work.into(),
        })
    }

    /// Starts the program and signs in, the way every session does.
    pub async fn sign_in(&mut self) -> anyhow::Result<()> {
        self.backend.ensure(&self.work.join("w")).map_err(|error| anyhow::anyhow!("{error}"))?;
        let hello = self.wire.frame().await?.unwrap();
        self.wire.send(&json!({"id": hello["id"], "result": {"userAgent": "codex/0.150.0 (test)"}}))?;
        assert_eq!(self.wire.frame().await?.unwrap()["method"], "initialized");
        let account = self.wire.frame().await?.unwrap();
        self.wire.send(&json!({"id": account["id"], "result": {"account": {"type": "test"}, "requiresOpenaiAuth": true}}))?;
        Ok(())
    }

    /// Waits until red has dealt with all it got. Red answers both of these questions in order, and they change nothing.
    async fn settle(&mut self) -> anyhow::Result<Seen> {
        let mut seen = Seen::default();
        let began = std::time::Instant::now();
        loop {
            self.pass_barrier(&mut seen).await?;
            if self.over { break }
            // Codex gets one editor tool at a time. A project tool answers without the editor.
            let waits_for_editor = self.unanswered.iter().all(|(_, editor)| *editor);
            if self.unanswered.is_empty() || (waits_for_editor && !self.held.is_empty()) { break }
            anyhow::ensure!(began.elapsed() < PATIENCE, "a tool call hangs: {:?}", self.unanswered);
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        Ok(seen)
    }

    async fn pass_barrier(&mut self, seen: &mut Seen) -> anyhow::Result<()> {
        self.barriers += 1;
        let number = -self.barriers;
        let nothing = ModelSelection { model: String::new(), effort: None };
        if self.backend.set_model(QueryId(number), &SessionId::from_raw(String::new()), nothing).is_err() {
            return self.finish(seen).await;
        }
        let began = std::time::Instant::now();
        loop {
            match self.backend.poll() {
                Some(Event::Reply { id: QueryId(id), .. }) if id == number => break,
                Some(event @ Event::Lost(_)) => {
                    seen.events.push(self.shown(told::event(&event)));
                    self.over = true;
                    return self.finish(seen).await;
                }
                Some(event) => seen.events.push(self.shown(told::event(&event))),
                None => {
                    anyhow::ensure!(began.elapsed() < PATIENCE, "red doesn't answer the editor");
                    tokio::time::sleep(Duration::from_micros(100)).await;
                }
            }
        }
        let mark = format!("barrier{number}");
        self.wire.send(&json!({"id": mark, "method": "recorder/barrier"}))?;
        loop {
            // Events have to be read meanwhile, or red stops at 64 of them.
            let frame = loop {
                while let Some(event) = self.backend.poll() { seen.events.push(self.shown(told::event(&event))) }
                match tokio::time::timeout(Duration::from_millis(5), self.wire.frame()).await {
                    Ok(frame) => break frame?,
                    Err(_) => anyhow::ensure!(began.elapsed() < PATIENCE, "red doesn't answer the program"),
                }
            };
            let Some(frame) = frame else { return self.finish(seen).await };
            if frame["id"] == mark.as_str() { break }
            self.take_frame(frame, seen);
        }
        while let Some(event) = self.backend.poll() { seen.events.push(self.shown(told::event(&event))) }
        while let Ok(request) = self.requests.try_recv() {
            self.asked += 1;
            let turn = request.request.turn.map(told::number);
            let asked = match &request.request.call {
                EditorToolCall::InlineContext { request_id, call } => json!({"inline": request_id, "call": call}),
                EditorToolCall::ApproveNative { message, command, lasting } => told::approval(message, command, *lasting),
                call => json!(call),
            };
            let call = json!([self.asked, request.request.session_id.as_str(), turn, asked]);
            seen.asks.push(self.shown(call));
            self.held.push((self.asked, request));
        }
        Ok(())
    }

    fn take_frame(&mut self, frame: Value, seen: &mut Seen) {
        if frame.get("method").is_none() { self.unanswered.retain(|(id, _)| *id != frame["id"]) }
        seen.frames.push(self.shown(short(frame)));
    }

    /// The program is gone, so this collects what's left.
    async fn finish(&mut self, seen: &mut Seen) -> anyhow::Result<()> {
        let began = std::time::Instant::now();
        while !self.over && self.backend.is_running() {
            match self.backend.poll() {
                Some(event) => {
                    self.over = matches!(event, Event::Lost(_));
                    seen.events.push(self.shown(told::event(&event)));
                }
                None => {
                    anyhow::ensure!(began.elapsed() < PATIENCE, "red doesn't notice the end");
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            }
        }
        self.over = true;
        while let Some(frame) = self.wire.try_frame() { self.take_frame(frame, seen) }
        Ok(())
    }

    /// Notes what red did about a step.
    pub async fn note(&mut self, step: Value) -> anyhow::Result<Value> {
        let mut seen = self.settle().await?;
        let commands = told::take_commands(&mut seen.events);
        let mut stale: Vec<u64> = self.held.iter().filter(|(_, call)| call.response.is_expired()).map(|(number, _)| *number).collect();
        stale.sort_unstable();
        let mut noted = json!({"do": self.shown(short(step))});
        for (name, list) in [("frames", json!(seen.frames)), ("events", json!(seen.events)), ("commands", json!(commands)), ("asks", json!(seen.asks)), ("stale", json!(stale))] {
            if list != json!([]) { noted[name] = list }
        }
        Ok(noted)
    }

    pub fn shown(&self, value: Value) -> Value {
        let mut value = serde_json::from_str(&value.to_string().replace(self.work.to_str().unwrap(), "WORK")).unwrap();
        script::rewrite_times(&mut value);
        value
    }
}

/// Names the long texts, and tells times as seconds of the recorder's clock.
fn short(mut value: Value) -> Value {
    static LONG: std::sync::OnceLock<(Value, Vec<(Value, &'static str)>)> = std::sync::OnceLock::new();
    let (texts, tools) = LONG.get_or_init(|| {
        let mut inline = crate::inline_assist::tool_definitions().as_array().cloned().unwrap();
        inline.extend(crate::inline_context::tool_definitions());
        (texts(), vec![(crate::agent_tools::dispatch::tool_definitions(), "AGENT TOOLS"), (Value::Array(inline), "INLINE TOOLS")])
    });
    if let Some(params) = value.get_mut("params").and_then(Value::as_object_mut) {
        for key in ["baseInstructions", "developerInstructions"] {
            for (name, text) in texts.as_object().unwrap() {
                if params.get(key) == Some(text) { params.insert(key.into(), json!(format!("TEXT {name}"))); }
            }
        }
        for (list, name) in tools {
            if params.get("dynamicTools") == Some(list) { params.insert("dynamicTools".into(), json!(name)); }
        }
    }
    value
}

/// Folders with a link, for the paths of sessions.
pub fn folders(work: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(work.join("w/src"))?;
    fs::create_dir_all(work.join("other"))?;
    fs::write(work.join("w/src/one.rs"), "fn one() {}\nneedle\n")?;
    fs::write(work.join("w/two.txt"), "two needle\r\nlast\r")?;
    fs::write(work.join("w/.env"), "needle=secret\n")?;
    std::os::unix::fs::symlink(work.join("w"), work.join("link"))?;
    let meta = |id: &str, by: &str| json!({"type": "session_meta", "payload": {"id": id, "originator": by}}).to_string() + "\n{}\n";
    fs::write(work.join("by-red.jsonl"), meta("rollout", "red"))?;
    fs::write(work.join("by-other.jsonl"), meta("rollout", "codex_vscode"))?;
    Ok(())
}

/// How the program is started, and every way in which that can fail.
pub async fn starts(work: &Path) -> anyhow::Result<Vec<Value>> {
    let good = json!({"userAgent": "codex/0.150.0 (test)"});
    let signed_in = json!({"account": {"type": "test"}});
    let features = {
        use AgentCodexFeature::*;
        vec![Apps, Connectors, Plugins, RemotePlugin, SkillMcpDependencyInstall, OrchestratorMcp]
    };
    // The answers to `initialize` and `account/read`, then the exit status and what the program says on stderr.
    let cases: Vec<(&str, Vec<String>, u8, &str)> = vec![
        ("signed in", vec![reply("red-initialize", &good), reply("red-account", &signed_in)], 0, ""),
        ("no sign-in needed", vec![reply("red-initialize", &json!({})), reply("red-account", &json!({"account": null, "requiresOpenaiAuth": false}))], 0, ""),
        ("signed out", vec![reply("red-initialize", &good), reply("red-account", &json!({"account": null, "requiresOpenaiAuth": true}))], 0, ""),
        ("no account at all", vec![reply("red-initialize", &good), reply("red-account", &json!({}))], 0, ""),
        ("other messages first", vec![
            "{\"method\":\"hello\"}\n{\"id\":\"other\",\"error\":{}}\n".to_string() + &reply("red-initialize", &good), reply("red-account", &signed_in),
        ], 0, ""),
        ("refused", vec!["{\"id\":\"red-initialize\",\"error\":{\"message\":\"no way\"}}\n".into()], 3, "sorry\n"),
        ("refused without words", vec!["{\"id\":\"red-initialize\",\"error\":{}}\n".into()], 0, " \n"),
        ("account refused", vec![reply("red-initialize", &good), "{\"id\":\"red-account\",\"error\":{\"message\":\"no account\"}}\n".into()], 0, ""),
        ("ends at once", vec!["".into()], 7, "cannot\u{7} start\n"),
        ("ends at once without a word", vec!["".into()], 0, ""),
        ("ends within a frame", vec!["{\"id\"".into()], 0, ""),
        ("not JSON", vec!["hello\n".into()], 1, ""),
        ("ends after the setup", vec![reply("red-initialize", &good), reply("red-account", &signed_in), "END".into()], 0, ""),
        ("fails after the setup", vec![reply("red-initialize", &good), reply("red-account", &signed_in), "END".into()], 9, "bad\n"),
        ("breaks a frame after the setup", vec![reply("red-initialize", &good), reply("red-account", &signed_in), "nope\n".into()], 0, ""),
    ];
    let mut rows = vec![];
    for (number, (name, answers, status, complaint)) in cases.into_iter().enumerate() {
        let policy = Policy {
            native: true, sensitive: false, servers: vec![],
            features: features[..number.min(features.len())].to_vec(),
        };
        let mut session = Session::new(work, &format!("start{number}"), &policy)?;
        session.backend.ensure(&work.join("w")).map_err(|error| anyhow::anyhow!("{error}"))?;
        let mut frames = vec![];
        let mut ends = false;
        for answer in &answers {
            // Every message of the setup answers one request.
            if frames.len() < 3 {
                let mut frame = session.wire.frame().await?.unwrap();
                if frame["method"] == "initialized" { frames.push(frame); frame = session.wire.frame().await?.unwrap() }
                frames.push(frame);
            }
            if answer == "END" { ends = true } else { session.wire.send_text(answer)? }
        }
        let arguments = session.wire.arguments()?;
        let given = session.wire.environment()?.lines().any(|line| line == "RED_TEST_GIVEN=yes");
        let cwd = session.wire.cwd()?;
        let mut events = vec![];
        let healthy = number < 2 || name == "other messages first";
        if healthy {
            events = session.note(json!("")).await?["events"].as_array().cloned().unwrap_or_default();
        } else {
            let _ = ends;
            session.wire.end(status, complaint)?;
            let mut seen = Seen::default();
            session.finish(&mut seen).await?;
            events.extend(seen.events);
        }
        rows.push(session.shown(json!({
            "name": name, "features": policy.features, "answers": answers, "status": status, "stderr": complaint, "arguments": arguments,
            "cwd": cwd, "environment": given, "frames": frames, "events": events, "healthy": healthy,
        })));
        session.backend.shutdown();
    }
    Ok(rows)
}

fn reply(id: &str, result: &Value) -> String { json!({"id": id, "result": result}).to_string() + "\n" }
