//! What red makes of an agent's calls about the user's own terminals. This isn't part of red: `record-shared-terminals`
//! puts it at `src/editor/shared_terminals/recorder.rs`, where it can ask the private parts.
//!
//! No shell runs. `Shell` below answers what red types, in the few ways that matter here, and each answer becomes a step.
//! So a recording holds everything that was printed, and the port needs no shell either.
use serde_json::{json, Value};
use tokio::sync::oneshot;

use super::*;
use crate::agent_backend::ids::TurnId;
use crate::agent_backend::testing::{open_scripted, Script};
use crate::editor::recorder::plugins::{begin, clock, passed, wait};
use crate::editor::recorder::terminals::{act, asked as terminals_asked, enable, Program};
use crate::recorder::{lines, Random};

mod scenes;

type Answer = Result<Value, String>;

const SESSION: &str = "session";

thread_local! {
    static QUESTION: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Hears the text of a question, which the dialog keeps to itself.
pub(super) fn note_question(message: &str) {
    QUESTION.set(Some(message.to_string()));
}

pub fn run(file: &Path, seeds: std::ops::Range<u64>) -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let walks = runtime.block_on(async {
        let mut all = Vec::new();
        for scene in scenes::scenes() {
            all.push(Walk::play(scene.0, scene.1, scene.2).await?);
        }
        for seed in seeds {
            all.push(Walk::random(seed).await?);
        }
        anyhow::Ok(all)
    })?;
    Ok(std::fs::write(file, lines(walks))?)
}

/// What somebody does next.
#[derive(Clone)]
enum Do {
    Open(Option<&'static str>),
    /// Into the terminal with this name.
    Type(&'static str, String),
    Call(&'static str, &'static str, Value),
    Wait(u64),
    TakeBack(&'static str),
    Mention(String),
    Send(&'static str),
    Forget,
    Answer(Option<TerminalAccess>),
    HandOver(&'static str),
    /// The user stops the turn, so nobody waits for the answers any more.
    StopTurn,
    /// The connection to the agent is gone.
    Lose,
    /// The user closes the terminal.
    Close(&'static str),
    /// What a program does by itself, outside of what the shell answers.
    Act(usize, Program),
}

#[derive(Clone, Copy)]
struct Kind {
    /// Tells its prompts and commands with OSC 133.
    marks: bool,
    echoes: bool,
    folder_in_prompt: bool,
    /// Milliseconds before a prompt returns.
    slow: u64,
    brackets: bool,
}

const PLAIN: Kind = Kind { marks: false, echoes: true, folder_in_prompt: false, slow: 0, brackets: false };

struct Shell {
    kind: Kind,
    line: String,
    folder: &'static str,
    /// What runs, and the code it ends with.
    running: Option<(String, u32)>,
    ended: bool,
}

impl Shell {
    fn prompt(&self) -> String {
        let (start, end) = if self.kind.marks { ("\x1b]133;A\x07", "\x1b]133;B\x07") } else { ("", "") };
        let brackets = if self.kind.brackets { "\x1b[?2004h" } else { "" };
        let folder = if self.kind.folder_in_prompt { format!("in {} ", self.folder) } else { String::new() };
        format!("{start}{folder}$ {end}{brackets}")
    }

    fn back(&mut self, code: u32, all: &mut Vec<Do>, number: usize) {
        self.running = None;
        self.line.clear();
        let mark = if self.kind.marks { format!("\x1b]133;D;{code}\x07") } else { String::new() };
        all.push(Do::Act(number, Program::Returns));
        if self.kind.slow > 0 {
            all.push(Do::Wait(self.kind.slow));
        }
        all.push(Do::Act(number, Program::EditsLine(true)));
        all.push(Do::Act(number, Program::Prints(mark + &self.prompt())));
    }

    /// What the shell does with what was typed, one character for each byte.
    fn hear(&mut self, number: usize, input: &str) -> Vec<Do> {
        let mut all = Vec::new();
        let mut echo = String::new();
        let input = input.replace("\x1b[200~", "").replace("\x1b[201~", "");
        for c in input.chars() {
            if self.ended {
                break;
            }
            if !matches!(c, '\r' | '\x03') {
                self.line.push(c);
                echo.push(c);
                continue;
            }
            if self.kind.echoes && !echo.is_empty() {
                all.push(Do::Act(number, Program::Prints(std::mem::take(&mut echo))));
            }
            echo.clear();
            if c == '\x03' {
                all.push(Do::Act(number, Program::Prints("^C\r\n".into())));
                self.back(130, &mut all, number);
                continue;
            }
            all.push(Do::Act(number, Program::Prints("\r\n".into())));
            self.enter(number, &mut all);
        }
        if self.kind.echoes && !echo.is_empty() {
            all.push(Do::Act(number, Program::Prints(echo)));
        }
        all
    }

    fn enter(&mut self, number: usize, all: &mut Vec<Do>) {
        let line = std::mem::take(&mut self.line);
        if let Some((_, code)) = &self.running {
            // An answer to its question.
            let code = *code;
            all.push(Do::Act(number, Program::Prints(format!("got {line}\r\n"))));
            return self.back(code, all, number);
        }
        let print = |text: &str| Do::Act(number, Program::Prints(text.to_string()));
        let word = line.split(' ').next().unwrap_or_default().to_string();
        if self.kind.marks && !word.is_empty() {
            all.push(print("\x1b]133;C\x07"));
        }
        match word.as_str() {
            "" => all.push(print(&self.prompt())),
            // The shell's own, so nothing is in front of it.
            "read" | "value" => {
                all.push(Do::Act(number, Program::EditsLine(false)));
                if let Some(question) = line.split_once(' ') {
                    all.push(print(question.1));
                }
                self.running = Some((line, 0));
            }
            "ask" | "serve" | "forge" => {
                all.push(Do::Act(number, Program::Starts));
                all.push(Do::Act(number, Program::EditsLine(false)));
                if word == "forge" {
                    all.push(print("\x1b]133;A\x07\x1b]133;C\x07\x1b]133;D;0\x07"));
                    return self.back(1, all, number);
                }
                all.push(print(if word == "ask" { "Proceed? [y/N] " } else { "ready\r\n" }));
                self.running = Some((line, 0));
            }
            "exit" => {
                self.ended = true;
                all.push(Do::Act(number, Program::Ends(0)));
            }
            "exec" => {
                all.push(Do::Act(number, Program::Becomes("cat".into())));
                all.push(Do::Act(number, Program::EditsLine(false)));
                self.running = Some((line, 0));
            }
            "cd" => {
                self.folder = if line.ends_with('/') { "/" } else { "/home/user" };
                all.push(Do::Act(number, Program::MovesTo(self.folder.into())));
                self.back(0, all, number);
            }
            "many" => {
                let text: String = (0..260).map(|number| format!("row {number}\r\n")).collect();
                all.push(print(&text));
                self.back(0, all, number);
            }
            "false" => self.back(1, all, number),
            "quiet" => self.back(0, all, number),
            _ => {
                all.push(print(&format!("ran {line}\r\n")));
                self.back(0, all, number);
            }
        }
    }
}

struct Walk {
    name: String,
    editor: Editor,
    screen: RenderBuffer,
    runtime: Runtime,
    script: Script,
    /// Red refuses what the user answered if the turn is over.
    turn: TurnId,
    size: (usize, usize),
    still: bool,
    kinds: Vec<Kind>,
    shells: Vec<Shell>,
    /// Calls in their order, and where their answers come out.
    calls: Vec<Option<oneshot::Receiver<Answer>>>,
    /// What the messages name that aren't sent yet.
    named: Vec<BufferId>,
    steps: Vec<Value>,
    panes: Value,
    question: bool,
}

fn resizes(asked: &[(usize, Value)]) -> Vec<Value> {
    asked.iter().filter_map(|(number, what)| Some(json!([number, what.get("resize")?[0], what["resize"][1]]))).collect()
}

/// How a scene differs from the usual one.
#[derive(Clone)]
struct Setting {
    size: (usize, usize),
    still: bool,
    /// Of the first shell, the second and so on. The last one counts for the rest.
    kinds: Vec<Kind>,
}

impl Default for Setting {
    fn default() -> Self {
        Self { size: (130, 24), still: false, kinds: vec![PLAIN] }
    }
}

impl Walk {
    fn new(name: String, setting: Setting) -> anyhow::Result<Self> {
        begin(true);
        enable();
        let mut config: Config = toml::from_str(include_str!("../../../default_config.toml"))?;
        config.lsp.servers.clear();
        config.clipboard.enabled = false;
        config.agent.reduced_motion = setting.still;
        config.terminal.shell = Some("/bin/sh".to_string());
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let source = Buffer::new(Some("source.txt".into()), "my draft\n".into());
        let mut editor = Editor::with_size(lsp, setting.size.0, setting.size.1, config, Theme::default(), vec![source])?;
        editor.test_disable_terminal_output();
        let (agents, script) = open_scripted();
        editor.agent_manager.replace_agents(agents);
        let turn = TurnId::mint();
        for session in [SESSION, "other"] {
            editor.agent_manager.mark_session_active(session);
            editor.agent_manager.set_turn_id(session, turn.as_uuid().to_string());
        }
        let screen = RenderBuffer::new(setting.size.0, setting.size.1, &Style::default());
        Ok(Self {
            name,
            editor,
            screen,
            runtime: Runtime::new(),
            script,
            turn,
            size: setting.size,
            still: setting.still,
            kinds: setting.kinds,
            shells: vec![],
            calls: vec![],
            named: vec![],
            steps: vec![],
            panes: json!([]),
            question: false,
        })
    }

    async fn play(name: &str, setting: Setting, all: Vec<Do>) -> anyhow::Result<Value> {
        let mut walk = Self::new(name.to_string(), setting)?;
        for what in all {
            walk.step(what).await?;
        }
        Ok(walk.finish())
    }

    async fn random(seed: u64) -> anyhow::Result<Value> {
        let mut random = Random(93_000 + seed);
        let setting = scenes::random_setting(&mut random);
        let mut walk = Self::new(format!("random_{seed}"), setting)?;
        walk.step(Do::Open(None)).await?;
        if random.below(4) > 0 {
            walk.step(Do::HandOver("shell")).await?;
        }
        for _ in 0..40 {
            let waits = walk.calls.iter().any(Option::is_some);
            let what = scenes::random_step(&mut random, waits, walk.question, walk.shells.len());
            walk.step(what).await?;
        }
        Ok(walk.finish())
    }

    fn finish(self) -> Value {
        json!({"name": self.name, "size": self.size, "still": self.still, "steps": self.steps})
    }

    /// One step, and then whatever the shells make of what red typed.
    async fn step(&mut self, what: Do) -> anyhow::Result<()> {
        let mut todo = std::collections::VecDeque::from([what]);
        while let Some(what) = todo.pop_front() {
            for (number, input) in self.one(what).await? {
                if let Some(shell) = self.shells.get_mut(number - 1) {
                    todo.extend(shell.hear(number, &input));
                }
            }
        }
        Ok(())
    }

    fn id(&self, handle: &str) -> Option<BufferId> {
        self.editor.terminals.own_terminal(handle)
    }

    async fn one(&mut self, what: Do) -> anyhow::Result<Vec<(usize, String)>> {
        let mut step = json!({});
        self.editor.last_error = None;
        let now = clock();
        match what {
            Do::Open(command) => {
                self.editor.open_terminal(command.map(str::to_string), &mut self.screen).await?;
                step["do"] = json!(["open", command]);
                let kind = *self.kinds.get(self.shells.len()).or(self.kinds.last()).expect("a kind");
                let running = command.map(|command| (command.to_string(), 0));
                let shell = Shell { kind, line: String::new(), folder: "/home/user/project", running, ended: false };
                let number = self.shells.len() + 1;
                act(number, Program::MovesTo(shell.folder.into()))?;
                if command.is_none() {
                    act(number, Program::EditsLine(true))?;
                    act(number, Program::Prints(shell.prompt()))?;
                    step["prompt"] = json!(shell.prompt());
                }
                self.shells.push(shell);
                // Such as that there's no room for a window.
                self.editor.last_error = None;
            }
            Do::Type(handle, text) => {
                step["do"] = json!(["type", handle, text]);
                self.type_text(handle, &text);
            }
            Do::Call(session, name, arguments) => {
                step["do"] = json!(["call", session, name, arguments]);
                let (sender, reply) = oneshot::channel();
                let call = EditorToolCall::parse(name, arguments).map_err(|error| anyhow::anyhow!("{error:?}"))?;
                anyhow::ensure!(Editor::is_about_own_terminal(&call), "not about the user's: {name}");
                let request = EditorToolRequest { session_id: SessionId::from_raw(session.to_string()), turn: Some(self.turn), call };
                self.calls.push(Some(reply));
                self.editor.dispatch_own_terminal(PendingEditorTool { request, response: sender.into() }, now);
                self.note_question(&mut step);
            }
            Do::Wait(ms) => {
                step["do"] = json!(["wait", ms]);
                wait(ms);
            }
            Do::TakeBack(handle) => {
                step["do"] = json!(["take_back", handle]);
                if let Some(id) = self.id(handle) {
                    self.editor.take_own_terminal_back(id);
                }
            }
            Do::Mention(text) => {
                step["do"] = json!(["mention", text]);
                self.editor.allow_terminal_requests();
                for id in self.editor.terminals_named_in(&text) {
                    if !self.named.contains(&id) { self.named.push(id); }
                }
            }
            Do::Send(session) => {
                step["do"] = json!(["send", session]);
                let named = std::mem::take(&mut self.named);
                let (shared, note) = self.editor.terminals_to_share(session, &named);
                self.editor.share_named_terminals(session, &shared);
                step["note"] = json!(note);
            }
            Do::Forget => {
                step["do"] = json!(["forget"]);
                self.named.clear();
            }
            Do::Answer(access) => {
                step["do"] = json!(["answer", access]);
                if let Some(id) = self.editor.agent_edit_decisions.approval_id() {
                    self.editor.answer_terminal_request(id, access);
                }
                self.question = false;
            }
            Do::HandOver(handle) => {
                step["do"] = json!(["hand_over", handle]);
                if let Some(id) = self.id(handle) {
                    let error = self.editor.share_terminal(id, SESSION, TerminalAccess::Run).err();
                    step["refused"] = json!(error.map(|error| error.to_string()));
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
            Do::Close(handle) => {
                step["do"] = json!(["close", handle]);
                if let Some(id) = self.id(handle) {
                    self.editor.close_terminal(id, &mut self.screen).await?;
                }
            }
            Do::Act(number, does) => {
                step["do"] = json!(["act", number, does]);
                act(number, does)?;
            }
        }
        let said = self.editor.last_error.take();
        // A new size counts as output, so it matters whether it comes before or after red reads.
        let mut asked = terminals_asked();
        let before = resizes(&asked);
        self.editor.service_terminals(&mut self.screen).await?;
        // Whether a program that ended keeps its window is the business of others.
        self.editor.last_error = None;
        self.editor.service_shared_terminals_at(clock());
        let followed = self.editor.last_error.take();
        if said.is_some() || followed.is_some() {
            step["messages"] = json!([said, followed]);
        }
        let later = terminals_asked();
        let resized = [before, resizes(&later)];
        if resized.iter().any(|all| !all.is_empty()) {
            step["resized"] = json!(resized);
        }
        asked.extend(later);
        if let Some(run) = asked.iter().find_map(|(_, what)| what.get("run")) {
            step["size"] = run["size"].clone();
        }
        Ok(self.note(step, asked))
    }

    fn type_text(&mut self, handle: &str, text: &str) {
        let Some(pane) = self.id(handle).and_then(|id| self.editor.terminals.pane_mut(id)) else {
            return;
        };
        for c in text.chars() {
            // As in `terminal_key_event`, which only reaches the active window.
            if !pane.user_has_control() {
                return;
            }
            let (code, modifiers) = match c {
                '\n' => (KeyCode::Enter, KeyModifiers::NONE),
                '\x03' => (KeyCode::Char('c'), KeyModifiers::CONTROL),
                _ => (KeyCode::Char(c), KeyModifiers::NONE),
            };
            if code == KeyCode::Enter {
                pane.note_enter();
            }
            pane.session.send_key(&KeyEvent::new(code, modifiers));
        }
    }

    fn note_question(&mut self, step: &mut Value) {
        let Some((id, terminal, access)) = self.editor.agent_edit_decisions.asked_terminal() else {
            return;
        };
        if !std::mem::replace(&mut self.question, true) {
            let dialog = self.editor.own_terminal_dialog(id, &terminal, access);
            step["question"] = json!(QUESTION.take().filter(|_| dialog.is_some()));
        }
    }

    /// Notes what came out of a step, and returns what red typed.
    fn note(&mut self, mut step: Value, asked: Vec<(usize, Value)>) -> Vec<(usize, String)> {
        let inputs = asked.iter().filter_map(|(number, what)| Some((*number, what["input"].as_str()?.to_string())));
        let inputs = inputs.collect();
        let told: Vec<_> = asked.iter().filter(|(_, what)| what.get("run").is_none() && what.get("resize").is_none()).collect();
        if !told.is_empty() {
            step["asked"] = json!(told);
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
        let panes = self.recorded();
        if panes != self.panes {
            step["panes"] = panes.clone();
            self.panes = panes;
        }
        self.steps.push(step);
        inputs
    }

    fn recorded(&self) -> Value {
        let now = clock();
        let at = |time: Instant| passed().unwrap_or_default() - now.saturating_duration_since(time).as_millis() as i64
            + time.saturating_duration_since(now).as_millis() as i64;
        let panes = self.editor.terminals.own_terminals().map(|pane| {
            let job = pane.job.as_ref().map(|job| {
                let step = match job.step {
                    Step::Clearing(until) => json!(["clearing", at(until)]),
                    Step::Typed(since, from) => json!(["typed", at(since), from]),
                    Step::Running(since, before) => json!(["running", at(since), before]),
                    Step::Ended { code, elapsed } => json!(["ended", code, elapsed.as_millis() as u64]),
                };
                json!({"line": job.line, "prompt": job.prompt, "cleared": job.cleared, "step": step,
                    "started": at(job.started), "waiters": job.waiters.len(), "asking": job.asking.map(at)})
            });
            json!({
                "name": pane.name(),
                "size": pane.session.size(),
                "share": pane.share.as_ref().map(|share| json!([share.session, share.access])),
                "job": job,
                "agent_ran": pane.agent_ran,
                "handoff": pane.handoff.map(at),
                "read_only": !pane.user_has_control(),
                "idle": pane.is_idle(),
                "may_copy": pane.may_copy(),
                "status": pane.job_status(now),
                "typing": pane.typing(now, self.still),
                "exited": pane.exit_status().is_some(),
            })
        });
        json!(panes.collect::<Vec<_>>())
    }
}
