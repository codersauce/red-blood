//! Inline requests, for `red/editor/fixtures/inline_requests.jsonl`: walks that ask about code, get answers from a
//! scripted agent at any time, park requests, come back to them, browse the history, and edit the code meanwhile.
//!
//! Each line is `[settings, recording, notes]`, as in `comments.rs`. A step of the agent has the input
//! `{"set": {"agent": [...]}}`. `notes` tells after each step `[comments, history, open request, parked ones, calls]`,
//! each null if it's as before. Requests, conversations and comments have the number in which they appeared.
use std::path::PathBuf;

use crossterm::event::{Event as Input, KeyCode, KeyEvent, KeyModifiers};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{pick, Buffer, Config, Editor, Random, Theme};
use crate::{
    agent_backend::{events::{Event, InlineEvent}, ids::SessionId, testing::{open_scripted, Call, Script}},
    config::KeyAction,
    editor::{inline_comments::InlineCommentOrigin, Action, recorder::Input as Recorded, RenderBuffer},
    inline_assist::{ExpandedInlineScope, InlineAssistResult, InlineCommentInput},
    inline_history::{InlineHistoryTurn, InlineLocation, InlineTurnState},
    plugin::Runtime,
    ui::InlineAssistPopupState,
    utils::get_workspace_path,
};

const WALKS: usize = 90;
const STEPS: usize = 36;
/// One spinner stands for all, because the time isn't part of a recording.
const SPINNERS: [char; 9] = ['⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

const ASK: &[&str] = &["Space i", "Space i", "Space i", "V Space i", "V j Space i", "v l Space i", "V j j Space i"];
const PROMPT: &[&str] = &["w h y Enter", "f i x Space i t Enter", "w h y Enter", "f i x Enter", "Enter", "a b", "Esc", "Up Enter", "Up", "Ctrl-c", "é Enter"];
const POPUP: &[&str] = &[
    "Enter", "Enter", "Esc", "Esc", "a", "a", "d", "v", "v", "r", "r", "r", "u", "k", "c", "s", "A", "h", "l", "[", "]", "H", "q", "x", "p", "Down Enter", "Down Down Enter",
];
const BROWSER: &[&str] = &[
    "j", "j", "k", "G", "Home", "l", "h", "w", "v", "v", "Enter", "Enter", "g", "p", "Esc", "r", "R", "d", "D y", "D n", "D Esc", "/ w h y Enter", "/ z z Esc", "Ctrl-d", "Ctrl-u", "q",
];
const OTHER_DIALOGS: &[&str] = &["Esc", "Esc", "a", "d", "h", "l", "j", "k", "Enter", "v", "r", "u", "q", "n", "p", "y"];
const PLAIN: &[&str] = &[
    "j", "j", "k", "G", "g g", "x", "d d", "p", "u", "u", "Ctrl-r", "O n e w Esc", "o n e w Esc", "A ! Esc", "> >", "J", "Ctrl-w v", "Ctrl-w w", "Ctrl-w c",
    ": b n Enter", ": b n Enter", "V j d", "d G", "Esc", "] i", "[ i", "Space v", "Space x", "Space X", "Space N", "Space H", "Space H", "Space H",
];
const NOTES: [&str; 5] = ["Looks right.", "Two\nlines", "This longer note has to wrap in most of the windows here, since it goes on for quite a while.", "日本語 é", "Rename it."];

/// What the walks hardly reach. A step has keys, or in brackets what the agent says.
const TOLD: &[&[&str]] = &[
    // An older turn's notes are on the screen while the popup shows the newest turn. Undoing hides both.
    &[
        "3 G", "Space i", "w h y Enter", r#"["created", 0, "s0"]"#, r#"["result", 0, "s0", {"comments": [{"start_line": 1, "message": "Older."}]}]"#,
        "r", "a g a i n Enter", r#"["result", 1, "s0", {"comments": [{"start_line": 1, "message": "Newer."}]}]"#, "Enter",
        "Space H", "l", "k", "p", "Esc", "Space H", "G", "Enter", "u", "g g", "x", "u", "Ctrl-r",
    ],
    // The change arrives while the user types, and is a step of its own. Needs red 51d669179 or newer.
    &[
        "2 G", "i a b c Ctrl-g", "f i x Enter", r#"["created", 0, "s0"]"#, r#"["result", 0, "s0", {"replacement": "one line\n"}]"#,
        "Enter", "Esc", "u", "u", "Ctrl-r", "Ctrl-r", "u", "u",
    ],
];

/// The recorder leaves the main thread alone, so the walks have a thread of their own.
pub fn walks() -> anyhow::Result<Vec<Value>> {
    let walking = std::thread::Builder::new().name("requests".into()).stack_size(64 << 20).spawn(|| {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let mut rows = Vec::new();
            for number in 0..WALKS {
                let mut walk = Walk::new(number)?;
                for _ in 0..STEPS { walk.step().await?; }
                rows.push(walk.finish()?);
            }
            for (at, steps) in TOLD.iter().enumerate() {
                let mut walk = Walk::new(WALKS + at)?;
                for step in *steps {
                    if step.starts_with('[') && step.len() > 3 { walk.say(serde_json::from_str(step)?).await? } else { walk.keys(step).await? }
                }
                rows.push(walk.finish()?);
            }
            anyhow::Ok(rows)
        })
    })?;
    walking.join().expect("the walks don't panic")
}

/// A row where only the spinner has turned looks as before now. Whether there is one depends on the time.
fn drop_unchanged_rows(steps: &mut Value) {
    let mut shown = std::collections::HashMap::new();
    for step in steps.as_array_mut().into_iter().flatten() {
        let Some(rows) = step.get_mut("screen").and_then(Value::as_array_mut) else { continue };
        rows.retain(|row| shown.insert(row["y"].as_u64(), row.clone()).as_ref() != Some(row));
        let unchanged = rows.is_empty();
        if unchanged { step.as_object_mut().expect("a step has names").remove("screen"); }
    }
}

struct Walk {
    random: Random,
    editor: Editor,
    script: Script,
    settings: Value,
    comments: Vec<Uuid>,
    requests: Vec<String>,
    groups: Vec<String>,
    calls: usize,
    known: Vec<Value>,
    last: Vec<Value>,
}

impl Walk {
    fn new(number: usize) -> anyhow::Result<Self> {
        let mut random = Random(41_000 + number as u64);
        let mut config: Config = toml::from_str(include_str!("../../../../default_config.toml"))?;
        config.lsp.enabled = false;
        if number > WALKS { config.keys.insert.insert("Ctrl-g".into(), KeyAction::Single(Action::InlineAssist)); }
        // So that it leaves the clipboard of this Mac alone.
        config.clipboard.enabled = false;
        config.agent.auto_apply_inline_edits = random.below(2) == 0;
        let settings = json!({"auto_apply": config.agent.auto_apply_inline_edits});
        let size: (usize, usize) = pick(&mut random, &[(100, 30), (100, 30), (80, 24), (60, 18), (44, 14), (130, 40)]);
        // red only tells the agent about files in the folder that it runs in, so the names are relative to it.
        let mut buffers = vec![Buffer::new(Some("sample.rs".into()), source(&mut random)), Buffer::new(Some("notes.txt".into()), source(&mut random))];
        if random.below(4) == 0 { buffers[0] = Buffer::new(None, source(&mut random)) }
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let mut editor = Editor::with_size(lsp, size.0, size.1, config, Theme::default(), buffers)?;
        editor.test_disable_terminal_output();
        let (agents, script) = open_scripted();
        editor.agent_manager.replace_agents(agents);
        // It only has to be there. `finish` takes the recording before anything gets written.
        editor.recorder.folder = Some(PathBuf::from("/nowhere"));
        Ok(Self { random, editor, script, settings, comments: vec![], requests: vec![], groups: vec![], calls: 0, known: vec![], last: vec![Value::Null; 5] })
    }

    fn finish(mut self) -> anyhow::Result<Value> {
        let recording = self.editor.recorder.recording.take();
        self.editor.recorder.folder = None;
        let mut recording = json!(recording.expect("the walk was recorded"));
        // The settings tell it, and `configs.json` has none of these.
        recording["start"]["config"] = Value::Null;
        recording["name"] = json!("requests");
        let line = json!([self.settings, recording, self.known]).to_string().replace(SPINNERS, "⠋");
        let mut line: Value = serde_json::from_str(&line)?;
        drop_unchanged_rows(&mut line[1]["steps"]);
        Ok(line)
    }

    async fn step(&mut self) -> anyhow::Result<()> {
        let pending = self.pending();
        if !pending.is_empty() && self.random.below(100) < 45 { return self.agent(&pending).await }
        if !self.requests.is_empty() && self.random.below(100) < 4 {
            let any = (0..self.requests.len()).collect::<Vec<_>>();
            return self.agent(&any).await;
        }
        let dialog = self.editor.current_dialog.as_ref();
        let state = dialog.and_then(|dialog| dialog.inline_assist_state());
        let keys = match (dialog, state) {
            _ if self.random.below(12) == 0 => PLAIN,
            (_, Some(InlineAssistPopupState::Prompt { .. })) => PROMPT,
            (_, Some(_)) => POPUP,
            (Some(dialog), None) if dialog.is_inline_history() => BROWSER,
            (Some(_), None) => OTHER_DIALOGS,
            _ if self.random.below(5) < 2 => ASK,
            _ => PLAIN,
        };
        let keys = pick(&mut self.random, keys);
        self.keys(keys).await
    }

    fn pending(&self) -> Vec<usize> {
        (0..self.requests.len())
            .filter(|at| self.turn(*at).is_some_and(|turn| turn.state == InlineTurnState::Pending))
            .collect()
    }

    fn turn(&self, request: usize) -> Option<&InlineHistoryTurn> { self.editor.inline_history.turn(&self.requests[request]) }

    async fn keys(&mut self, keys: &str) -> anyhow::Result<()> {
        for name in keys.split(' ') {
            let (modifiers, name) = match name.strip_prefix("Ctrl-") {
                Some(rest) => (KeyModifiers::CONTROL, rest),
                None => (KeyModifiers::NONE, name),
            };
            let code = match name {
                "Esc" => KeyCode::Esc,
                "Enter" => KeyCode::Enter,
                "Space" => KeyCode::Char(' '),
                "Up" => KeyCode::Up,
                "Down" => KeyCode::Down,
                "Home" => KeyCode::Home,
                _ => KeyCode::Char(name.chars().next().unwrap()),
            };
            self.editor.test_execute_event(Input::Key(KeyEvent::new(code, modifiers))).await?;
            self.note();
        }
        Ok(())
    }

    /// Mostly what a real agent says next: its conversation, what it read, its words, and then a result.
    async fn agent(&mut self, requests: &[usize]) -> anyhow::Result<()> {
        let request = pick(&mut self.random, requests);
        let bound = self.turn(request).and_then(|turn| turn.session_id.clone());
        let session = if self.random.below(20) == 0 { "stranger".into() } else { bound.clone().unwrap_or_else(|| format!("s{request}")) };
        let step = match self.random.below(24) {
            0..=4 => json!(["created", request, session]),
            5 => json!(["read", request, pick(&mut self.random, &["Read a/main.rs:3–9 · editor revision 2", "Listed files"])]),
            6..=7 => json!(["delta", request, pick(&mut self.random, &["Because ", "it **works**.\n\n```rust\nfn a() {}\n```\n", "日本語 "])]),
            8..=20 => match self.result(request) {
                Some(result) => json!(["result", request, session, result]),
                None => return Ok(()),
            },
            21 => json!(["failed", request, Value::Null, "model overloaded"]),
            22 => json!(["failed", Value::Null, session, "conversation lost"]),
            _ if self.random.below(4) == 0 => json!(["lose", "the agent stopped"]),
            _ => json!(["failed", request, session, "two\nlines of an error"]),
        };
        self.say(step).await
    }

    async fn say(&mut self, step: Value) -> anyhow::Result<()> {
        let recorded = self.editor.record_before(|| Recorded::Set(json!({"agent": step})));
        let result = self.hear(&step).await;
        self.editor.record_after(recorded, result.as_ref().err().map(|error| format!("error: {error}")));
        self.note();
        result
    }

    fn result(&mut self, request: usize) -> Option<InlineAssistResult> {
        let id = self.requests[request].clone();
        let turn = self.turn(request)?.clone();
        let lines = turn.before.lines().count().max(1);
        let notes = |random: &mut Random| -> Vec<InlineCommentInput> {
            (0..random.below(4)).map(|_| {
                let beyond = usize::from(random.below(12) == 0);
                let start_line = 1 + random.below(lines + beyond);
                let end_line = (random.below(3) == 0).then(|| (start_line + random.below(3)).min(lines.max(start_line)));
                InlineCommentInput { start_line, end_line, message: pick(random, &NOTES).into() }
            }).collect()
        };
        let random = &mut self.random;
        let kind = random.below(20);
        let mut result = InlineAssistResult { expanded_scope: None, replacement: None, comments: vec![], needs_agent: None };
        if kind < 7 {
            result.comments = notes(random);
        } else if kind < 14 {
            let changed = [
                turn.before.replacen("value", "total", 1), format!("// new\n{}", turn.before), "one line\n".into(), turn.before.clone(),
                turn.before.lines().rev().map(|line| format!("{line}\n")).collect(), String::new(),
            ][random.below(6)].clone();
            if changed == turn.before || changed.len() > turn.before.len() { result.comments = notes(random) }
            result.replacement = Some(changed);
        } else if kind < 16 {
            result.needs_agent = Some("It needs changes in other files.".into());
        } else {
            let (below, wrong) = ((random.below(3), random.below(3)), random.below(6) == 0);
            let session = self.editor.inline_request_session_mut(&id)?;
            let (range, revision, buffer) = (session.range, session.expected_revision, session.buffer_id);
            let buffer = self.editor.buffer_manager.iter().find(|known| known.id() == buffer)?;
            let first = range.start.line.saturating_sub(below.0);
            let end = (range.end.line + usize::from(range.end.character > 0) + below.1).min(buffer.navigable_line_count()).max(first + 1);
            let before = buffer.line_range_contents(first, end);
            result.replacement = Some(format!("// wider\n{before}"));
            result.expanded_scope = Some(ExpandedInlineScope {
                start_line: first + 1, end_line: end, expected_revision: revision + u64::from(wrong), before, reason: "The caller has to change too.".into(),
            });
        }
        Some(result)
    }

    async fn hear(&mut self, step: &Value) -> anyhow::Result<()> {
        let request = || self.requests[step[1].as_u64().unwrap() as usize].clone();
        let text = |at: usize| step[at].as_str().unwrap().to_string();
        let session = |at: usize| SessionId::from_raw(text(at));
        let event = match step[0].as_str().unwrap() {
            "created" => InlineEvent::SessionCreated { request: request(), session: session(2) },
            "read" => InlineEvent::ContextRead { request: request(), description: text(2) },
            "delta" => InlineEvent::AnswerDelta { request: request(), text: text(2) },
            "result" => InlineEvent::Result { request: request(), session: session(2), result: serde_json::from_value(step[3].clone())? },
            "failed" => InlineEvent::Failed {
                request: step[1].is_u64().then(request),
                session: step[2].is_string().then(|| session(2)),
                message: text(3),
            },
            _ => {
                self.script.lose(&text(1));
                return self.listen().await;
            }
        };
        self.script.emit(Event::Inline(event));
        self.listen().await
    }

    async fn listen(&mut self) -> anyhow::Result<()> {
        let editor = &mut self.editor;
        let mut frame = RenderBuffer::new(editor.size.0 as usize, editor.size.1 as usize, &crate::theme::Style::default());
        let mut runtime = Runtime::new();
        while let Some(event) = editor.agent_manager.agents_mut().poll() {
            Box::pin(editor.handle_agent_event(&mut frame, &mut runtime, event)).await?;
        }
        Ok(())
    }

    fn note(&mut self) {
        self.number_all();
        let state = [self.told_comments(), self.told_history(), self.told_open(), self.told_parked(), self.told_calls()];
        let mut row = Vec::new();
        for (at, now) in state.into_iter().enumerate() {
            row.push(if now == self.last[at] { Value::Null } else { now.clone() });
            self.last[at] = now;
        }
        self.known.push(json!(row));
    }

    /// Parked requests are sorted by the ID of their conversation, which is random. Here it's in the order of their start.
    fn number_all(&mut self) {
        let editor = &mut self.editor;
        if let Some(session) = editor.inline_assist.as_mut() {
            let known = |id: &str| editor.inline_history.conversations.iter().any(|conversation| conversation.id == id);
            if !session.annotation_group_id.starts_with("group-") && !known(&session.annotation_group_id) {
                session.annotation_group_id = format!("group-{:04}", self.groups.len());
            }
            if !self.groups.contains(&session.annotation_group_id) { self.groups.push(session.annotation_group_id.clone()) }
        }
        for conversation in &editor.inline_history.conversations {
            if !self.groups.contains(&conversation.id) { self.groups.push(conversation.id.clone()) }
            for turn in &conversation.turns {
                if !self.requests.contains(&turn.request_id) { self.requests.push(turn.request_id.clone()) }
            }
        }
        for comment in &editor.inline_comments {
            if !self.comments.contains(&comment.id) { self.comments.push(comment.id) }
        }
    }

    fn group(&self, id: &str) -> Option<usize> { self.groups.iter().position(|known| known == id) }
    fn request(&self, id: &str) -> Option<usize> { self.requests.iter().position(|known| known == id) }

    /// What the agent gets with a prompt. A question about a comment quotes the ID of its request, which is random.
    fn told_context(&self, context: &str, here: &str) -> String {
        let mut told = context.replace(here, "<cwd>");
        for (number, id) in self.requests.iter().enumerate() { told = told.replace(id.as_str(), &format!("<request {number}>")) }
        told
    }

    fn told_comments(&self) -> Value {
        let editor = &self.editor;
        let number = |id: &Uuid| self.comments.iter().position(|known| known == id);
        let comments: Vec<_> = editor.inline_comments.iter().map(|comment| {
            let place = editor.buffer_manager.iter().position(|buffer| buffer.id() == comment.anchor.buffer_id);
            let (start, end) = place.map_or((0, 0), |at| comment.lines(&editor.buffer_manager[at]));
            let origin = match &comment.origin {
                InlineCommentOrigin::Activity { group_id } => json!(["activity", self.group(group_id)]),
                InlineCommentOrigin::ChangeSummary { request_id } => json!(["summary", self.request(request_id)]),
                InlineCommentOrigin::HistoryPreview { request_id, comment_index } => json!(["preview", self.request(request_id), comment_index]),
                InlineCommentOrigin::Assist { group_id, session_id, request_id, comment_index } =>
                    json!(["assist", self.group(group_id), session_id, self.request(request_id), comment_index]),
                _ => json!(["other"]),
            };
            json!([number(&comment.id), place, start, end, comment.stale, comment.detached, origin, comment.message])
        }).collect();
        let selected: Vec<_> = editor.window_manager.windows().iter()
            .map(|window| editor.inline_comment_selection(window.id, editor.buffer_manager[window.buffer_index].id()).and_then(|id| number(&id)))
            .collect();
        json!([comments, selected])
    }

    fn told_history(&self) -> Value {
        let conversations: Vec<_> = self.editor.inline_history.conversations.iter().map(|conversation| {
            let turns: Vec<_> = conversation.turns.iter().map(|turn| self.told_turn(turn)).collect();
            json!([self.group(&conversation.id), conversation.file, conversation.resolved, conversation.visible_request.as_deref().map(|id| self.request(id)), turns])
        }).collect();
        json!(conversations)
    }

    fn told_turn(&self, turn: &InlineHistoryTurn) -> Value {
        json!([
            self.request(&turn.request_id), turn.prompt, turn.answer, turn.context_reads, turn.before, turn.allow_expansion, told_place(&turn.location),
            turn.expanded_location.as_ref().map(told_place), turn.state, turn.disposition, turn.result, turn.error, turn.transaction_id.is_some(),
            turn.change_summary, turn.session_id, turn.hidden_comments, turn.comment_fingerprints.iter().map(Option::is_some).collect::<Vec<_>>(),
            turn.comment_locations.iter().map(told_place).collect::<Vec<_>>(), turn.comment_source_ids.iter().map(Option::is_some).collect::<Vec<_>>(),
        ])
    }

    fn told_open(&self) -> Value {
        // Null means that nothing has changed.
        let Some(open) = &self.editor.inline_assist else { return json!([]) };
        json!([
            self.group(&open.annotation_group_id), open.request_id.as_deref().map(|id| self.request(id)), open.session_id, open.scope,
            [open.range.start.line, open.range.start.character, open.range.end.line, open.range.end.character], open.expected_text, open.allow_expansion,
            open.transaction_id.is_some(), self.editor.inline_target_matches(open), told_state(&self.editor.inline_session_state(open)),
        ])
    }

    fn told_parked(&self) -> Value {
        let parked: Vec<_> = self.editor.inline_jobs.iter()
            .map(|(group, job)| {
                // red only reads what it kept of a prompt. Everything else can be out of date.
                let current = self.editor.inline_session_state(&job.session);
                let state = if matches!(job.state, InlineAssistPopupState::Prompt { .. }) { &job.state } else { &current };
                json!([self.group(group), job.session.request_id.as_deref().map(|id| self.request(id)), job.session.session_id, told_state(state), told_place(&job.location)])
            })
            .collect();
        json!(parked)
    }

    /// What red has asked of the agent in this step.
    fn told_calls(&mut self) -> Value {
        let here = get_workspace_path().to_string_lossy().into_owned();
        let calls = self.script.calls();
        let new = calls[self.calls..].iter().map(|call| match call {
            Call::InlineStart { request, prompt, context, .. } => json!(["start", self.request(request), prompt, self.told_context(context, &here)]),
            Call::InlineFollowup { request, session, prompt, context } =>
                json!(["followup", self.request(request), session.as_str(), prompt, self.told_context(context, &here)]),
            Call::Close(session) => json!(["close", session.as_str()]),
            Call::Ensure(_) => json!(["ensure"]),
            other => json!(["other", format!("{other:?}")]),
        }).collect::<Vec<_>>();
        self.calls = calls.len();
        json!(new)
    }
}

/// Whether it belongs to an open buffer is the last item.
fn told_place(place: &InlineLocation) -> Value {
    json!([place.file, place.start_char, place.end_char, place.detached, place.context_before, place.context_after, place.buffer_id.is_some()])
}

fn told_state(state: &InlineAssistPopupState) -> Value {
    use InlineAssistPopupState::*;
    match state {
        Prompt { initial, refining } => json!(["prompt", initial, refining]),
        Working => json!(["working"]),
        Ready { stale } => json!(["ready", stale]),
        WiderReady { stale, summary } => json!(["wider", summary, stale]),
        AnswerRetained(text) => json!(["retained", text]),
        Applied { edited, comments } => json!(["applied", edited, comments]),
        NeedsAgent(text) => json!(["needs agent", text]),
        Declined(text) => json!(["declined", text]),
        Failed(text) => json!(["failed", text]),
    }
}

fn source(random: &mut Random) -> String {
    let pieces = ["fn main() {", "    let value = compute(1, 2);", "\tif value > 3 {", "}", "", "    // a comment", "日本語 wide 👩‍👩‍👧 line é", "    value += 1;"];
    let count = pick(random, &[1, 5, 12, 12, 40]);
    let mut text: String = (0..count).map(|_| format!("{}\n", pieces[random.below(pieces.len())])).collect();
    if random.below(4) == 0 { text.pop(); }
    text
}
