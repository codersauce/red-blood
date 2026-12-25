//! The notes that an agent attaches to lines, for `red/editor/fixtures/agent_annotations.jsonl`: walks in which it adds and
//! dismisses them while the user edits, closes and renames files, and in which red saves and restores them.
//!
//! Each line is `[[step, answer, state], ...]`, and null stands for the same state as before. "#3" is the ID of the comment
//! that appeared as number 3, and "@40" is a text of 40 letters.
use serde_json::{json, Value};
use uuid::Uuid;

use super::{pick, run_call, Action, Buffer, Config, Editor, Random, TextPosition, Theme};
use crate::{
    agent_conversation::{AgentAnnotationRecord, MAX_AGENT_ANNOTATIONS},
    agent_tools::MAX_AGENT_ANNOTATIONS_PER_CALL,
    editor::{inline_comments::InlineCommentOrigin, RenderBuffer},
};

const WALKS: usize = 100;
const STEPS: usize = 24;
const FILES: [(&str, &str); 4] = [
    ("a.rs", "zero\none\ntwo\nthree\nfour\nfive\nsix\nseven\n"),
    ("b.md", "# Title\n\nfirst\nsecond\nlast without an end"),
    ("c.rs", "only\n"),
    (".env", "SECRET=1\nMORE=2\n"),
];
const NOTES: [&str; 14] = [
    "Short.", "First note", "日本語 and é", "two\nlines", "a\tb\r\nc", "  spaces around \n", "same", "same",
    "", " \t\n", "\u{202e}hidden", "bell\u{7}", "@4096", "@4097",
];

const KINDS: [&str; 6] = ["assist", "sample", "activity", "summary", "outcome", "preview"];

pub async fn walks() -> anyhow::Result<Vec<Value>> {
    let mut rows = Vec::new();
    for number in 0..WALKS {
        let mut walk = Walk::new(number).await?;
        for _ in 0..STEPS {
            let step = walk.next_step();
            walk.take(step).await?;
        }
        rows.push(walk.finish()?);
    }
    rows.push(kinds().await?);
    for others in [0, 20] {
        rows.push(full(others).await?);
    }
    rows.push(twins().await?);
    Ok(rows)
}

/// A damaged conversation with two notes of one ID, in two files and in the same one. Later the first of them is gone.
async fn twins() -> anyhow::Result<Value> {
    let mut walk = Walk::new(WALKS + 40).await?;
    let id = "11111111-1111-4111-8111-111111111111";
    let note = |file: &str, line: usize, message: &str| json!({
        "id": id, "session_id": "s", "turn_id": "u", "path": file, "start_line": line, "end_line": line, "message": message,
        "expected_fingerprint": null,
    });
    let delete = |line: usize| json!(["call", {"tool": "apply_edits", "path": "a.rs", "expected_revision": "now", "edits": [
        {"start": {"line": line, "character": 0}, "end": {"line": line + 1, "character": 0}, "new_text": ""}]}]);
    let dismiss = json!(["call", {"tool": "dismiss_annotations", "annotation_ids": ["#0"]}]);
    for second in [("b.md", 2), ("a.rs", 4)] {
        for step in [
            json!(["file", "b.md"]), json!(["file", "a.rs"]),
            json!(["records", [note("a.rs", 1, "first"), note(second.0, second.1, "second")]]),
            json!(["open", "#0"]), json!(["file", "b.md"]), json!(["open", "#0"]), json!(["file", "a.rs"]), delete(1),
            json!(["open", "#0"]), json!(["go to", 0]), json!(["open", "#0"]), json!(["sync"]), dismiss.clone(),
            json!(["open", "#0"]), json!(["sync"]),
        ] {
            walk.take(step).await?;
        }
    }
    walk.finish()
}

/// What the agent hears of comments that it didn't write.
async fn kinds() -> anyhow::Result<Value> {
    let mut walk = Walk::new(WALKS).await?;
    for (line, kind) in KINDS.into_iter().enumerate() {
        walk.take(json!(["comment", kind, line, line, "other"])).await?;
        walk.take(json!(["go to", line])).await?;
        walk.take(json!(["call", {"tool": "get_editor_state"}])).await?;
        walk.take(json!(["open", format!("#{line}")])).await?;
    }
    walk.finish()
}

/// Up to both limits: that of a file, and that of all files together.
async fn full(others: usize) -> anyhow::Result<Value> {
    let mut walk = Walk::new(WALKS + 1 + others).await?;
    let most = MAX_AGENT_ANNOTATIONS_PER_CALL;
    for index in 0..others {
        let kind = KINDS[index % KINDS.len()];
        walk.take(json!(["comment", kind, index % 8, index % 8, "other"])).await?;
    }
    for file in ["a.rs", "b.md", "c.rs"] {
        for count in std::iter::repeat_n(most, 256 / most + 1).chain([5, 1, 1, 1, 1, 1, 1, 1]) {
            walk.take(json!(["fill", file, count])).await?;
        }
        walk.take(json!(["sync"])).await?;
    }
    walk.take(json!(["restore"])).await?;
    walk.take(json!(["call", {"tool": "dismiss_annotations", "annotation_ids": [format!("#{}", others + 1)]}])).await?;
    walk.take(json!(["fill", "a.rs", 2])).await?;
    walk.take(json!(["fill", "a.rs", 1])).await?;
    walk.finish()
}

struct Walk {
    random: Random,
    editor: Editor,
    home: std::path::PathBuf,
    root: std::path::PathBuf,
    /// Of all comments so far, in the order in which they appeared.
    ids: Vec<Uuid>,
    rows: Vec<Value>,
    last: Value,
}

impl Walk {
    async fn new(number: usize) -> anyhow::Result<Self> {
        let home = std::env::temp_dir().join(format!("red-annotations-{}-{number}", std::process::id()));
        let root = home.join("work");
        std::fs::create_dir_all(&root)?;
        let root = root.canonicalize()?;
        for (file, text) in FILES {
            std::fs::write(root.join(file), text)?;
        }
        let config = Config::default();
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let buffer = Buffer::load_or_create(Some(root.join("a.rs").to_string_lossy().into_owned())).await?;
        let mut editor = Editor::with_size(lsp, 80, 24, config, Theme::default(), vec![buffer])?;
        editor.test_disable_terminal_output();
        editor.agent_manager.set_root(Some(root.clone()));
        editor.agent_manager.begin_conversation("t", &root);
        editor.agent_manager.mark_session_active("t");
        editor.agent_manager.set_turn_id("t", Uuid::nil().to_string());
        Ok(Self { random: Random(500 + number as u64), editor, home, root, ids: vec![], rows: vec![], last: Value::Null })
    }

    fn finish(self) -> anyhow::Result<Value> {
        std::fs::remove_dir_all(&self.home)?;
        let text = json!(self.rows).to_string().replace(&*self.root.to_string_lossy(), "ROOT")
            .replace(&*self.root.parent().unwrap().to_string_lossy(), "OUTSIDE");
        Ok(serde_json::from_str(&text)?)
    }

    fn next_step(&mut self) -> Value {
        let random = &mut self.random;
        let file = pick(random, &["a.rs", "a.rs", "a.rs", "b.md", "b.md", "c.rs"]);
        match random.below(32) {
            0..=8 => {
                let named = if random.below(8) == 0 { pick(random, &[".env", "../x", "new.rs", "", ".git/config"]) } else { file };
                let revision = if random.below(10) == 0 { json!(99) } else { json!("now") };
                let count = match random.below(20) {
                    0 => 0,
                    1 => MAX_AGENT_ANNOTATIONS_PER_CALL + 1,
                    _ => 1 + random.below(3),
                };
                // One bad note refuses the whole call, so they are rare.
                let notes: Vec<_> = (0..count).map(|_| {
                    let lines = if random.below(6) == 0 { 10 } else { 4 };
                    let start = random.below(lines);
                    let texts = if random.below(8) == 0 { 14 } else { 8 };
                    let mut note = json!({"start_line": start, "message": NOTES[random.below(texts)]});
                    match random.below(12) {
                        0 => note["end_line"] = json!(start.saturating_sub(1)),
                        1..=5 => note["end_line"] = json!(start + random.below(3)),
                        _ => {}
                    }
                    note
                }).collect();
                json!(["call", {"tool": "add_annotations", "path": named, "expected_revision": revision, "annotations": notes}])
            }
            9..=12 => {
                let count = if random.below(12) == 0 { [0, MAX_AGENT_ANNOTATIONS_PER_CALL + 1][random.below(2)] } else { 1 + random.below(2) };
                let ids: Vec<_> = (0..count).map(|_| self.id_to_dismiss()).collect();
                json!(["call", {"tool": "dismiss_annotations", "annotation_ids": ids}])
            }
            13 | 14 => json!(["call", {"tool": "run_editor_action",
                "action": pick(random, &["next_annotation", "previous_annotation", "next_overlapping_annotation", "previous_overlapping_annotation"])}]),
            15 => json!(["call", {"tool": "get_editor_state"}]),
            16..=18 => {
                let line = random.below(4);
                let end = json!({"line": line + random.below(2), "character": random.below(3)});
                json!(["call", {"tool": "apply_edits", "path": file, "expected_revision": "now", "edits": [
                    {"start": {"line": line, "character": 0}, "end": end, "new_text": pick(random, &["", "X", "new\nlines\n", "\n"])}]}])
            }
            19 => json!(["undo"]),
            20 | 21 => json!(["open", self.known_id()]),
            22 => json!(["file", file]),
            23 => json!(["close"]),
            24 | 25 => json!(["sync"]),
            26 => json!(["restore"]),
            27 => json!(["records", self.records()]),
            28 => json!(["save as", pick(random, &["renamed.rs", "a.rs", ".env", "../x"])]),
            29 => json!(["allow secrets", random.below(2) == 0]),
            30 => json!(["go to", random.below(9)]),
            // After an edit, red drops summaries that its history doesn't know. So they only appear in `kinds`.
            _ => json!(["comment", pick(random, &["assist", "sample", "activity", "preview"]),
                random.below(4), random.below(6), "other"]),
        }
    }

    fn known_id(&mut self) -> String {
        if self.ids.is_empty() || self.random.below(12) == 0 { return "00000000-0000-4000-8000-000000000900".into() }
        format!("#{}", self.random.below(self.ids.len()))
    }

    fn id_to_dismiss(&mut self) -> String {
        let named = self.known_id();
        if self.random.below(20) == 0 { return pick(&mut self.random, &["nonsense", "", "1234"]).into() }
        let form = if self.random.below(10) == 0 { pick(&mut self.random, &[" simple", " braced", " urn", " upper"]) } else { "" };
        named + form
    }

    /// Saved ones, as another red or a damaged file could leave them.
    fn records(&mut self) -> Value {
        let random = &mut self.random;
        let records: Vec<_> = (0..1 + random.below(4)).map(|_| {
            let start = random.below(5);
            json!({
                "id": pick(random, &["11111111-1111-4111-8111-111111111111", "22222222-2222-4222-8222-222222222222",
                    "33333333-3333-4333-8333-333333333333", "33333333333343338333333333333333", "no id"]),
                "session_id": pick(random, &["", "old session"]),
                "turn_id": pick(random, &["", "old turn"]),
                "path": pick(random, &["a.rs", "ROOT/a.rs", "b.md", "c.rs", "gone.rs", "../x", ".env"]),
                "start_line": start,
                "end_line": (start + random.below(3)).saturating_sub(random.below(2)),
                "message": NOTES[random.below(14)],
                "expected_fingerprint": pick(random, &[Value::Null, json!(vec![7; 32])]),
            })
        }).collect();
        json!(records)
    }

    async fn take(&mut self, step: Value) -> anyhow::Result<()> {
        let mut runtime = crate::plugin::Runtime::new();
        let mut frame = RenderBuffer::new(80, 24, &crate::theme::Style::default());
        let answer = self.act(&step, &mut frame, &mut runtime).await?;
        for comment in &self.editor.inline_comments {
            if !self.ids.contains(&comment.id) { self.ids.push(comment.id) }
        }
        let state = self.state();
        self.editor.current_dialog = None;
        let told = self.with_numbers(json!([answer, if state == self.last { &Value::Null } else { &state }]))?;
        self.rows.push(json!([step, told[0], told[1]]));
        self.last = state;
        Ok(())
    }

    async fn act(&mut self, step: &Value, frame: &mut RenderBuffer, runtime: &mut crate::plugin::Runtime) -> anyhow::Result<Value> {
        let number = |at: usize| step[at].as_u64().unwrap() as usize;
        let text = |at: usize| step[at].as_str().unwrap();
        let root = self.root.to_string_lossy().into_owned();
        match text(0) {
            "call" => {
                let told = self.with_ids(&step[1])?;
                let answer = run_call(&mut self.editor, &told, frame, runtime).await?;
                return Ok(match answer {
                    // The rest of the editor's state has its own recording.
                    Ok(value) if value.get("windows").is_some() => json!({"annotations": value["annotations"], "cursor": value["cursor"]}),
                    Ok(value) => json!({"ok": value}),
                    Err(message) => json!({"error": message}),
                });
            }
            "fill" => {
                let notes: Vec<_> = (0..number(2)).map(|index| json!({"start_line": 0, "message": format!("note {index}")})).collect();
                let told = json!({"tool": "add_annotations", "path": text(1), "expected_revision": "now", "annotations": notes});
                return Ok(match run_call(&mut self.editor, &told, frame, runtime).await? {
                    Ok(value) => json!(value["annotations"].as_array().unwrap().len()),
                    Err(message) => json!({"error": message}),
                });
            }
            "undo" => self.editor.test_execute_production_action(Action::Undo).await?,
            "open" => {
                let id = Uuid::parse_str(self.with_ids(&step[1])?.as_str().unwrap())?;
                self.editor.test_execute_production_action(Action::OpenAgentAnnotation(id)).await?;
            }
            "file" => {
                let path = self.root.join(text(1)).to_string_lossy().into_owned();
                self.editor.test_execute_production_action(Action::OpenFile(path)).await?;
            }
            "close" => self.editor.test_execute_production_action(Action::DeleteBuffer(true)).await?,
            "sync" => self.editor.sync_agent_annotation_records(),
            "restore" => self.editor.restore_agent_annotations(),
            "records" => {
                let records: Vec<AgentAnnotationRecord> = serde_json::from_str(&written(&step[1]).replace("ROOT", &root))?;
                self.editor.agent_manager.replace_annotation_records(records);
                self.editor.restore_agent_annotations();
            }
            "save as" => {
                let path = self.root.join(text(1)).to_string_lossy().into_owned();
                let saved = self.editor.current_buffer_mut().save_as(&path);
                return Ok(json!(saved.is_ok()));
            }
            "allow secrets" => self.editor.config.agent.allow_sensitive_paths = step[1].as_bool().unwrap(),
            "go to" => self.editor.move_to_text_position(TextPosition::new(number(1), 0)),
            _ => {
                let origin = match text(1) {
                    "assist" => InlineCommentOrigin::Assist { group_id: "g".into(), session_id: "s".into(), request_id: "r".into(), comment_index: 0 },
                    "sample" => InlineCommentOrigin::Sample,
                    "activity" => InlineCommentOrigin::Activity { group_id: "g".into() },
                    "summary" => InlineCommentOrigin::ChangeSummary { request_id: "r".into() },
                    "outcome" => InlineCommentOrigin::AgentOutcome { request_id: "r".into(), file: "a.rs".into() },
                    _ => InlineCommentOrigin::HistoryPreview { request_id: "r".into(), comment_index: 0 },
                };
                let comment = self.editor.make_inline_comment(number(2), number(3), text(4).into(), origin);
                self.editor.inline_comments.push(comment);
                self.editor.layout_cache.borrow_mut().clear();
            }
        }
        Ok(Value::Null)
    }

    /// `[file, [vtop, cx, cy], last error, comment in the dialog, comments, what the agent hears of them, saved records]`,
    /// where a comment is `[ID, file, first line, last line, stale, detached]`. With very many of them only their count.
    fn state(&self) -> Value {
        let editor = &self.editor;
        let window = editor.window_manager.active_window().unwrap();
        let records = &editor.agent_manager.conversation().unwrap().annotations;
        assert!(records.len() <= MAX_AGENT_ANNOTATIONS);
        if editor.inline_comments.len() > 60 {
            return json!([editor.inline_comments.len(), records.len()]);
        }
        let comments: Vec<_> = editor.inline_comments.iter().map(|comment| {
            let buffer = editor.buffer_manager.iter().find(|buffer| buffer.id() == comment.anchor.buffer_id);
            let (start, end) = buffer.map_or((0, 0), |buffer| comment.lines(buffer));
            json!([comment.id.to_string(), buffer.map(|buffer| &buffer.file), start, end, comment.stale, comment.detached])
        }).collect();
        let shown = editor.current_dialog.as_ref().and_then(|dialog| dialog.inline_comment_id()).map(|id| id.to_string());
        json!([editor.current_buffer().file, [window.vtop, window.cx, window.cy], editor.last_error, shown, comments,
            editor.agent_annotation_state(), records])
    }

    fn with_ids(&self, told: &Value) -> anyhow::Result<Value> {
        let mut text = written(told);
        for (number, id) in self.ids.iter().enumerate().rev() {
            text = text.replace(&format!("\"#{number} simple\""), &format!("\"{}\"", id.simple()))
                .replace(&format!("\"#{number} braced\""), &format!("\"{}\"", id.braced()))
                .replace(&format!("\"#{number} urn\""), &format!("\"{}\"", id.urn()))
                .replace(&format!("\"#{number} upper\""), &format!("\"{}\"", id.to_string().to_uppercase()))
                .replace(&format!("\"#{number}\""), &format!("\"{id}\""));
        }
        let unknown = Uuid::parse_str("00000000-0000-4000-8000-000000000900")?;
        for form in [" simple", " braced", " urn", " upper"] { text = text.replace(&format!("{unknown}{form}"), &unknown.to_string()) }
        Ok(serde_json::from_str(&text)?)
    }

    fn with_numbers(&self, told: Value) -> anyhow::Result<Value> {
        let mut text = told.to_string();
        for (number, id) in self.ids.iter().enumerate() {
            text = text.replace(&id.to_string(), &format!("#{number}")).replace(&id.simple().to_string(), &format!("#{number} simple"))
                .replace(&id.to_string().to_uppercase(), &format!("#{number} upper"));
        }
        Ok(serde_json::from_str(&text)?)
    }
}

/// With the long texts in full.
fn written(told: &Value) -> String {
    let mut text = told.to_string();
    for length in [4096, 4097] { text = text.replace(&format!("\"@{length}\""), &format!("\"{}\"", "x".repeat(length))) }
    text
}
