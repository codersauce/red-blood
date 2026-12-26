//! What red makes of an agent's calls about its own terminals. This isn't part of red: `record-agent-terminals` puts it at
//! `src/editor/agent_terminals/recorder.rs`, where it can ask the private parts.
//!
//! No program runs. The walks say what each of them prints and how it ends, whether the provider runs it (`ScriptedProcess`)
//! or red does (`terminal_programs.rs`).
use serde_json::{json, Value};
use tokio::sync::oneshot;

use super::super::agent_watch::Place;
use super::*;
use crate::agent_backend::ids::TurnId;
use crate::agent_backend::testing::{open_scripted, Script, ScriptedProcess};
use crate::agent_tools::EditorToolRequest;
use crate::editor::recorder::plugins::{begin, clock, passed, wait};
use crate::editor::recorder::terminals::{act, asked as stand_ins_asked, enable, Program};
use crate::embedded_terminal::ProcessControl;
use crate::recorder::{lines, Random};

mod scenes;

type Answer = Result<Value, String>;

const SESSION: &str = "chat";

pub fn run(file: &Path, seeds: std::ops::Range<u64>) -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let walks = runtime.block_on(async {
        let mut all = Vec::new();
        for (name, runner, steps) in scenes::scenes() {
            all.push(Walk::play(name, runner, steps).await?);
        }
        for seed in seeds {
            all.push(Walk::random(seed).await?);
        }
        anyhow::Ok(all)
    })?;
    Ok(std::fs::write(file, lines(walks))?)
}

/// Who runs the agent's commands.
#[derive(Clone, Copy, PartialEq)]
enum Runner {
    /// As Codex does.
    Provider,
    /// As with Claude Code.
    Red,
}

/// What somebody does next. Terminals go by their names in the first conversation.
#[derive(Clone)]
enum Do {
    Call(&'static str, &'static str, Value),
    Wait(u64),
    /// The program that started as this one, counted from 1, prints something or ends. It may leave its output open.
    Print(usize, String),
    Exit(usize, u32),
    Close(usize),
    /// A window for a terminal, without the focus.
    Show(&'static str),
    /// Closes that window, but not the terminal.
    Hide(&'static str),
    /// The user deletes the buffer of the terminal.
    Delete(&'static str),
    Take(&'static str),
    Return(&'static str),
    /// The user's own shell in a terminal that has nothing to do.
    Shell(&'static str),
    Type(&'static str, &'static str),
    /// The user stops the turn, so nobody waits for the answers any more.
    StopTurn,
    /// The connection to the agent is gone.
    Lose,
    Forget,
}

/// A program, in the order they started.
enum Started {
    Elsewhere(Option<ScriptedProcess>),
    /// The number of its stand-in.
    Here(usize),
}

struct Walk {
    name: String,
    runner: Runner,
    editor: Editor,
    screen: RenderBuffer,
    script: Script,
    turn: TurnId,
    programs: Vec<Started>,
    calls: Vec<Option<oneshot::Receiver<Answer>>>,
    steps: Vec<Value>,
    seen: Value,
    sizes: Value,
    /// The last text of each terminal.
    texts: std::collections::BTreeMap<String, String>,
}

impl Walk {
    fn new(name: String, runner: Runner) -> anyhow::Result<Self> {
        begin(true);
        enable();
        let mut config: Config = toml::from_str(include_str!("../../../default_config.toml"))?;
        config.lsp.servers.clear();
        config.clipboard.enabled = false;
        config.terminal.shell = Some("/bin/sh".to_string());
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let source = Buffer::new(Some("source.txt".into()), "my draft\n".into());
        let mut editor = Editor::with_size(lsp, 130, 60, config, Theme::default(), vec![source])?;
        editor.test_disable_terminal_output();
        let (agents, script) = open_scripted();
        if runner == Runner::Red {
            script.run_locally();
        }
        editor.agent_manager.replace_agents(agents);
        editor.agent_manager.set_root(Some(std::fs::canonicalize(std::env::current_dir()?)?));
        let turn = TurnId::mint();
        for session in [SESSION, "other"] {
            editor.agent_manager.mark_session_active(session);
            editor.agent_manager.set_turn_id(session, turn.as_uuid().to_string());
        }
        Ok(Self {
            name,
            runner,
            editor,
            screen: RenderBuffer::new(130, 60, &Style::default()),
            script,
            turn,
            programs: vec![],
            calls: vec![],
            steps: vec![],
            seen: json!([]),
            sizes: json!([]),
            texts: Default::default(),
        })
    }

    async fn play(name: &str, runner: Runner, all: Vec<Do>) -> anyhow::Result<Value> {
        let mut walk = Self::new(name.to_string(), runner)?;
        for what in all {
            walk.step(what).await?;
        }
        Ok(walk.finish())
    }

    async fn random(seed: u64) -> anyhow::Result<Value> {
        let mut random = Random(71_000 + seed);
        let runner = if random.below(3) == 0 { Runner::Red } else { Runner::Provider };
        let mut walk = Self::new(format!("random_{seed}"), runner)?;
        for _ in 0..60 {
            let waits = walk.calls.iter().any(Option::is_some);
            let what = scenes::random_step(&mut random, waits, walk.programs.len());
            walk.step(what).await?;
        }
        Ok(walk.finish())
    }

    fn finish(self) -> Value {
        json!({"name": self.name, "by_red": self.runner == Runner::Red, "steps": self.steps})
    }

    fn key(id: &str) -> CommandKey {
        CommandKey { session: SESSION.to_string(), id: id.to_string() }
    }

    /// The buffer of the window that shows a terminal, or did before the user closed it.
    fn pane(&mut self, id: &str) -> Option<BufferId> {
        self.editor.terminals.agent_pane(&Self::key(id)).map(|pane| pane.buffer_id())
    }

    /// A program that started since the last look.
    fn note_started(&mut self, asked: &[(usize, Value)]) {
        while let Some(process) = self.script.take_process() {
            self.programs.push(Started::Elsewhere(Some(process)));
        }
        for (number, what) in asked {
            if what.get("run").is_some() {
                self.programs.push(Started::Here(*number));
            }
        }
    }

    async fn step(&mut self, what: Do) -> anyhow::Result<()> {
        let mut step = json!({});
        self.editor.last_error = None;
        let now = clock();
        match what {
            Do::Call(session, name, arguments) => {
                step["do"] = json!(["call", session, name, arguments]);
                let (sender, reply) = oneshot::channel();
                let call = EditorToolCall::parse(name, arguments).map_err(|error| anyhow::anyhow!("{error:?}"))?;
                let request = EditorToolRequest { session_id: SessionId::from_raw(session.to_string()), turn: Some(self.turn), call };
                self.calls.push(Some(reply));
                self.editor.dispatch_agent_terminal_at(PendingEditorTool { request, response: sender.into() }, now);
            }
            Do::Wait(ms) => {
                step["do"] = json!(["wait", ms]);
                wait(ms);
            }
            Do::Print(number, text) => {
                step["do"] = json!(["print", number, text]);
                match self.programs.get(number - 1) {
                    Some(Started::Elsewhere(Some(process))) => {
                        // Red has let go of the screen if this fails.
                        let _ = process.process.output.try_send(text.into_bytes());
                    }
                    Some(Started::Here(stand_in)) => act(*stand_in, Program::Prints(text))?,
                    _ => {}
                }
            }
            Do::Exit(number, code) => {
                step["do"] = json!(["exit", number, code]);
                match self.programs.get(number - 1) {
                    Some(Started::Elsewhere(Some(process))) => drop(process.process.exit.send(ExitStatus { code })),
                    Some(Started::Here(stand_in)) => act(*stand_in, Program::Ends(code))?,
                    _ => {}
                }
            }
            Do::Close(number) => {
                step["do"] = json!(["close", number]);
                if let Some(Started::Elsewhere(process)) = self.programs.get_mut(number - 1) {
                    *process = None;
                }
            }
            Do::Show(id) => {
                step["do"] = json!(["show", id]);
                let key = Self::key(id);
                if self.pane(id).is_none() && self.editor.agent_terminals.has(&key) {
                    self.editor.open_command(key, Place::Behind);
                    step["opened"] = json!(self.pane(id).is_some());
                }
            }
            Do::Hide(id) => {
                step["do"] = json!(["hide", id]);
                let window = self.pane(id).and_then(|id| self.editor.terminal_window(id));
                if let Some((window, _)) = window {
                    self.editor.focus_target(&FocusTarget::Window(window.id));
                    self.editor.update_window_layout(WindowManager::close_window);
                }
            }
            Do::Delete(id) => {
                step["do"] = json!(["delete", id]);
                if let Some(id) = self.pane(id) {
                    self.editor.close_terminal(id, &mut self.screen).await?;
                }
            }
            Do::Take(id) => {
                step["do"] = json!(["take", id]);
                if let Some(pane) = self.editor.terminals.agent_pane(&Self::key(id)) {
                    step["refused"] = json!(pane.session_mut().take_control().is_err());
                }
            }
            Do::Return(id) => {
                step["do"] = json!(["return", id]);
                let key = Self::key(id);
                if self.editor.agent_terminals.is_yours(&key) {
                    self.editor.stop_agent_run(&key);
                } else if let Some(pane) = self.editor.terminals.agent_pane(&key) {
                    pane.session_mut().return_control();
                }
            }
            Do::Shell(id) => {
                step["do"] = json!(["shell", id]);
                let key = Self::key(id);
                let is_idle = self.editor.agent_terminals.runs.iter().any(|run| run.key == key && run.end.is_some());
                if is_idle && self.pane(id).is_some() {
                    self.editor.open_own_shell(&key)?;
                }
            }
            Do::Type(id, text) => {
                step["do"] = json!(["type", id, text]);
                if let Some(pane) = self.editor.terminals.agent_pane(&Self::key(id)).filter(|pane| pane.user_has_control()) {
                    for c in text.chars() {
                        let code = if c == '\n' { KeyCode::Enter } else { KeyCode::Char(c) };
                        pane.session_mut().send_key(&KeyEvent::new(code, KeyModifiers::NONE));
                    }
                }
            }
            Do::StopTurn => {
                step["do"] = json!(["stop_turn"]);
                self.calls.iter_mut().for_each(|call| *call = None);
            }
            Do::Lose => {
                step["do"] = json!(["lose"]);
                self.script.lose("gone");
                while self.editor.agent_manager.agents_mut().poll().is_some() {}
            }
            Do::Forget => {
                step["do"] = json!(["forget"]);
                self.editor.forget_agent_runs();
            }
        }
        let mut asked = stand_ins_asked();
        self.note_started(&asked);
        // A new size counts as output, so it matters whether it comes before or after red reads.
        step["resized"] = json!([self.resized(), Value::Null]);
        self.editor.service_terminals(&mut self.screen).await?;
        self.editor.last_error = None;
        self.editor.service_agent_terminals_at(clock());
        step["message"] = json!(self.editor.last_error.take());
        step["resized"][1] = self.resized();
        asked.extend(stand_ins_asked());
        self.note(step, asked);
        Ok(())
    }

    /// The size of every terminal of the agent's that has a screen, if one of them changed.
    fn resized(&mut self) -> Value {
        let keys: Vec<_> = self.editor.agent_terminals.runs.iter().map(|run| run.key.clone()).collect();
        let size = |key: CommandKey| Some(json!([key.session, key.id, self.editor.agent_run_session(&key)?.size()]));
        let sizes = json!(keys.into_iter().filter_map(size).collect::<Vec<_>>());
        if sizes == self.sizes {
            return Value::Null;
        }
        self.sizes = sizes.clone();
        sizes
    }

    fn note(&mut self, mut step: Value, asked: Vec<(usize, Value)>) {
        let mut wanted = Vec::new();
        for (at, program) in self.programs.iter_mut().enumerate() {
            match program {
                Started::Elsewhere(Some(process)) => {
                    while let Ok(request) = process.requests.try_recv() {
                        match request {
                            ProcessControl::Input(bytes) => {
                                wanted.push(json!([at + 1, {"input": bytes.into_iter().map(char::from).collect::<String>()}]));
                            }
                            ProcessControl::Stop => wanted.push(json!([at + 1, "stop"])),
                            // The sizes are there already.
                            ProcessControl::Resize { .. } => {}
                        }
                    }
                }
                Started::Elsewhere(None) => {}
                Started::Here(stand_in) => {
                    let is_told = |what: &Value| what.get("run").is_none() && what.get("resize").is_none();
                    let told = asked.iter().filter(|(number, what)| number == stand_in && is_told(what));
                    wanted.extend(told.map(|(_, what)| json!([at + 1, what])));
                }
            }
        }
        if !wanted.is_empty() {
            step["asked"] = json!(wanted);
        }
        let mut answers = Vec::new();
        for (at, call) in self.calls.iter_mut().enumerate() {
            let Some(reply) = call else { continue };
            match reply.try_recv() {
                Ok(answer) => answers.push(json!([at, answer.map_or_else(|error| json!({"error": error}), |value| json!({"ok": value}))])),
                Err(oneshot::error::TryRecvError::Empty) => continue,
                Err(oneshot::error::TryRecvError::Closed) => answers.push(json!([at, "closed"])),
            }
            *call = None;
        }
        if !answers.is_empty() {
            step["answers"] = json!(answers);
        }
        for (key, nothing) in [("message", Value::Null), ("resized", json!([null, null]))] {
            if step[key] == nothing {
                step.as_object_mut().expect("a step").remove(key);
            }
        }
        let texts = self.changed_texts();
        if !texts.is_empty() {
            step["texts"] = json!(texts);
        }
        let seen = self.recorded();
        if seen != self.seen {
            step["terminals"] = seen.clone();
            self.seen = seen;
        }
        self.steps.push(step);
    }

    /// What a terminal holds from its first line on, if that isn't what it was.
    fn changed_texts(&mut self) -> Vec<Value> {
        let keys: Vec<_> = self.editor.agent_terminals.runs.iter().map(|run| run.key.clone()).collect();
        let mut changed = Vec::new();
        for key in keys {
            let Some(session) = self.editor.agent_run_session(&key) else { continue };
            let text = session.transcript().map(|transcript| transcript.text).unwrap_or_default().trim_end().to_string();
            let name = format!("{} {}", key.session, key.id);
            if self.texts.get(&name).map_or("", String::as_str) != text {
                changed.push(json!([key.session, key.id, text]));
                self.texts.insert(name, text);
            }
        }
        changed
    }

    fn recorded(&mut self) -> Value {
        let now = clock();
        let at = |time: Instant| passed().unwrap_or_default() - now.saturating_duration_since(time).as_millis() as i64;
        let keys: Vec<_> = self.editor.agent_terminals.runs.iter().map(|run| run.key.clone()).collect();
        let mut all = Vec::new();
        for key in keys {
            let window = match self.editor.terminals.agent_pane(&key).map(|pane| pane.buffer_id()) {
                Some(id) if self.editor.terminal_window(id).is_some() => json!("open"),
                Some(_) => json!("closed"),
                None => json!(null),
            };
            let read_only = self.editor.agent_run_session(&key).map(|session| session.is_read_only());
            let controlled = self.editor.user_controls(&key);
            let sign = self.editor.agent_watch.sign(&key);
            let is_asking = self.editor.agent_terminals.is_asking(&key);
            let address = self.editor.agent_terminals.address(&key).map(str::to_string);
            let run = self.editor.agent_terminals.run_mut(&key).expect("a run");
            all.push(json!({
                "session": key.session, "name": key.id, "line": run.line, "yours": run.yours, "started": at(run.started),
                "ended": run.end.as_ref().map(|end| json!([end.code, at(end.at), end.elapsed.as_millis() as u64])),
                "asking": is_asking, "address": address, "waiters": run.waiters.len(), "controlled": controlled,
                "window": window, "read_only": read_only, "sign": sign,
            }));
        }
        // Red gives a terminal back to the user when it's their shell and the conversation ends.
        let own = self.editor.terminals.own_terminals().map(|pane| json!([pane.name(), pane.user_has_control()]));
        json!([all, own.collect::<Vec<_>>()])
    }
}
