//! Comments inside the text, for `red/editor/fixtures/inline_comments.jsonl`: walks that add comments, edit and move around
//! them, click on them and open them, in one window or more. They need no agent.
//!
//! Each line is `[settings, recording, comments]`. `recording` is one of `tools/recorder/red.rs`. A step that belongs to
//! comments has the input `{"set": {"comments": [...]}}`. `comments` tells after each step what red knows about them, and
//! null stands for "as before". A comment has the number in which it appeared.
//!
//! From walk 90 on they go through small terminals and Markdown with formulas, and also jump and search.
use std::path::PathBuf;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use serde_json::{json, Value};
use uuid::Uuid;

use super::{pick, Action, Buffer, Config, Editor, Random, TextPosition, Theme};
use crate::{
    editor::{
        display_layout::{inline_comment_block, InlineCommentContent},
        inline_comments::InlineCommentOrigin,
        recorder::Input,
        RenderBuffer,
    },
    inline_assist::InlineCommentInput,
};

const WALKS: usize = 90;
const SMALL_WALKS: usize = 30;
const STEPS: usize = 32;
const NOTES: [&str; 9] = [
    "Short.", "Consider handling the empty case here.", "two\nlines", "日本語 and é, a wide note",
    "This longer comment exercises wrapping in narrow windows. It stays with its line and never changes the file, however long it gets, \
     and at some point it has to end with three dots because only four rows are free.",
    "averyveryverylongwordwithoutanyspaceinitthatneedstobebrokensomewhere", "", "a\tb", "\n\nblank lines first",
];
const PLAIN: &[&str] = &[
    "j", "j", "k", "l", "w", "b", "$", "0", "G", "g g", "Ctrl-d", "Ctrl-u", "Ctrl-e", "Ctrl-y", "Ctrl-f", "Ctrl-b", "z z", "z t", "z b",
    "g j", "g k", "}", "H", "L", "M", "3 j", "5 Ctrl-e", "x", "d d", "2 d d", "p", "P", "J", "u", "u", "Ctrl-r", "> >", "o n e w Esc",
    "O Esc", "i a b Enter Esc", "A ! Esc", "V j d", "V k", "v j", "Esc", "Esc", "g W", "d G", "y y",
];
const ABOUT_COMMENTS: &[&str] = &["] i", "[ i", "Space v", "Space x", "Space X", "Space v", "] i"];
const WINDOWS: &[&str] = &["Ctrl-w s", "Ctrl-w v", "Ctrl-w w", "Ctrl-w c", "Ctrl-w w", "g W"];
const JUMPS: &[&str] = &["m a", "m b", "' a", "` b", "Ctrl-o", "/ v a l u e Enter", "/ e n d Enter", "n", "N", "*", "u"];
/// Without `i` and `A`, which ask an agent.
const IN_DIALOGS: &[&str] = &["Esc", "Esc", "h", "l", "j", "k", "Enter", "v", "x", "c", "r", "d", "[", "]", "Down", "Up", "q"];

/// `[message, width, rows, [kind and text of each row], width of the block, where its text begins]`.
pub fn blocks() -> Vec<Value> {
    let mut rows = Vec::new();
    for message in NOTES {
        for width in [0, 1, 2, 3, 4, 5, 6, 9, 14, 24, 40, 76] {
            for free in [0, 1, 2, 3, 4, 5, 6, 20] {
                let block = inline_comment_block(message, width, free);
                let content: Vec<_> = block.rows.iter().map(|row| match row {
                    InlineCommentContent::TopEdge => json!("top"),
                    InlineCommentContent::BottomEdge => json!("bottom"),
                    InlineCommentContent::Text(text) => json!([text]),
                }).collect();
                rows.push(json!([message, width, free, content, block.width, block.text_offset]));
            }
        }
    }
    rows
}

/// The recorder leaves the main thread alone, so the walks have a thread of their own.
pub fn walks() -> anyhow::Result<Vec<Value>> {
    let walking = std::thread::Builder::new().name("comments".into()).stack_size(64 << 20).spawn(|| {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let mut rows = Vec::new();
            for number in 0..WALKS + SMALL_WALKS {
                let mut walk = Walk::new(number)?;
                for _ in 0..STEPS { walk.step().await?; }
                rows.push(walk.finish());
            }
            anyhow::Ok(rows)
        })
    })?;
    walking.join().expect("the walks don't panic")
}

/// `[width, splits, rows of the screen]`: a folder with a comment, in ever smaller windows.
pub fn folders() -> anyhow::Result<Vec<Value>> {
    let walking = std::thread::Builder::new().name("folders".into()).stack_size(64 << 20).spawn(|| {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
        runtime.block_on(async {
            let folder = tempfile::tempdir()?;
            for name in ["a.txt", "b.txt"] { std::fs::write(folder.path().join(name), "")?; }
            let mut rows = Vec::new();
            for width in [80, 40, 30, 20, 8, 6, 5, 4, 3, 2, 1] {
                for splits in [0, 1, 5] {
                    if width < 20 && splits > 0 { continue }
                    rows.push(json!([width, splits, folder_screen(folder.path(), width, splits).await?]));
                }
            }
            anyhow::Ok(rows)
        })
    })?;
    walking.join().expect("the folders don't panic")
}

async fn folder_screen(folder: &std::path::Path, width: usize, splits: usize) -> anyhow::Result<Vec<String>> {
    let mut config: Config = toml::from_str(include_str!("../../../../default_config.toml"))?;
    config.lsp.enabled = false;
    config.clipboard.enabled = false;
    let mut buffer = Buffer::from_directory(folder)?;
    // Its real name is another one each time.
    buffer.directory.as_mut().expect("it is a folder").path = "/files".into();
    let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
    let mut editor = Editor::with_size(lsp, width, 14, config, Theme::default(), vec![buffer])?;
    editor.test_disable_terminal_output();
    editor.set_inline_comment("Short.");
    for _ in 0..splits { editor.test_execute_production_action(Action::SplitVertical).await?; }
    let mut frame = RenderBuffer::new(width, 14, &crate::theme::Style::default());
    editor.render(&mut frame)?;
    // The last two rows are the status line and the messages.
    Ok(frame.cells.chunks(width).take(12).map(|row| row.iter().map(|cell| cell.text.as_str()).collect()).collect())
}

struct Walk {
    random: Random,
    editor: Editor,
    settings: Value,
    /// By their number.
    ids: Vec<Uuid>,
    known: Vec<Value>,
    last: Value,
    groups: usize,
    small: bool,
}

impl Walk {
    fn new(number: usize) -> anyhow::Result<Self> {
        let small = number >= WALKS;
        let mut random = Random(9000 + number as u64);
        let mut config: Config = toml::from_str(include_str!("../../../../default_config.toml"))?;
        config.lsp.enabled = false;
        // So that it leaves the clipboard of this Mac alone.
        config.clipboard.enabled = false;
        config.wrap = Some(random.below(2) == 0);
        config.scrolloff = Some([0, 0, 2, 5][random.below(4)]);
        config.window_borders_ascii = random.below(4) == 0;
        config.relative_line_numbers = Some(random.below(4) == 0);
        let settings = json!({"wrap": config.wrap, "scrolloff": config.scrolloff, "window_borders_ascii": config.window_borders_ascii,
            "relative_line_numbers": config.relative_line_numbers});
        let size: (usize, usize) = pick(&mut random, if small { &[(30, 9), (20, 8), (14, 7), (9, 6), (60, 8)] } else { &[(80, 24), (80, 24), (60, 16), (40, 12), (24, 9), (100, 40)] });
        let markdown = number % 6 == 5;
        let buffer = if small && number % 2 == 1 { Buffer::new(Some("notes.md".into()), formulas()) } else if markdown { Buffer::new(Some("notes.md".into()), markdown_text()) } else { Buffer::new(None, source(&mut random)) };
        let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
        let mut editor = Editor::with_size(lsp, size.0, size.1, config, Theme::default(), vec![buffer])?;
        editor.test_disable_terminal_output();
        // It only has to be there. `finish` takes the recording before anything gets written.
        editor.recorder.folder = Some(PathBuf::from("/nowhere"));
        Ok(Self { random, editor, settings, ids: vec![], known: vec![], last: Value::Null, groups: 0, small })
    }

    fn finish(mut self) -> Value {
        let recording = self.editor.recorder.recording.take();
        self.editor.recorder.folder = None;
        let mut recording = json!(recording.expect("the walk was recorded"));
        // The settings tell it, and `configs.json` has none of these.
        recording["start"]["config"] = Value::Null;
        recording["name"] = json!("comments");
        json!([self.settings, recording, self.known])
    }

    async fn step(&mut self) -> anyhow::Result<()> {
        if self.editor.current_dialog.is_some() && self.random.below(8) > 0 {
            let keys = pick(&mut self.random, IN_DIALOGS);
            return self.keys(keys).await;
        }
        if self.small && self.random.below(5) == 0 {
            if self.random.below(2) == 0 {
                let keys = pick(&mut self.random, JUMPS);
                return self.keys(keys).await;
            }
            let line = self.random.below(self.editor.current_buffer().len() + 1);
            let character = self.random.below(120);
            return self.comment(json!(["go to", line, character])).await;
        }
        match self.random.below(100) {
            0..=11 => {
                let note = pick(&mut self.random, &NOTES);
                self.comment(json!(["sample", note])).await
            }
            12..=29 => {
                let first = self.random.below(self.editor.current_buffer().len() + 1);
                let mut notes = Vec::new();
                for _ in 0..1 + self.random.below(3) {
                    let start = 1 + self.random.below(5);
                    let end = start + [0, 0, 1, 3, 9][self.random.below(5)];
                    notes.push(json!([start, end, pick(&mut self.random, &NOTES)]));
                }
                if self.random.below(3) > 0 { self.groups += 1 }
                self.comment(json!(["group", format!("group{}", self.groups), first, notes])).await
            }
            30..=35 => {
                let start = self.random.below(self.editor.current_buffer().len() + 2);
                let end = start + self.random.below(3);
                let note = pick(&mut self.random, &NOTES);
                let kind = pick(&mut self.random, &["annotation", "annotation", "annotation", "preview"]);
                self.comment(json!([kind, start, end, note])).await
            }
            36..=40 if !self.ids.is_empty() => {
                let number = self.random.below(self.ids.len());
                let name = pick(&mut self.random, &["open", "focus", "choose", "next", "previous", "dismiss", "next card", "next open"]);
                self.comment(json!([name, number])).await
            }
            41..=42 => {
                let group = format!("group{}", self.random.below(self.groups + 1));
                let name = pick(&mut self.random, &["dismiss group", "select group"]);
                self.comment(json!([name, group])).await
            }
            43..=44 => {
                let name = pick(&mut self.random, &["NextInlineComment", "PreviousInlineComment"]);
                self.comment(json!([name])).await
            }
            45..=56 => {
                let keys = pick(&mut self.random, ABOUT_COMMENTS);
                self.keys(keys).await
            }
            57..=69 => self.mouse().await,
            70..=74 => {
                let keys = pick(&mut self.random, WINDOWS);
                self.keys(keys).await
            }
            75 => {
                let (width, height) = pick(&mut self.random, &[(80, 24), (50, 14), (30, 10), (100, 30)]);
                self.event(Event::Resize(width, height)).await
            }
            _ => {
                let keys = pick(&mut self.random, PLAIN);
                self.keys(keys).await
            }
        }
    }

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
                _ => KeyCode::Char(name.chars().next().unwrap()),
            };
            self.event(Event::Key(KeyEvent::new(code, modifiers))).await?;
        }
        Ok(())
    }

    /// Mostly on a comment, if one is on the screen.
    async fn mouse(&mut self) -> anyhow::Result<()> {
        let windows: Vec<_> = self.editor.window_manager.windows().into_iter().cloned().collect();
        let window = pick(&mut self.random, &windows);
        let layout = self.editor.layout_for_window(&window);
        let left = window.position.x + self.editor.gutter_width_for_window(&window) + 1;
        let (mut x, mut y) = (left + self.random.below(20), self.editor.window_to_terminal_y(&window, self.random.below(8)));
        if !layout.inline_comments.is_empty() && self.random.below(4) > 0 {
            let row = pick(&mut self.random, &layout.inline_comments);
            // Most of its targets are in the first cells.
            x = (left + self.random.below(14)).saturating_sub(self.random.below(3));
            y = self.editor.window_to_terminal_y(&window, row.row);
        }
        let kind = pick(&mut self.random, &[
            MouseEventKind::Down(MouseButton::Left), MouseEventKind::Down(MouseButton::Left), MouseEventKind::Down(MouseButton::Left),
            MouseEventKind::ScrollDown, MouseEventKind::ScrollUp,
        ]);
        let at = |kind| Event::Mouse(MouseEvent { kind, column: x as u16, row: y as u16, modifiers: KeyModifiers::NONE });
        self.event(at(kind)).await?;
        if matches!(kind, MouseEventKind::Down(_)) { self.event(at(MouseEventKind::Up(MouseButton::Left))).await?; }
        Ok(())
    }

    async fn event(&mut self, event: Event) -> anyhow::Result<()> {
        self.editor.test_execute_event(event).await?;
        self.note();
        Ok(())
    }

    async fn comment(&mut self, step: Value) -> anyhow::Result<()> {
        let recorded = self.editor.record_before(|| Input::Set(json!({"comments": step})));
        let result = self.do_comment(&step).await;
        self.editor.record_after(recorded, result.as_ref().err().map(|error| format!("error: {error}")));
        self.note();
        result
    }

    async fn do_comment(&mut self, step: &Value) -> anyhow::Result<()> {
        let editor = &mut self.editor;
        let number = |at: usize| step[at].as_u64().unwrap() as usize;
        let text = |at: usize| step[at].as_str().unwrap();
        let ids = &self.ids;
        let id = || ids[number(1)];
        let overlapping = |backwards, open| Action::NavigateOverlappingInlineComment { id: id(), backwards, open };
        let action = match text(0) {
            "sample" => {
                editor.set_inline_comment(text(1));
                return Ok(());
            }
            "group" => {
                let notes: Vec<InlineCommentInput> = step[3].as_array().unwrap().iter().map(|note| InlineCommentInput {
                    start_line: note[0].as_u64().unwrap() as usize,
                    end_line: Some(note[1].as_u64().unwrap() as usize),
                    message: note[2].as_str().unwrap().into(),
                }).collect();
                editor.replace_inline_comment_group(text(1), "session", "request", number(2), &notes);
                return Ok(());
            }
            kind @ ("annotation" | "preview") => {
                let origin = if kind == "preview" {
                    InlineCommentOrigin::HistoryPreview { request_id: "request".into(), comment_index: 0 }
                } else {
                    InlineCommentOrigin::AgentAnnotation { session_id: "session".into(), turn_id: "turn".into() }
                };
                let comment = editor.make_inline_comment(number(1), number(2), text(3).into(), origin);
                editor.inline_comments.push(comment);
                editor.layout_cache.borrow_mut().clear();
                return Ok(());
            }
            "go to" => {
                editor.move_to_text_position(TextPosition::new(number(1), number(2)));
                return Ok(());
            }
            "dismiss group" => {
                editor.dismiss_inline_comment_group(text(1));
                return Ok(());
            }
            "select group" => {
                editor.select_inline_comment_for_group(text(1));
                return Ok(());
            }
            "NextInlineComment" => Action::NextInlineComment,
            "PreviousInlineComment" => Action::PreviousInlineComment,
            "open" => Action::OpenInlineComment(id()),
            "focus" => Action::FocusInlineComment(id()),
            "choose" => Action::ChooseInlineComment(id()),
            "dismiss" => Action::DismissInlineCommentById(id()),
            "next card" => Action::NavigateInlineCommentCard { id: id(), backwards: false },
            "next open" => overlapping(false, true),
            "next" => overlapping(false, false),
            "previous" => overlapping(true, false),
            name => anyhow::bail!("no step {name}"),
        };
        editor.test_execute_production_action(action).await
    }

    fn note(&mut self) {
        for comment in &self.editor.inline_comments {
            if !self.ids.contains(&comment.id) { self.ids.push(comment.id) }
        }
        let editor = &self.editor;
        let number = |id: &Uuid| self.ids.iter().position(|known| known == id);
        let comments: Vec<_> = editor.inline_comments.iter().map(|comment| {
            let buffer = editor.buffer_manager.iter().find(|buffer| buffer.id() == comment.anchor.buffer_id).unwrap();
            let (start, end) = comment.lines(buffer);
            json!([number(&comment.id), start, end, comment.stale, comment.detached])
        }).collect();
        let selected: Vec<_> = editor.window_manager.windows().iter()
            .map(|window| editor.inline_comment_selection(window.id, editor.buffer_manager[window.buffer_index].id()).and_then(|id| number(&id)))
            .collect();
        let current = editor.current_inline_navigation().map(|(id, ordinal, count)| json!([number(&id), ordinal, count]));
        let shown = editor.current_dialog.as_ref().and_then(|dialog| dialog.inline_comment_id()).and_then(|id| number(&id));
        let state = json!([comments, selected, current, shown, editor.gutter_width()]);
        self.known.push(if state == self.last { Value::Null } else { state.clone() });
        self.last = state;
    }
}

fn source(random: &mut Random) -> String {
    let pieces = [
        "fn main() {", "    let value = compute(1, 2);", "\tif value > 3 {", "}", "", "    // a comment", "日本語 wide 👩‍👩‍👧 line é",
        "    a long line that goes on and on and on, far enough to need two or three rows in most of the windows of this recording, really",
    ];
    let count = pick(random, &[1, 6, 14, 40, 90]);
    let mut text: String = (0..count).map(|_| format!("{}\n", pieces[random.below(pieces.len())])).collect();
    if random.below(4) == 0 { text.pop(); }
    text
}

/// Nothing in it takes rows of its own, but formulas get drawn in place.
fn formulas() -> String {
    (0..14).map(|number| match number % 4 {
        0 => format!("Line {number} has the value $x^2 + \\alpha_{number}$ and then goes on, far enough for the end of a small window: $y_1$ end\n"),
        1 => "\n".into(),
        2 => format!("- item {number} with `code`, $\\beta \\leq 3$ and **bold** words\n"),
        _ => "Plain words without a value.\n".into(),
    }).collect()
}

fn markdown_text() -> String {
    let mut text = String::from("# Title\n\nSome *text* with a [link](https://example.com).\n\n| Name | Value |\n|---|---|\n| one | 1 |\n| two | a longer cell |\n\n");
    for number in 0..12 { text.push_str(&format!("- item {number} with `code` and **bold** words\n")); }
    text
}
