//! Conversations that red saves for a folder, for `red/editor/fixtures/agent_continuity.jsonl`: walks in which up to three
//! editors start, talk, forget, quit and crash in the same folders, while files in the store are damaged and repaired.
//!
//! Each line is `[[step, state], ...]`, and null stands for the same state as before. ROOT is the folder of the walk, and
//! ONE, LINK, TWO and GONE stand for the hashes of its workspaces. LINK is a link to "one", so it has the same hash.
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};

use super::{pick, Buffer, Config, Editor, Random, Theme};
use crate::agent_conversation::{AgentConversationSnapshot, NATIVE_CODEX_CONTRACT};

const WALKS: usize = 90;
const STEPS: usize = 30;
const EDITORS: usize = 3;
const WORKSPACES: [&str; 4] = ["one", "link", "two", "gone"];
const BACKENDS: [&str; 3] = ["codex", "native", "claude"];
const TEXTS: [&str; 5] = ["Remember HERON", "two\nlines", "日本語", " ", "last"];
const MINUTE: u64 = 60_000;
/// Far enough from the next unit that a slow run says the same.
const AGES: [u64; 8] = [0, 90_000, 5 * MINUTE + 9_000, 61 * MINUTE, 150 * MINUTE, 25 * 60 * MINUTE, 90 * 24 * 60 * MINUTE, u64::MAX];

pub fn walks() -> anyhow::Result<Vec<Value>> {
    let back = std::env::current_dir()?;
    let mut rows = Vec::new();
    for number in 0..WALKS {
        let mut walk = Walk::new(number)?;
        for _ in 0..STEPS {
            let step = walk.next_step();
            walk.take(step)?;
        }
        rows.push(walk.finish()?);
    }
    rows.push(ages()?);
    for backend in BACKENDS {
        for steps in rare(backend) {
            let mut walk = Walk::new(rows.len())?;
            for step in steps { walk.take(step)?; }
            rows.push(walk.finish()?);
        }
    }
    std::env::set_current_dir(back)?;
    Ok(rows)
}

/// What the random walks seldom reach, because it needs several steps in the right order.
fn rare(backend: &str) -> Vec<Vec<Value>> {
    let start = |slot: usize, folder: &str| json!(["start", slot, backend, folder, null, null]);
    let resume = |slot: usize, folder: &str| json!(["start", slot, backend, folder, saved(backend, folder, 2), null]);
    let say = |slot: usize, folder: &str, thread: &str| json!(["say", slot, folder, thread, "hello"]);
    let save = |slot: usize, force: bool| json!(["save", slot, force]);
    let wait = |slot: usize| json!(["wait", slot, 2_000]);
    let broken = |kind: &str| json!(["break", backend, "one", kind]);
    let record = json!(["record", backend, "one", saved(backend, "one", 2), 90_000]);
    let mend = json!(["mend"]);
    vec![
        // The record of a folder that the conversation left can't be removed at first.
        vec![start(0, "one"), say(0, "one", "t0"), save(0, true), broken("json"), say(0, "two", "t1"), save(0, true), save(0, false),
            wait(0), save(0, false), say(0, "two", "t1"), save(0, true), mend.clone(), save(0, false), wait(0), save(0, false),
            start(1, "one"), say(1, "one", "t2"), save(1, true), json!(["quit", 0]), json!(["quit", 1]), start(2, "two")],
        // The same for a forgotten one, which then comes back to life in another folder.
        vec![start(0, "one"), say(0, "one", "t0"), save(0, true), broken("json"), json!(["forget", 0]), save(0, true), wait(0),
            save(0, false), say(0, "two", "t1"), save(0, true), mend.clone(), json!(["quit", 0]), start(1, "one"), start(2, "two")],
        // Nobody can tell who owns the folder.
        vec![record.clone(), broken("lock"), start(0, "one"), say(0, "one", "t0"), save(0, true), mend.clone(), save(0, true),
            json!(["quit", 0]), start(1, "one")],
        vec![broken("lock"), resume(0, "one"), say(0, "one", "t0"), save(0, true), mend.clone(), wait(0), save(0, false)],
        // No folder for any record.
        vec![json!(["block"]), start(0, "one"), say(0, "one", "t0"), save(0, false), save(0, true), resume(1, "two"),
            json!(["unblock"]), save(0, false), wait(0), save(0, false), json!(["quit", 0]), start(0, "link")],
        // The same folder by two names, and one that's gone.
        vec![start(0, "two"), say(0, "link/gone", "t0"), save(0, true), json!(["quit", 0]),
            json!(["start", 1, backend, "two", saved(backend, "link/gone", 2), null]), save(1, true), json!(["quit", 1])],
        vec![start(0, "one"), say(0, "one", "t0"), save(0, true), say(0, "link", "t1"), save(0, true), say(0, "gone", "t2"),
            save(0, true), json!(["quit", 0]), start(1, "link"), json!(["start", 2, backend, "two", saved(backend, "gone", 2), null])],
        // Who comes second stays second, even when the first one is gone.
        vec![resume(0, "one"), resume(1, "one"), start(2, "one"), save(0, true), say(1, "one", "t1"), save(1, true), json!(["quit", 0]),
            say(1, "one", "t1"), save(1, true), start(2, "one"), json!(["crash", 2]), start(0, "one")],
        // A running turn saves less often.
        vec![start(0, "one"), json!(["busy", 0, true]), say(0, "one", "t0"), save(0, false), say(0, "one", "t0"), wait(0), save(0, false),
            wait(0), wait(0), wait(0), save(0, false), wait(0), save(0, false), say(0, "one", "t0"), wait(0), json!(["busy", 0, false]),
            save(0, false)],
    ]
}

/// Every age, each found by a new editor.
fn ages() -> anyhow::Result<Value> {
    let mut walk = Walk::new(WALKS)?;
    for age in AGES {
        walk.take(json!(["record", "codex", "one", saved("codex", "one", 1), age]))?;
        walk.take(json!(["start", 0, "codex", "one", null, null]))?;
        walk.take(json!(["crash", 0]))?;
    }
    walk.finish()
}

struct Walk {
    random: Random,
    root: PathBuf,
    editors: [Option<Editor>; EDITORS],
    rows: Vec<Value>,
    last: Value,
}

impl Walk {
    fn new(number: usize) -> anyhow::Result<Self> {
        let root = std::env::temp_dir().join(format!("red-continuity-{}-{number}", std::process::id()));
        std::fs::create_dir_all(root.join("one"))?;
        std::fs::create_dir_all(root.join("two"))?;
        let root = root.canonicalize()?;
        std::os::unix::fs::symlink(root.join("one"), root.join("link"))?;
        std::fs::write(root.join("one/a.rs"), "zero\none\ntwo\n")?;
        Ok(Self { random: Random(900 + number as u64), root, editors: [const { None }; EDITORS], rows: vec![], last: Value::Null })
    }

    fn finish(self) -> anyhow::Result<Value> {
        std::env::set_current_dir(std::env::temp_dir())?;
        std::fs::remove_dir_all(&self.root)?;
        Ok(json!(self.rows))
    }

    /// Mostly what one editor does, so that the walks get somewhere.
    fn next_step(&mut self) -> Value {
        let random = &mut self.random;
        let slot = if random.below(2) == 0 { 0 } else { random.below(EDITORS) };
        let backend = if random.below(3) == 0 { pick(random, &BACKENDS) } else { "codex" };
        let workspace = if random.below(3) == 0 { pick(random, &WORKSPACES) } else { "one" };
        let count = random.below(4);
        if self.editors[slot].is_none() && random.below(4) > 0 {
            let resumed = if random.below(4) == 0 { saved(backend, workspace, count) } else { Value::Null };
            let kept = pick(random, &[None, None, None, Some("You: before\n"), Some(" \n")]);
            // Nobody can work in a folder that's gone.
            let folder = if workspace == "gone" { "two" } else { workspace };
            return json!(["start", slot, backend, folder, resumed, kept]);
        }
        let thread = format!("t{}", random.below(3));
        match random.below(24) {
            0..=5 => json!(["say", slot, workspace, thread, pick(random, &TEXTS)]),
            6 => json!(["begin", slot, workspace, thread]),
            7 => json!(["forget", slot]),
            8 => json!(["busy", slot, random.below(2) == 0]),
            9..=11 => json!(["wait", slot, pick(random, &[2_000, 20_000])]),
            12..=14 => json!(["save", slot, random.below(2) == 0]),
            15 | 16 => json!(["quit", slot]),
            17 => json!(["crash", slot]),
            18 => json!(["break", backend, workspace, pick(random, &["json", "lock"])]),
            19 | 20 => json!(["mend"]),
            21 => json!(["text", backend, workspace, pick(random, &["", "{}", "null", "{\"version\":1}", "[1", "\u{feff}{}"])]),
            _ => {
                let mut record = saved(backend, workspace, count);
                match random.below(9) {
                    0 => record["tool_contract_version"] = json!(0),
                    1 => record["thread_id"] = json!(""),
                    2 => record["backend"] = json!(pick(random, &["codex", "claude"])),
                    3 => record["cwd"] = json!("ROOT/two"),
                    4 => record["items"] = json!([]),
                    _ => {}
                }
                json!(["record", backend, workspace, record, pick(random, &AGES)])
            }
        }
    }

    fn take(&mut self, step: Value) -> anyhow::Result<()> {
        self.run(&step)?;
        let state = self.state()?;
        let shown = if state == self.last { Value::Null } else { state.clone() };
        self.last = state;
        self.rows.push(json!([step, shown]));
        Ok(())
    }

    fn run(&mut self, step: &Value) -> anyhow::Result<()> {
        let text = |at: usize| step[at].as_str().unwrap_or_default();
        let in_root = |value: &Value| value.to_string().replace("ROOT", &self.root.to_string_lossy());
        match text(0) {
            "mend" => {
                for folder in BACKENDS {
                    let Ok(entries) = std::fs::read_dir(self.store(folder)) else { continue };
                    for entry in entries.flatten() {
                        if entry.path().is_dir() && entry.file_name().len() > 60 { std::fs::remove_dir(entry.path())?; }
                    }
                }
                return Ok(());
            }
            "block" => {
                std::fs::write(self.root.join("store"), "in the way")?;
                return Ok(());
            }
            "unblock" => {
                std::fs::remove_file(self.root.join("store"))?;
                return Ok(());
            }
            "break" => {
                let path = self.file(text(1), text(2), text(3));
                std::fs::create_dir_all(path.parent().unwrap())?;
                let _ = std::fs::remove_file(&path);
                let _ = std::fs::create_dir(&path);
                return Ok(());
            }
            "text" | "record" => {
                let path = self.file(text(1), text(2), "json");
                let contents = if text(0) == "text" { text(3).to_string() } else {
                    // The largest one stands for a clock that went back.
                    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis() as u64;
                    let age = step[4].as_u64().unwrap();
                    let at = if age == u64::MAX { now + 1_000_000 } else { now - age };
                    let conversation: Value = serde_json::from_str(&in_root(&step[3]))?;
                    json!({"version": 1, "workspace": self.source(text(2)), "saved_at_ms": at, "conversation": conversation}).to_string()
                };
                std::fs::create_dir_all(path.parent().unwrap())?;
                if !path.is_dir() { std::fs::write(path, contents)?; }
                return Ok(());
            }
            _ => {}
        }
        let slot = step[1].as_u64().unwrap() as usize;
        if text(0) == "start" {
            // The one before it ends as in a crash, which gives its locks back too.
            self.editors[slot] = None;
            self.editors[slot] = Some(self.start(step)?);
            return Ok(());
        }
        let workspace = self.root.join(text(2));
        let Some(editor) = &mut self.editors[slot] else { return Ok(()) };
        editor.last_error = None;
        match text(0) {
            "say" => {
                if editor.agent_manager.conversation().is_none_or(|known| known.thread_id != text(3)) {
                    editor.agent_manager.begin_conversation(text(3), &workspace);
                }
                editor.agent_manager.record_user_message(text(3), "u1", text(4));
            }
            "begin" => editor.agent_manager.begin_conversation(text(3), &workspace),
            "forget" => {
                if let Some(thread) = editor.agent_manager.conversation().map(|known| known.thread_id.clone()) {
                    editor.agent_manager.forget_conversation(&thread);
                }
            }
            "busy" => {
                editor.agent_manager.clear_active_sessions();
                if step[2] == json!(true) { editor.agent_manager.mark_session_active("any"); }
            }
            "wait" => {
                let passed = Duration::from_millis(step[2].as_u64().unwrap());
                if let Some((_, at)) = &mut editor.agent_continuity_saved { *at = at.checked_sub(passed).unwrap(); }
            }
            "save" => editor.persist_agent_conversation(step[2] == json!(true)),
            "quit" => {
                editor.finish_agent_continuity();
                self.editors[slot] = None;
            }
            _ => self.editors[slot] = None,
        }
        Ok(())
    }

    fn start(&self, step: &Value) -> anyhow::Result<Editor> {
        let workspace = self.root.join(step[3].as_str().unwrap());
        std::env::set_current_dir(&workspace)?;
        let backend = step[2].as_str().unwrap();
        let mut config = Config::default();
        config.agent.native_codex = backend == "native";
        if backend == "claude" { config.agent.backend = crate::agent_backend::ids::BackendKind::Claude; }
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let file = self.root.join("one/a.rs").to_string_lossy().into_owned();
        let buffer = Buffer::new(Some(file), "zero\none\ntwo\n".to_string());
        let mut editor = Editor::with_size(lsp, 80, 24, config, Theme::default(), vec![buffer])?;
        editor.test_disable_terminal_output();
        if let Some(kept) = step[5].as_str() {
            editor.preferences.set_plugin_storage("agent", &self.transcript_key(&editor), json!(kept))?;
        }
        if !step[4].is_null() {
            let text = step[4].to_string().replace("ROOT", &self.root.to_string_lossy());
            editor.agent_manager.restore_conversation(serde_json::from_str::<AgentConversationSnapshot>(&text)?);
        }
        editor.enable_agent_continuity(self.root.join("store"));
        Ok(editor)
    }

    fn transcript_key(&self, editor: &Editor) -> String {
        let key = if editor.config.agent.backend.is_codex() { "transcript" } else { "claude.transcript" };
        format!("{key}:{}", std::env::current_dir().unwrap().display())
    }

    /// Where each kind of agent keeps its conversations.
    fn store(&self, backend: &str) -> PathBuf {
        let folder = self.root.join("store");
        match backend { "codex" => folder, "native" => folder.join("codex-native"), _ => folder.join("claude") }
    }

    fn source(&self, workspace: &str) -> String {
        let path = self.root.join(workspace);
        path.canonicalize().unwrap_or(path).to_string_lossy().into_owned()
    }

    fn file(&self, backend: &str, workspace: &str, kind: &str) -> PathBuf {
        self.store(backend).join(format!("{:x}.{kind}", Sha256::digest(self.source(workspace).as_bytes())))
    }

    fn state(&self) -> anyhow::Result<Value> {
        let mut files = serde_json::Map::new();
        for backend in BACKENDS { self.list(&self.store(backend), backend, &mut files)?; }
        let editors: Vec<_> = self.editors.iter().map(|editor| editor.as_ref().map(|editor| self.editor_state(editor))).collect();
        let mut text = json!([files, editors]).to_string().replace(&*self.root.to_string_lossy(), "ROOT");
        for workspace in WORKSPACES.into_iter().chain(["link/gone"]) {
            text = text.replace(&format!("{:x}", Sha256::digest(self.source(workspace).as_bytes())), &workspace.to_uppercase());
        }
        Ok(serde_json::from_str(&text)?)
    }

    fn list(&self, folder: &Path, backend: &str, files: &mut serde_json::Map<String, Value>) -> anyhow::Result<()> {
        let Ok(entries) = std::fs::read_dir(folder) else { return Ok(()) };
        for entry in entries {
            let path = entry?.path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            // The folders of the other two agents.
            if name.len() < 60 { continue; }
            let contents = if path.is_dir() { json!("a folder") } else {
                let text = std::fs::read_to_string(&path)?;
                let mut record = serde_json::from_str::<Value>(&text).unwrap_or(json!(text));
                if let Some(fields) = record.as_object_mut() { fields.remove("saved_at_ms"); }
                record
            };
            files.insert(format!("{backend}/{name}"), contents);
        }
        Ok(())
    }

    fn editor_state(&self, editor: &Editor) -> Value {
        let store = editor.agent_continuity.as_ref().unwrap();
        let owned: Vec<_> = WORKSPACES.iter().filter(|name| store.owns(&self.root.join(name))).collect();
        let kept: Vec<_> = WORKSPACES.iter().filter_map(|name| {
            let backend = if editor.config.agent.backend.is_codex() { "transcript" } else { "claude.transcript" };
            let text = editor.preferences.plugin_storage("agent", &format!("{backend}:{}", self.source(name)));
            text.map(|text| json!([name, text]))
        }).collect();
        let saved = editor.agent_continuity_saved.map(|(saved, _)| saved == Some(editor.agent_manager.conversation_revision()));
        let notes: Vec<_> = editor.inline_comments.iter().map(|comment| &comment.message).collect();
        json!([editor.agent_manager.conversation(), editor.last_error, owned, store.has_retirements(), saved,
            editor.agent_continuity_workspace, editor.agent_continuity_adopted_age, kept, notes])
    }
}

/// A conversation of `count` messages, the way red would have saved it, with a note in an open file and one in another.
fn saved(backend: &str, workspace: &str, count: usize) -> Value {
    let mut conversation = AgentConversationSnapshot::new("saved", format!("ROOT/{workspace}"));
    if backend == "native" { conversation.tool_contract_version = NATIVE_CODEX_CONTRACT; }
    if backend == "claude" { conversation.backend = crate::agent_backend::ids::BackendKind::Claude; }
    for index in 0..count { conversation.append_user(&format!("u{index}"), TEXTS[index]); }
    let mut value = json!(conversation);
    value["annotations"] = json!(["a.rs", "b.rs"].map(|file| json!({
        "id": format!("00000000-0000-0000-0000-00000000000{}", file.len()), "session_id": "saved", "turn_id": "u1",
        "path": format!("ROOT/one/{file}"), "start_line": 1, "end_line": 1, "message": format!("In {file}")
    })));
    value
}
