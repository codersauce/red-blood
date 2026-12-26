//! Random conversations between an editor, red's Claude backend and a stand-in for Claude Code, step by step.
//!
//! Each line of `claude_sessions.jsonl` is `{"sensitive": …, "model": …, "steps": [{"do": …, "frames": …, "events": …, "commands": …, "asks": …, "stale": …}]}`.
//! `do` is `["command", …]`, `["message", …]` from Claude, or `["answer", number, …]` to an editor tool. The rest is what red
//! did about it, as in the recordings of Codex. `WORK` stands for the folder that `folders` makes, `SESSION` for the
//! conversation's id, and red's own requests are `red-1`, `red-2` and so on.
mod history;
mod script;
mod starts;

use std::{fs, os::unix::fs::PermissionsExt, path::{Path, PathBuf}, time::Duration};

use serde_json::{json, Value};
use tokio::sync::mpsc::Receiver;

use super::{told, wire::{Wire, PATIENCE}};
use crate::{
    agent_backend::{backend::AgentBackend, events::*, ids::*, types::*},
    agent_tools::{editor_tool_channel, EditorToolCall, EditorToolHost, PendingEditorTool},
    claude::ClaudeBackend,
    codex::CodexBackend,
    config::Config,
};

pub use {history::history, script::sessions, starts::starts};

/// Texts that the recordings only name.
pub fn texts() -> Value {
    let source = include_str!("../../claude/launch.rs");
    let line = source[source.find("const NATIVE_GUIDANCE").unwrap()..].lines().next().unwrap();
    json!({"native": serde_json::from_str::<Value>(line.split_once("= ").unwrap().1.trim_end_matches(';')).unwrap()})
}

/// The command that red gets. Each start of it plays through the wire that was put up last.
pub struct Program {
    folder: PathBuf,
    wires: usize,
}

impl Program {
    pub fn new(folder: &Path) -> anyhow::Result<Self> {
        fs::create_dir_all(folder)?;
        let here = folder.display();
        let path = folder.join("claude");
        fs::write(&path, format!(
            "#!/bin/sh\n[ \"$1\" = --version ] && {{ cat '{here}/version'; exit \"$(cat '{here}/version_status')\"; }}\n\
             exec \"$(cat '{here}/current')/agent\" \"$@\"\n",
        ))?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))?;
        let program = Self { folder: folder.into(), wires: 0 };
        program.set_version("2.1.322 (Claude Code)", 0)?;
        Ok(program)
    }

    pub fn set_version(&self, text: &str, status: u8) -> anyhow::Result<()> {
        fs::write(self.folder.join("version"), text)?;
        fs::write(self.folder.join("version_status"), status.to_string())?;
        Ok(())
    }

    /// The stand-in for the next start.
    pub fn wire(&mut self) -> anyhow::Result<Wire> {
        self.wires += 1;
        let folder = self.folder.join(format!("run{}", self.wires));
        let wire = Wire::new(&folder, "never asked")?;
        fs::write(self.folder.join("current"), folder.display().to_string())?;
        Ok(wire)
    }

    pub fn backend(&self, sensitive: bool) -> (ClaudeBackend, Receiver<PendingEditorTool>) {
        let mut config = Config::default().agent;
        config.backend = BackendKind::Claude;
        config.claude_command = Some(self.folder.join("claude").display().to_string());
        // Inline requests and commit messages belong to Codex, which has its own recordings.
        config.command = Some("/nowhere/codex".into());
        config.allow_sensitive_paths = sensitive;
        let (sender, requests) = editor_tool_channel(64);
        let host = EditorToolHost::new(sender);
        let codex = Box::new(CodexBackend::new(&config, host.clone()));
        (ClaudeBackend::new(&config, host, codex), requests)
    }
}

/// Claude's own settings folder, which the environment of this recorder names. The user's stays untouched.
pub fn settings(work: &Path) -> PathBuf { work.join("claude-settings") }

pub fn trust(work: &Path, folder: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(settings(work))?;
    let trusted = json!({"projects": {(folder.to_str().unwrap()): {"hasTrustDialogAccepted": true}}});
    fs::write(settings(work).join(".claude.json"), trusted.to_string())?;
    Ok(())
}

pub fn succeed(id: &Value, response: Value) -> Value {
    json!({"type": "control_response", "response": {"subtype": "success", "request_id": id, "response": response}})
}

/// Answers red's questions at the start of a program.
pub async fn introduce(wire: &mut Wire, info: &Value) -> anyhow::Result<()> {
    let hello = wire.frame().await?.unwrap();
    wire.send(&succeed(&hello["request_id"], json!({"models": []})))?;
    let settings = wire.frame().await?.unwrap();
    wire.send(&succeed(&settings["request_id"], json!({"applied": info})))
}

/// Waits for red's next event.
pub async fn event(backend: &mut ClaudeBackend) -> anyhow::Result<Event> {
    let began = std::time::Instant::now();
    loop {
        if let Some(event) = backend.poll() { return Ok(event) }
        anyhow::ensure!(began.elapsed() < PATIENCE, "red says nothing");
        tokio::time::sleep(Duration::from_micros(200)).await;
    }
}

/// A call that the editor hasn't answered.
pub struct Held {
    pub number: u64,
    pub call: PendingEditorTool,
    pub approval: bool,
    /// Claude's request, and red's turn that it belongs to.
    request: String,
    turn: Option<TurnId>,
}

/// red's side of a conversation, and everything the recorder knows about it.
pub struct Session {
    pub backend: ClaudeBackend,
    pub wire: Wire,
    pub id: SessionId,
    requests: Receiver<PendingEditorTool>,
    pub held: Vec<Held>,
    asked: u64,
    /// The id of a request of Claude that red has to answer, or to pass on to the editor.
    awaiting: Option<String>,
    /// A change of the model that waits for Claude. red takes no other command meanwhile.
    pub changing: Option<i64>,
    /// More changes that wait behind it.
    more_changes: std::collections::VecDeque<i64>,
    /// How many requests red had made before the change.
    asked_before: Option<usize>,
    pub turn: Option<TurnId>,
    /// The ids of red's requests, in their order.
    controls: Vec<String>,
    barriers: i64,
    pub over: bool,
    pub work: PathBuf,
}

/// What red did about one step.
#[derive(Default)]
struct Seen {
    frames: Vec<Value>,
    events: Vec<Value>,
    asks: Vec<Value>,
}

impl Session {
    pub async fn open(work: &Path, program: &mut Program, sensitive: bool, info: &Value) -> anyhow::Result<Self> {
        let mut wire = program.wire()?;
        let (mut backend, requests) = program.backend(sensitive);
        backend.new_session(&work.join("w"), None).map_err(|error| anyhow::anyhow!("{error}"))?;
        introduce(&mut wire, info).await?;
        let Event::Session(SessionEvent::Created { session }) = event(&mut backend).await? else { anyhow::bail!("no conversation") };
        event(&mut backend).await?;
        Ok(Self {
            backend, wire, id: session, requests, held: vec![], asked: 0, awaiting: None, changing: None, more_changes: Default::default(), asked_before: None, turn: None, controls: vec![],
            barriers: 0, over: false, work: work.into(),
        })
    }

    /// Waits until red has dealt with all it got.
    async fn settle(&mut self) -> anyhow::Result<Seen> {
        let mut seen = Seen::default();
        let began = std::time::Instant::now();
        while self.changing.is_some() && self.asked_before.is_some_and(|count| self.controls.len() == count) {
            self.collect(&mut seen);
            while let Some(frame) = self.wire.try_frame() { self.take_frame(frame, &mut seen) }
            anyhow::ensure!(began.elapsed() < PATIENCE, "red doesn't change the model");
            tokio::time::sleep(Duration::from_micros(300)).await;
        }
        self.asked_before = None;
        self.pass_barrier(&mut seen).await?;
        while self.awaiting.is_some() && !self.over {
            self.collect(&mut seen);
            while let Some(frame) = self.wire.try_frame() { self.take_frame(frame, &mut seen) }
            anyhow::ensure!(began.elapsed() < PATIENCE, "red does nothing about {:?}", self.awaiting);
            tokio::time::sleep(Duration::from_micros(300)).await;
        }
        self.pass_barrier(&mut seen).await?;
        Ok(seen)
    }

    /// red answers both of these questions in order, and they change nothing.
    async fn pass_barrier(&mut self, seen: &mut Seen) -> anyhow::Result<()> {
        if self.over { return Ok(()) }
        self.barriers += 1;
        let number = -self.barriers;
        if self.changing.is_none() {
            let nothing = ModelSelection { model: String::new(), effort: None };
            if self.backend.set_model(QueryId(number), &self.id, nothing).is_err() { return self.finish(seen).await }
            let began = std::time::Instant::now();
            loop {
                match self.backend.poll() {
                    Some(Event::Reply { id: QueryId(id), .. }) if id == number => break,
                    Some(event) => self.take_event(&event, seen),
                    None => tokio::time::sleep(Duration::from_micros(100)).await,
                }
                if self.over { return self.finish(seen).await }
                anyhow::ensure!(began.elapsed() < PATIENCE, "red doesn't answer the editor");
            }
        }
        let mark = format!("barrier{number}");
        if self.wire.send(&json!({"type": "control_request", "request_id": mark, "request": {"subtype": "recorder"}})).is_err() {
            return self.finish(seen).await;
        }
        let began = std::time::Instant::now();
        loop {
            // Events have to be read meanwhile, or red stops at 64 of them.
            self.collect(seen);
            if self.over { return self.finish(seen).await }
            match tokio::time::timeout(Duration::from_millis(5), self.wire.frame()).await {
                Ok(Ok(Some(frame))) if frame["response"]["request_id"] == mark.as_str() => break,
                Ok(Ok(Some(frame))) => self.take_frame(frame, seen),
                Ok(_) => return self.finish(seen).await,
                Err(_) => anyhow::ensure!(began.elapsed() < PATIENCE, "red doesn't answer the program"),
            }
        }
        self.collect(seen);
        Ok(())
    }

    /// Takes red's events and its calls for the editor.
    fn collect(&mut self, seen: &mut Seen) {
        while let Some(event) = self.backend.poll() { self.take_event(&event, seen) }
        while let Ok(call) = self.requests.try_recv() {
            self.asked += 1;
            let asked = match &call.request.call {
                EditorToolCall::ApproveNative { message, command, lasting } => told::approval(message, command, *lasting),
                call => json!(call),
            };
            let turn = call.request.turn;
            let told = json!([self.asked, call.request.session_id.as_str(), turn.map(told::number), asked]);
            seen.asks.push(self.shown(told));
            let approval = matches!(call.request.call, EditorToolCall::ApproveNative { .. });
            self.held.push(Held { number: self.asked, call, approval, request: self.awaiting.take().unwrap_or_default(), turn });
        }
    }

    fn take_event(&mut self, event: &Event, seen: &mut Seen) {
        match event {
            Event::Reply { id: QueryId(id), .. } => {
                if self.changing == Some(*id) { self.changing = self.more_changes.pop_front() }
                if *id < 0 { return }
            }
            Event::Turn(TurnEvent { kind: TurnEventKind::End(_), .. }) => {
                self.turn = None;
                self.awaiting = None;
            }
            Event::Lost(_) => self.over = true,
            _ => {}
        }
        seen.events.push(self.shown(told::event(event)));
    }

    fn take_frame(&mut self, frame: Value, seen: &mut Seen) {
        if frame["type"] == "control_request" { self.controls.push(frame["request_id"].as_str().unwrap().into()) }
        if self.awaiting.as_deref() == frame["response"]["request_id"].as_str() { self.awaiting = None }
        seen.frames.push(self.shown(short(frame)));
    }

    /// red gave up, or the program is gone. This collects what's left.
    async fn finish(&mut self, seen: &mut Seen) -> anyhow::Result<()> {
        let began = std::time::Instant::now();
        while !self.over {
            self.collect(seen);
            anyhow::ensure!(began.elapsed() < PATIENCE, "red doesn't notice the end");
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        while let Ok(Ok(Some(frame))) = tokio::time::timeout(Duration::from_secs(1), self.wire.frame()).await {
            if !frame["response"]["request_id"].as_str().is_some_and(|id| id.starts_with("barrier")) { self.take_frame(frame, seen) }
        }
        Ok(())
    }

    pub fn expect(&mut self, request: &str) { self.awaiting = Some(request.into()) }

    /// red will ask Claude for another model, or refuse to.
    pub fn expect_change(&mut self, id: i64) {
        self.changing = Some(id);
        self.asked_before = Some(self.controls.len());
    }

    pub fn also_changing(&mut self, id: i64) { self.more_changes.push_back(id) }

    /// Takes a call away from the editor, with the answer that it gives.
    pub fn answer(&mut self, index: usize, answer: Result<Value, String>) -> u64 {
        let held = self.held.remove(index);
        let answers = if held.approval { !held.call.response.is_expired() } else { self.turn.is_some() && held.turn == self.turn };
        if answers { self.awaiting = Some(held.request) }
        let _ = held.call.response.send(answer);
        held.number
    }

    /// Notes what red did about a step.
    pub async fn note(&mut self, step: Value) -> anyhow::Result<Value> {
        let mut seen = self.settle().await?;
        let commands = told::take_commands(&mut seen.events);
        in_one_order(&mut seen.events);
        let mut stale: Vec<u64> = self.held.iter().filter(|held| held.call.response.is_expired()).map(|held| held.number).collect();
        stale.sort_unstable();
        let mut noted = json!({"do": self.shown(step)});
        for (name, list) in [("frames", json!(seen.frames)), ("events", json!(seen.events)), ("commands", json!(commands)), ("asks", json!(seen.asks)), ("stale", json!(stale))] {
            if list != json!([]) { noted[name] = list }
        }
        Ok(noted)
    }

    /// Undoes what `shown` does to the ids of red's requests.
    pub fn with_real_ids(&self, text: &str) -> String {
        let mut text = text.to_string();
        for (index, id) in self.controls.iter().enumerate() { text = text.replace(&format!("\"red-{}\"", index + 1), &format!("\"{id}\"")) }
        text
    }

    pub fn shown(&self, value: Value) -> Value {
        let mut text = value.to_string().replace(self.work.to_str().unwrap(), "WORK").replace(self.id.as_str(), "SESSION");
        for (index, id) in self.controls.iter().enumerate() { text = text.replace(id, &format!("red-{}", index + 1)) }
        let mut value = serde_json::from_str(&text).unwrap();
        hide_durations(&mut value);
        value
    }
}

/// red ends the open tools of a turn in the order of a hash map. The recordings sort each run of them by id.
fn in_one_order(events: &mut [Value]) {
    let ended = |event: &Value| event[3] == "activity" && event[4].to_string().contains("\"cancelled\"");
    events.chunk_by_mut(|a, b| ended(a) && ended(b)).for_each(|run| run.sort_by_key(Value::to_string));
}

/// Every tool takes no time in the recordings.
fn hide_durations(value: &mut Value) {
    match value {
        Value::Object(map) => for (key, value) in map {
            let took = value.as_str().and_then(|text| text.strip_suffix(" ms")).is_some_and(|number| number.parse::<u64>().is_ok());
            if key == "detail" && took { *value = json!("0 ms") } else { hide_durations(value) }
        },
        Value::Array(list) => list.iter_mut().for_each(hide_durations),
        _ => {}
    }
}

/// Names the list of red's tools.
pub fn short(mut frame: Value) -> Value {
    static TOOLS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let tools = TOOLS.get_or_init(crate::agent_tools::dispatch::tool_definitions);
    if let Some(told) = frame.pointer_mut("/response/response/mcp_response/result/tools") {
        if told == tools { *told = json!("AGENT TOOLS") }
    }
    frame
}
