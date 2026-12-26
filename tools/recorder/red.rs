//! Records what the editor does with every input that a test sends it. This isn't part of red: `tools/recorder/setup`
//! adds it to our copy as `src/editor/recorder.rs`, and `red.patch` calls it from the three functions every input
//! goes through.
//!
//! With `RED_RECORD=FOLDER`, each editor writes one JSON file when it's dropped. The file starts with everything
//! needed to build the same editor again (`Start`), then has one `Step` for each input. `examples/replay.rs` builds
//! that editor and sends it the same inputs, which has to give the same file.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use anyhow::Context;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::*;
use crate::lsp::client::recorder::scripted;

pub mod completion;
pub mod diagnostic_cache;
pub mod flare;
pub mod graphics;
pub mod plugins;
pub mod rpc;
pub mod terminals;
pub mod viewport;

/// Recordings stay small enough to read. Tests with more than this measure speed.
const MOST_TEXT: usize = 100_000;
const MOST_FILES: usize = 60;

#[derive(Serialize, Deserialize, Clone)]
pub struct Recording {
    pub test: String,
    /// Every action that ran, also inside others. Tells which features the recording needs.
    pub actions: BTreeSet<String>,
    pub start: Start,
    pub steps: Vec<Step>,
    /// Colors and attributes that screen rows refer to by number.
    pub styles: Vec<Style>,
    /// Steps before which the test changed the editor in a way that `Input::Set` can't repeat.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changed_directly: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Start {
    pub size: (u16, u16),
    /// `None` stands for red's defaults.
    pub config: Option<Value>,
    pub theme: Option<Value>,
    /// Files in the test's own folder, by their path inside it.
    pub files: BTreeMap<String, String>,
    pub buffers: Vec<(Option<String>, String)>,
    pub state: Value,
    pub screen: Vec<Row>,
    /// Where red was started, for a recording with plugins or stand-in language servers. Red shows the path of a file and
    /// shortens it, so it has to be the same in every run. The names of files begin here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// Which of the languages in the config come from an installed plugin.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub package_languages: Vec<String>,
    /// The folder is a Git repository, and the files are its only commit.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub repository: bool,
    /// As in a step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub graphics: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Step {
    pub input: Input,
    /// "quit", or an error. Most inputs end without either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
    /// Parts of the state that changed.
    pub state: Value,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub screen: Vec<Row>,
    /// Changed files. `None` stands for a deleted one.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub files: BTreeMap<String, Option<String>>,
    /// What red sent to its language servers. Each message comes with the server's number, in the order they started.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sent: Vec<(usize, Value)>,
    /// What red did with the session behind Flare, and said in it. See `flare.rs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flare: Vec<Value>,
    /// What went to the terminal for the pictures on the screen, in the modes that send any. See `graphics.rs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub graphics: Vec<String>,
    /// What red did with the programs in its terminals. Each comes with the program's number, in the order they started.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terminals: Vec<(usize, Value)>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum Input {
    Action(Action),
    /// A key press, paste, mouse or window event, all the way through.
    Event(Event),
    /// An event that only gets looked up in the key bindings.
    Lookup(Event),
    /// One round of background work.
    Background,
    /// The clock goes on by this many milliseconds. Then rounds of background work follow until every request of a plugin
    /// has its answer, because threads look for files and text.
    Answers(u64),
    /// The plugins start. Always the first input of a recording with plugins.
    Plugins,
    /// A stand-in language server writes a message, and a round of background work follows. `to` is the number of the
    /// request it answers, in the order red sent them to this server, from 1. A session can ask for the last one with 0.
    Server {
        server: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<usize>,
        message: Value,
    },
    /// The program with this number in a terminal does something, and a round of background work follows. 0 is the last one.
    Terminal { program: usize, does: terminals::Program },
    /// The connection to a server breaks, and a round of background work follows.
    ServerFails { server: usize, reason: String },
    /// The clock goes on by this many milliseconds, in the editor and for its servers and plugins, and a round of
    /// background work follows.
    Wait(u64),
    /// Another program writes these files in the current folder, and a round of background work follows.
    Write(BTreeMap<String, String>),
    /// Rounds of background work, until code explore has read the project or a long file.
    Explored,
    /// The model behind Flare does something, and a round of background work follows.
    Flare(flare::Model),
    /// Rounds of background work, until Flare has looked through the project.
    Searched,
    /// The test itself changed these parts of the state.
    Set(Value),
}

/// What `Input::Set` can change. The place of the cursor on the screen follows from the others.
const SETTABLE: [&str; 11] = [
    "mode", "size", "windows", "buffers", "selection", "selection_start", "registers", "command", "search", "count",
    "screen_cursor",
];

/// Lets this thread's editors talk to stand-in language servers instead of real ones.
pub fn use_scripted_servers() {
    scripted::enable();
}

/// The time in every recording, 2026-01-01 12:00:00 UTC.
pub fn now() -> SystemTime {
    match std::env::var_os("RED_RECORD") {
        Some(_) => std::time::UNIX_EPOCH + Duration::from_secs(1_767_268_800),
        None => SystemTime::now(),
    }
}

/// One changed row of the screen: its text, and (cells, style) for each stretch of the same style.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct Row {
    pub y: usize,
    pub text: String,
    pub styles: Vec<(usize, usize)>,
}

#[derive(Default)]
pub(super) struct Recorder {
    folder: Option<PathBuf>,
    depth: usize,
    recording: Option<Recording>,
    state: Value,
    rows: Vec<Row>,
    files: BTreeMap<String, String>,
    /// The test's own folder, whose name is different in every run.
    root: Option<PathBuf>,
    /// Where red was started, if that's always the same folder.
    started: Option<PathBuf>,
    /// The input that a round of background work belongs to.
    asked: Option<Input>,
    /// When the last input was done. The servers' clock stands still until the next one.
    done: Option<Instant>,
}

impl Recorder {
    pub(super) fn from_env() -> Self {
        let mut recorder = Self::default();
        recorder.folder = std::env::var_os("RED_RECORD").map(PathBuf::from);
        recorder
    }

    pub(super) fn note_action(&mut self, action: &Action) {
        if let Some(recording) = &mut self.recording {
            let name = match serde_json::to_value(action) {
                Ok(Value::String(name)) => name,
                Ok(Value::Object(fields)) => fields.keys().next().cloned().unwrap_or_default(),
                _ => return,
            };
            recording.actions.insert(name);
        }
    }

    fn give_up(&mut self) {
        self.folder = None;
        self.recording = None;
    }
}

impl Editor {
    /// Call before an input. Returns whether it's the outermost one, for `record_after`.
    pub(super) fn record_before(&mut self, input: impl FnOnce() -> Input) -> bool {
        if self.recorder.folder.is_none() {
            return false;
        }
        self.recorder.depth += 1;
        if self.recorder.depth > 1 {
            return true;
        }
        if self.recorder.recording.is_none() {
            self.record_start();
        } else {
            self.record_direct_change();
        }
        let input = self.recorder.asked.take().unwrap_or_else(input);
        if let Some(recording) = &mut self.recorder.recording {
            recording.steps.push(Step {
                input,
                result: None,
                state: Value::Null,
                screen: Vec::new(),
                files: BTreeMap::new(),
                sent: Vec::new(),
                flare: Vec::new(),
                graphics: Vec::new(),
                terminals: Vec::new(),
            });
        }
        true
    }

    /// Notices what the test itself changed since the last input, and records that as an input of its own.
    fn record_direct_change(&mut self) {
        let changed = changed_state(&self.recorder.state, &self.recorded_state());
        let names: Vec<&str> = changed.as_object().into_iter().flatten().map(|(name, _)| name.as_str()).collect();
        let Some(recording) = &mut self.recorder.recording else {
            return;
        };
        if names.is_empty() {
            return;
        }
        let only_dirty = |buffers: &Value| match buffers {
            Value::Object(buffers) => buffers.values().all(|b| b.as_object().is_some_and(|b| b.keys().eq(["dirty"]))),
            _ => false,
        };
        let windows = |state: &Value| state["windows"].as_array().map(Vec::len);
        let can_set = names.iter().all(|name| SETTABLE.contains(name))
            && (!names.contains(&"windows") || windows(&changed) == windows(&self.recorder.state))
            && (!names.contains(&"buffers") || only_dirty(&changed["buffers"]));
        if !can_set {
            recording.changed_directly.push(format!("{}: {}", recording.steps.len(), names.join(", ")));
        }
        recording.steps.push(Step {
            input: Input::Set(changed),
            result: None,
            state: Value::Null,
            screen: Vec::new(),
            files: BTreeMap::new(),
            sent: Vec::new(),
            flare: Vec::new(),
            graphics: Vec::new(),
            terminals: Vec::new(),
        });
        self.record_step(None);
    }

    pub(super) fn record_after(&mut self, recorded: bool, result: Option<String>) {
        if !recorded || self.recorder.depth == 0 {
            return;
        }
        self.recorder.depth -= 1;
        if self.recorder.depth > 0 || self.recorder.recording.is_none() {
            return;
        }
        self.record_step(result);
    }

    /// Fills in what the last input did.
    fn record_step(&mut self, result: Option<String>) {
        let screen = self.recorded_rows();
        let graphics = graphics::sent(self);
        let state = self.recorded_state();
        let mut files = self.recorded_files();
        if !matches!(self.recorder.recording.as_ref().and_then(|r| r.steps.last()), Some(Step { input: Input::Answers(_), .. })) {
            // Packages are installed in the background, and only `Input::Answers` waits for that.
            let installs = |name: &String| name.starts_with("config/");
            files.retain(|name, _| !installs(name));
            files.extend(self.recorder.files.iter().filter(|(name, _)| installs(name)).map(|(name, text)| (name.clone(), text.clone())));
        }
        let too_long = self.buffer_manager.iter().any(|b| b.contents().len() > MOST_TEXT);
        if too_long || files.len() > MOST_FILES {
            return self.recorder.give_up();
        }
        let changed_state = changed_state(&self.recorder.state, &state);
        let changed_files = changed_files(&self.recorder.files, &files);
        self.recorder.state = state;
        self.recorder.files = files;
        let quits = self.guide_quits();
        if let Some(step) = self.recorder.recording.as_mut().and_then(|r| r.steps.last_mut()) {
            step.result = result;
            step.state = changed_state;
            step.screen = screen;
            step.files = changed_files;
            step.sent = scripted::sent();
            step.flare = flare::told(quits);
            step.graphics = graphics;
            step.terminals = terminals::asked();
        }
    }

    fn record_start(&mut self) {
        let test = std::thread::current().name().unwrap_or("main").to_string();
        let buffers: Vec<(Option<String>, String)> = self
            .buffer_manager
            .iter()
            .map(|buffer| (buffer.file.clone(), buffer.contents()))
            .collect();
        // plugins::play already knows the folder.
        if self.recorder.started.is_none() {
            self.recorder.root = if self.scripted_manager().is_some() {
                std::env::current_dir().ok()
            } else {
                buffers.iter().find_map(|(file, _)| own_folder(file.as_deref()?))
            };
        }
        let state = self.recorded_state();
        let files = self.recorded_files();
        if test == "main" && std::env::var_os("RED_REPLAY").is_none()
            || files.len() > MOST_FILES
            || buffers.iter().any(|(_, text)| text.len() > MOST_TEXT)
        {
            return self.recorder.give_up();
        }
        let config = serde_json::to_value(&self.config).ok();
        let theme = serde_json::to_value(&self.theme).ok();
        self.recorder.recording = Some(Recording {
            test,
            actions: BTreeSet::new(),
            start: Start {
                size: self.size,
                config: config.filter(|c| Some(c) != serde_json::to_value(Config::default()).ok().as_ref()),
                theme: theme.filter(|t| Some(t) != serde_json::to_value(Theme::default()).ok().as_ref()),
                files: files.clone(),
                buffers,
                state: state.clone(),
                screen: Vec::new(),
                folder: match self.scripted_manager() {
                    Some(_) => std::env::current_dir().ok(),
                    None => self.recorder.started.clone(),
                },
                package_languages: BTreeSet::from_iter(self.config.package_language_ids.iter().cloned()).into_iter().collect(),
                repository: self.scripted_manager().is_some() && Path::new(".git").is_dir(),
                graphics: Vec::new(),
            },
            steps: Vec::new(),
            styles: Vec::new(),
            changed_directly: Vec::new(),
        });
        self.recorder.state = state;
        self.recorder.files = files;
        let screen = self.recorded_rows();
        let graphics = graphics::sent(self);
        if let Some(recording) = &mut self.recorder.recording {
            recording.start.screen = screen;
            recording.start.graphics = graphics;
        }
    }

    /// What a user or a plugin can notice, apart from the screen itself. Names say what red calls it.
    fn recorded_state(&self) -> Value {
        let windows: Vec<Value> = self
            .window_manager
            .windows()
            .iter()
            .map(|w| {
                json!({
                    "buffer": w.buffer_index, "x": w.position.x, "y": w.position.y, "size": w.size,
                    "vx": w.vx, "vtop": w.vtop, "vleft": w.vleft, "skipcol": w.skipcol, "wrap": w.wrap, "cx": w.cx, "cy": w.cy,
                })
            })
            .collect();
        let buffers: Vec<Value> = self
            .buffer_manager
            .iter()
            .map(|b| json!({"name": b.name(), "text": b.contents(), "dirty": b.is_dirty()}))
            .collect();
        let registers: BTreeMap<String, &Content> =
            self.registers.iter().map(|(name, content)| (name.to_string(), content)).collect();
        let mut state = json!({
            "mode": self.mode,
            "size": self.size,
            "windows": windows,
            "active_window": self.window_manager.active_window_id(),
            "buffers": buffers,
            "selection": self.test_selection(),
            "selection_start": self.selection_start.map(|point| (point.x, point.y)),
            "registers": registers,
            "command": self.command.text(),
            "search": self.search_term,
            "error": self.last_error,
            "message": self.transient_message.as_ref().map(|m| &m.text),
            "dialog": self.current_dialog.as_ref().map(|d| d.shortcut_context().to_string()),
            "waiting": self.waiting_command.is_some() || self.waiting_key_action.is_some(),
            "count": self.repeater,
            "screen_cursor": self.render_cursor_position(),
        });
        // Only plugins write here, so the other recordings don't have it.
        let storage: BTreeMap<_, _> = self.preferences.plugin_storage_snapshot().into_iter().collect();
        if !storage.is_empty() {
            state["storage"] = json!(storage);
        }
        let terminals = self.recorded_terminals();
        if !terminals.is_null() {
            state["terminals"] = terminals;
        }
        state
    }

    /// Paints the whole screen and returns the rows that differ from the last time.
    fn recorded_rows(&mut self) -> Vec<Row> {
        let (width, height) = (usize::from(self.size.0), usize::from(self.size.1));
        let mut screen = RenderBuffer::new(width, height, &Style::default());
        if width == 0 || self.render(&mut screen).is_err() {
            return Vec::new();
        }
        // Pictures of one frame don't drop each other, so a few rounds are enough.
        let mut rounds = 0;
        while graphics::wait_for_pictures(self) {
            rounds += 1;
            assert!(rounds < 20, "the pictures on the screen never stop loading");
            screen = RenderBuffer::new(width, height, &Style::default());
            if self.render(&mut screen).is_err() {
                return Vec::new();
            }
        }
        let Some(recording) = &mut self.recorder.recording else {
            return Vec::new();
        };
        let mut rows: Vec<Row> = Vec::new();
        for (y, cells) in screen.cells.chunks(screen.width).enumerate() {
            let mut styles: Vec<(usize, usize)> = Vec::new();
            for cell in cells {
                let known = recording.styles.iter().position(|style| *style == cell.style);
                let number = known.unwrap_or_else(|| {
                    recording.styles.push(cell.style.clone());
                    recording.styles.len() - 1
                });
                match styles.last_mut() {
                    Some((cells, last)) if *last == number => *cells += 1,
                    _ => styles.push((1, number)),
                }
            }
            rows.push(Row {
                y,
                text: cells.iter().map(|cell| cell.text.as_str()).collect(),
                styles,
            });
        }
        let changed = rows.iter().filter(|row| self.recorder.rows.get(row.y) != Some(row)).cloned().collect();
        self.recorder.rows = rows;
        changed
    }

    fn recorded_files(&self) -> BTreeMap<String, String> {
        let mut files = BTreeMap::new();
        if let Some(root) = &self.recorder.root {
            read_files(root, root, &mut files);
        }
        files
    }

    /// Repeats what a test changed directly, or puts a new editor into the state a recording starts with.
    #[doc(hidden)]
    pub fn replay_set(&mut self, state: &Value) -> anyhow::Result<()> {
        let state = state.as_object().context("the state is an object")?;
        let number = |value: &Value| value.as_u64().unwrap_or_default() as usize;
        if let Some(size) = state.get("size") {
            let size: (u16, u16) = serde_json::from_value(size.clone())?;
            if size != self.size {
                self.test_set_size(size.0, size.1);
            }
        }
        if let Some(command) = state.get("command").and_then(Value::as_str) {
            if command != self.command.text() {
                self.test_set_commandline(Mode::Command, command);
            }
        }
        if let Some(mode) = state.get("mode") {
            self.mode = serde_json::from_value(mode.clone())?;
        }
        if let Some(windows) = state.get("windows").and_then(Value::as_array) {
            for (mine, window) in self.window_manager.windows_mut().into_iter().zip(windows) {
                (mine.vx, mine.vtop) = (number(&window["vx"]), number(&window["vtop"]));
                (mine.vleft, mine.skipcol) = (number(&window["vleft"]), number(&window["skipcol"]));
                (mine.cx, mine.cy) = (number(&window["cx"]), number(&window["cy"]));
                mine.buffer_index = number(&window["buffer"]);
                mine.wrap = window["wrap"] == true;
            }
        }
        let dirty: Vec<(usize, bool)> = match state.get("buffers") {
            Some(Value::Array(all)) => all.iter().map(|b| b["dirty"] == true).enumerate().collect(),
            Some(Value::Object(some)) => some.iter().filter_map(|(i, b)| Some((i.parse().ok()?, b["dirty"] == true))).collect(),
            _ => Vec::new(),
        };
        for (index, dirty) in dirty {
            if let Some(buffer) = self.buffer_manager.get_mut(index) {
                buffer.dirty = dirty;
            }
        }
        if let Some(registers) = state.get("registers") {
            self.registers = serde_json::from_value(registers.clone())?;
        }
        if let Some(search) = state.get("search") {
            self.search_term = search.as_str().unwrap_or_default().to_string();
        }
        if let Some(count) = state.get("count") {
            self.repeater = serde_json::from_value(count.clone())?;
        }
        if let Some(selection) = state.get("selection") {
            let selection: Option<(usize, usize, usize, usize)> = serde_json::from_value(selection.clone())?;
            self.selection = selection.map(|(x0, y0, x1, y1)| Rect { x0, y0, x1, y1 });
        }
        if let Some(start) = state.get("selection_start") {
            let start: Option<(usize, usize)> = serde_json::from_value(start.clone())?;
            self.selection_start = start.map(|(x, y)| Point { x, y });
        }
        Ok(())
    }

    fn scripted_manager(&mut self) -> Option<&mut crate::lsp::LspManager> {
        let lsp: &mut dyn std::any::Any = &mut *self.lsp;
        lsp.downcast_mut().filter(|_| scripted::enabled())
    }

    /// The time since the last input doesn't count for the servers.
    fn forget_idle_time(&mut self) {
        let idle = self.recorder.done.map(|done| done.elapsed());
        if let (Some(idle), Some(manager)) = (idle, self.scripted_manager()) {
            crate::lsp::manager::recorder::postpone(manager, idle, true);
        }
    }

    #[doc(hidden)]
    pub async fn replay_input(&mut self, input: Input) -> anyhow::Result<()> {
        self.forget_idle_time();
        let result = self.replay_one(input).await;
        self.recorder.done = Some(Instant::now());
        result
    }

    async fn replay_one(&mut self, input: Input) -> anyhow::Result<()> {
        match input.clone() {
            Input::Action(action) => self.test_execute_production_action(action).await,
            Input::Event(event) => self.test_execute_event(event).await,
            Input::Lookup(event) => self.test_handle_event_with_runtime(event, &Runtime::new()).map(|_| ()),
            Input::Background => self.test_service_background().await,
            Input::Plugins | Input::Answers(_) => anyhow::bail!("recorder::plugins plays these"),
            Input::Server { server, to, message } => {
                let to = to.map(|to| if to == 0 { scripted::asked(server) } else { to });
                let input = Input::Server { server, to, message: message.clone() };
                scripted::say(server, message, to).await;
                self.background_after(input).await
            }
            Input::Terminal { program, does } => {
                terminals::act(program, does)?;
                self.background_after(input).await
            }
            Input::ServerFails { server, reason } => {
                scripted::fail(server, reason).await;
                self.background_after(input).await
            }
            Input::Wait(time) => {
                // Time alone can change the screen, so the step begins before it goes on.
                let recorded = self.record_before(|| input);
                if let Some(manager) = self.scripted_manager() {
                    crate::lsp::manager::recorder::postpone(manager, Duration::from_millis(time), false);
                    plugins::wait(time);
                    scripted::time_passes();
                }
                let result = self.test_service_background().await;
                self.record_after(recorded, result.as_ref().err().map(|error| error.to_string()));
                result
            }
            Input::Write(files) => {
                for (name, text) in files {
                    std::fs::write(name, text)?;
                }
                self.background_after(input).await
            }
            Input::Explored => self.test_finish_exploring().await,
            Input::Flare(does) => {
                flare::does(does);
                self.background_after(input).await
            }
            Input::Searched => self.finish_flare_search().await,
            // The next input notices the change and records it.
            Input::Set(state) => self.replay_set(&state),
        }
    }

    /// All rounds count as one input, however long the thread takes.
    async fn test_finish_exploring(&mut self) -> anyhow::Result<()> {
        let recorded = self.record_before(|| Input::Explored);
        let mut result = Ok(());
        while result.is_ok() && (self.explore_index.is_some() || self.explore_buffer_parse.is_some()) {
            std::thread::sleep(Duration::from_millis(1));
            result = self.test_service_background().await;
        }
        self.record_after(recorded, result.as_ref().err().map(|error| error.to_string()));
        result
    }

    async fn background_after(&mut self, input: Input) -> anyhow::Result<()> {
        self.recorder.asked = Some(input);
        self.test_service_background().await
    }
}

/// What differs in `now`, with the names of the values that plugins removed from their storage.
fn changed_state(before: &Value, now: &Value) -> Value {
    let mut changed = changed_parts(before, now);
    let stored = |state: &Value| state["storage"].as_object().cloned().unwrap_or_default();
    let left = stored(now);
    let removed: Vec<String> = stored(before).into_iter().map(|(name, _)| name).filter(|name| !left.contains_key(name)).collect();
    if !removed.is_empty() {
        changed["storage_removed"] = json!(removed);
    }
    // Without terminals, the state doesn't name them at all.
    if !before["terminals"].is_null() && now["terminals"].is_null() {
        changed["terminals"] = Value::Null;
    }
    changed
}

/// The parts of `now` that differ from `before`. Lists only name the items that changed.
fn changed_parts(before: &Value, now: &Value) -> Value {
    match (before, now) {
        (Value::Object(before), Value::Object(now)) => now
            .iter()
            .filter(|(name, value)| before.get(*name) != Some(value))
            .map(|(name, value)| {
                let part = match (before.get(name), value) {
                    (Some(Value::Array(old)), Value::Array(new)) if name == "buffers" && old.len() == new.len() => {
                        let changed = old.iter().zip(new).enumerate().filter(|(_, (old, new))| old != new);
                        json!(changed.map(|(i, (old, new))| (i.to_string(), changed_parts(old, new))).collect::<BTreeMap<_, _>>())
                    }
                    (Some(old @ Value::Object(_)), new) if name == "storage" => changed_parts(old, new),
                    _ => value.clone(),
                };
                (name.clone(), part)
            })
            .collect(),
        _ => now.clone(),
    }
}

fn changed_files(before: &BTreeMap<String, String>, now: &BTreeMap<String, String>) -> BTreeMap<String, Option<String>> {
    let written = now.iter().filter(|(name, text)| before.get(*name) != Some(text));
    let deleted = before.keys().filter(|name| !now.contains_key(*name));
    written
        .map(|(name, text)| (name.clone(), Some(text.clone())))
        .chain(deleted.map(|name| (name.clone(), None)))
        .collect()
}

/// The folder inside the temporary folder that a test has made for itself.
fn own_folder(file: &str) -> Option<PathBuf> {
    let temporary = std::env::temp_dir();
    let resolved = temporary.canonicalize().ok()?;
    let (base, rest) = [&temporary, &resolved]
        .into_iter()
        .find_map(|base| Some((base.clone(), Path::new(file).strip_prefix(base).ok()?.to_path_buf())))?;
    let folder = base.join(rest.components().next()?);
    folder.is_dir().then_some(folder)
}

fn read_files(root: &Path, folder: &Path, files: &mut BTreeMap<String, String>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if files.len() > MOST_FILES || path.is_symlink() || path.ends_with(".git") || path == root.join("red.log") {
            continue;
        }
        if path.is_dir() {
            read_files(root, &path, files);
        } else if let (Ok(name), Ok(text)) = (path.strip_prefix(root), std::fs::read_to_string(&path)) {
            files.insert(name.to_string_lossy().into_owned(), text);
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        let (Some(folder), Some(recording)) = (&self.folder, &self.recording) else {
            return;
        };
        if std::thread::panicking() || recording.steps.is_empty() {
            return;
        }
        // Two editors in one test get a number each.
        static WRITING: Mutex<()> = Mutex::new(());
        let _one_at_a_time = WRITING.lock();
        let name = recording.test.replace("::", ".");
        let path = (1..)
            .map(|n| folder.join(if n == 1 { format!("{name}.json") } else { format!("{name}-{n}.json") }))
            .find(|path| !path.exists());
        if let (Some(path), Ok(mut text)) = (path, serde_json::to_string(recording)) {
            // Husk's server is red itself.
            if let Ok(program) = std::env::current_exe() {
                text = text.replace(&*program.to_string_lossy(), "{program}");
            }
            if let Some(root) = self.root.as_ref().filter(|_| recording.start.folder.is_none()) {
                let resolved = root.canonicalize().unwrap_or_else(|_| root.clone());
                text = text
                    .replace(&*resolved.to_string_lossy(), "{folder}")
                    .replace(&*root.to_string_lossy(), "{folder}");
            }
            let _ = std::fs::write(path, text);
        }
    }
}
