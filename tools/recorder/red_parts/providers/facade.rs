//! What the editor sees through `agent_provider::open`: both providers, and Codex as Claude's helper for inline requests
//! and commit messages. And what `red --agent-check` prints.
//!
//! `provider_scenes.jsonl` has `{"name", "backend", "codex", "steps"}` per line. A step's `do` is `["command", …]` as in
//! `codex_sessions.jsonl`, `["reply", method, result]` to the oldest open request of that method, `["message", …]`, or
//! `["end", status]` of Codex. Then come `refused`, `events`, and the methods of the `frames` that Codex got.
use std::{fs, os::unix::fs::PermissionsExt, path::Path, time::{Duration, Instant}};

use serde_json::{json, Value};

use super::{told, wire::{Wire, PATIENCE}};
use crate::{agent_backend::{backend::*, ids::*}, agent_check, agent_tools::{editor_tool_channel, EditorToolHost}, config::Config};

struct Scene {
    backend: Box<dyn AgentBackend>,
    wire: Option<Wire>,
    /// Requests of red that nobody answered, by method.
    open: Vec<(String, Value)>,
    steps: Vec<Value>,
    work: String,
    /// Codex said its first words. That takes a moment, because red asks for its version before.
    greeted: bool,
}

impl Scene {
    /// Goes on until red is quiet, and has asked what the `next` step answers.
    async fn step(&mut self, act: Value, next: Option<&Value>) -> anyhow::Result<()> {
        let text = |at: usize| act[at].as_str().unwrap_or_default().to_string();
        let folder = |at: usize| Path::new(&self.work).join(text(at).trim_start_matches("WORK/"));
        let session = |at: usize| SessionId::from_raw(text(at));
        let mut refused = None;
        match (text(0).as_str(), text(1).as_str()) {
            ("command", kind) => {
                let agent = &mut self.backend;
                let result = match kind {
                    "ensure" => agent.ensure(&folder(2)),
                    "inline" => inline(agent).and_then(|helper| helper.start(text(2), &folder(3), text(4), text(5))),
                    "inline follow-up" => inline(agent).and_then(|helper| helper.followup(text(2), &session(3), text(4), text(5))),
                    "close" => agent.close(&session(2)),
                    "ask" => {
                        let id = QueryId(act[2].as_i64().unwrap());
                        match act[3][0].as_str().unwrap() {
                            "CommitMessage" => agent.commit_messages().map_err(AgentError::from)
                                .and_then(|helper| helper.generate(id, &Path::new(&self.work).join("w"), "diff".into())),
                            _ => agent.list_models(id),
                        }
                    }
                    _ => anyhow::bail!("an unknown command"),
                };
                refused = result.err().map(|error| error.to_string());
            }
            ("reply", method) => {
                let at = self.open.iter().position(|known| known.0 == method).ok_or_else(|| anyhow::anyhow!("no {method} is open"))?;
                let id = self.open.remove(at).1;
                self.wire.as_mut().unwrap().send(&json!({"id": id, "result": act[2]}))?;
            }
            ("message", _) => self.wire.as_mut().unwrap().send(&act[1])?,
            _ => self.wire.as_mut().unwrap().end(act[1].as_u64().unwrap() as u8, "")?,
        }
        let (mut events, mut frames) = (vec![], vec![]);
        let awaited = next.filter(|next| next[0] == "reply").and_then(|next| next[1].as_str());
        // The end of a program takes longest: red first reads what's left of its output.
        let calm = Duration::from_millis(if act[0] == "end" { 1500 } else { 400 });
        let starts = !self.greeted && self.wire.is_some() && refused.is_none() && (act[1] != "ensure" || self.backend.kind() == BackendKind::Codex);
        let (began, mut quiet) = (Instant::now(), Instant::now());
        while quiet.elapsed() < calm || (starts && !self.greeted) || awaited.is_some_and(|method| !self.open.iter().any(|known| known.0 == method)) {
            anyhow::ensure!(began.elapsed() < PATIENCE, "red never sent {awaited:?}");
            while let Some(event) = self.backend.poll() { events.push(told::event(&event)); quiet = Instant::now() }
            while let Some(frame) = self.wire.as_mut().and_then(Wire::try_frame) {
                if let Some(method) = frame["method"].as_str() {
                    if !frame["id"].is_null() { self.open.push((method.into(), frame["id"].clone())) }
                    frames.push(json!(method));
                    self.greeted = true;
                }
                quiet = Instant::now();
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        self.steps.push(json!({"do": act, "refused": refused, "events": events, "frames": frames, "running": self.backend.is_running(), "ended": self.backend.has_ended()}));
        Ok(())
    }
}

fn inline(agent: &mut Box<dyn AgentBackend>) -> Result<&mut dyn InlineAssist, AgentError> { agent.inline_assist().map_err(AgentError::from) }

/// Every scene is a list of acts.
fn scenes() -> Vec<(&'static str, bool, Vec<Value>)> {
    let ask = |id: i64, folder: &str| json!(["command", "inline", format!("request{id}"), folder, "make it so", "target 1"]);
    let commit = |id: i64| json!(["command", "ask", id, ["CommitMessage", "WORK/w", "diff"]]);
    let follow = |id: i64, thread: &str| json!(["command", "inline follow-up", format!("request{id}"), thread, "and more", "target 2"]);
    let hello = || vec![json!(["reply", "initialize", {}]), json!(["reply", "account/read", {"account": {}}])];
    let begin = |thread: &str| vec![
        json!(["reply", "config/read", {"config": {"mcp_servers": {}}}]), json!(["reply", "configRequirements/read", {"requirements": null}]),
        json!(["reply", "thread/start", {"thread": {"id": thread}}]),
    ];
    let turn = |id: &str| vec![json!(["reply", "turn/start", {"turn": {"id": id}}])];
    let finish = |thread: &str, turn: &str| vec![
        json!(["message", {"id": "c1", "method": "item/tool/call", "params": {"arguments": {"comments": []}, "callId": "x", "threadId": thread, "tool": "submit_comments", "turnId": turn}}]),
        json!(["message", {"method": "turn/completed", "params": {"threadId": thread, "turn": {"id": turn, "status": "completed"}}}]),
    ];
    let ensure = || vec![json!(["command", "ensure", "WORK/w"])];
    let end = |status: u8| vec![json!(["end", status])];
    vec![
        ("no codex", false, [ensure(), vec![ask(1, "WORK/w"), commit(2), follow(3, "thread1"), json!(["command", "close", "thread1"])]].concat()),
        ("codex is lost", true, [ensure(), vec![ask(1, "WORK/w"), commit(2)], hello(), begin("thread1"), turn("turn1"), end(1), vec![follow(3, "thread1")]].concat()),
        ("codex is lost before it answers", true, [vec![ask(1, "WORK/w"), commit(2)], end(3)].concat()),
        ("a follow-up", true, [ensure(), vec![ask(1, "WORK/w")], hello(), begin("thread1"), turn("turn1"), finish("thread1", "turn1"),
            vec![follow(2, "thread1")], turn("turn2"), end(0)].concat()),
        ("nothing is open", true, [vec![ask(1, "WORK/w")], hello(), begin("thread1"), turn("turn1"), finish("thread1", "turn1"), end(0), vec![follow(2, "thread1")]].concat()),
        ("closed", true, [vec![ask(1, "WORK/w")], hello(), begin("thread1"), turn("turn1"), vec![json!(["command", "close", "thread1"]), follow(2, "thread1")], end(0)].concat()),
        ("another folder", true, [ensure(), vec![ask(1, "WORK/other"), commit(2)], hello(), begin("thread1"), end(0)].concat()),
        ("a foreign follow-up", true, [ensure(), vec![ask(1, "WORK/w")], hello(), begin("thread1"), vec![follow(2, "thread9")], end(0)].concat()),
    ]
}

pub async fn provider_scenes(work: &Path) -> anyhow::Result<Vec<Value>> {
    let mut rows = vec![];
    for (number, (name, codex, acts)) in scenes().into_iter().enumerate() {
        for backend in [BackendKind::Claude, BackendKind::Codex] {
            let wire = if codex { Some(Wire::new(&work.join(format!("scene{number}{backend:?}")), "codex-cli 0.150.0")?) } else { None };
            let mut config = Config::default().agent;
            config.backend = backend;
            config.claude_command = Some("/nowhere/claude".into());
            config.command = Some(wire.as_ref().map_or("/nowhere/codex".into(), |wire| wire.program.display().to_string()));
            let (sender, _requests) = editor_tool_channel(64);
            let mut scene = Scene {
                backend: crate::agent_provider::open(&config, EditorToolHost::new(sender)), wire, open: vec![], steps: vec![],
                work: work.display().to_string(), greeted: false,
            };
            for (at, act) in acts.iter().enumerate() {
                scene.step(act.clone(), acts.get(at + 1)).await.map_err(|error| error.context(format!("{name}, {act}")))?;
            }
            scene.backend.shutdown();
            let text = json!({"name": name, "backend": backend, "codex": codex, "steps": scene.steps}).to_string();
            rows.push(serde_json::from_str(&text.replace(work.to_str().unwrap(), "WORK"))?);
        }
    }
    Ok(rows)
}

/// The report for every state of the programs. `codex` and `claude` are what each prints for its version, and its status.
pub fn checks(work: &Path) -> anyhow::Result<Vec<Value>> {
    let folder = work.join("checks");
    fs::create_dir_all(&folder)?;
    let mut rows = vec![];
    let good = Some(("codex-cli 0.144.5\n", 0));
    for (backend, disabled, codex, claude) in [
        (BackendKind::Codex, false, good, None), (BackendKind::Codex, true, good, None), (BackendKind::Codex, false, None, None),
        (BackendKind::Codex, false, Some(("codex-cli 0.144.1", 0)), None), (BackendKind::Codex, false, Some(("codex-cli 0.144.0", 0)), None),
        (BackendKind::Codex, false, Some(("codex-cli 0.200.0-alpha.1 \n\n", 0)), None), (BackendKind::Codex, false, Some(("0.144.5", 1)), None),
        (BackendKind::Codex, false, Some(("", 0)), None), (BackendKind::Codex, false, Some(("what is this", 0)), None),
        (BackendKind::Claude, false, good, Some(("2.1.322 (Claude Code)\n", 0))), (BackendKind::Claude, false, None, Some(("2.1.322 (Claude Code)", 0))),
        (BackendKind::Claude, false, good, Some(("2.1.319 (Claude Code)", 0))), (BackendKind::Claude, false, None, None), (BackendKind::Claude, true, None, None),
        (BackendKind::Claude, false, good, Some(("2.1.322", 2))),
    ] {
        for (name, version) in [("codex", codex), ("claude", claude)] {
            let program = folder.join(name);
            let _ = fs::remove_file(&program);
            let Some((text, status)) = version else { continue };
            fs::write(folder.join(format!("{name}-version")), text)?;
            fs::write(&program, format!("#!/bin/sh\n[ \"$1\" = --version ] || exit 9\ncat '{}/{name}-version'\nexit {status}\n", folder.display()))?;
            fs::set_permissions(&program, fs::Permissions::from_mode(0o700))?;
        }
        let mut config = Config { disable_ai: disabled, ..Config::default() };
        config.agent.backend = backend;
        config.agent.command = Some(folder.join("codex").display().to_string());
        config.agent.claude_command = Some(folder.join("claude").display().to_string());
        let report = agent_check::run(&config);
        let row = json!({
            "backend": backend, "disabled": disabled, "codex": codex, "claude": claude, "ready": report.production_ready,
            "plain": report.render(false), "colored": report.render(true),
        });
        rows.push(serde_json::from_str(&row.to_string().replace(work.to_str().unwrap(), "WORK"))?);
    }
    Ok(rows)
}
