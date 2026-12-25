//! Drives red's pickers, prompts and panels with random keys and writes down every screen, for `red/ui/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/dialogs.rs`, where it can ask private code.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::time::Duration;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use serde_json::{json, Map, Value};

use super::colors::REGISTRY;
use super::ui::{cells, runs};
use super::{lines, Random};
use crate::config::{AppearanceConfig, AppearanceMode, EditingModel, PickerConfig, StatuslineConfig};
use crate::notification::{NotificationCounts, Severity};
use crate::plugin_contract::dialogs::PickerHandle;
use crate::preferences::PreferencesStore;
use crate::theme::{Theme, ThemeMode};
use crate::ui::*;

const SIZES: [(usize, usize); 7] = [(100, 30), (80, 24), (60, 16), (130, 36), (44, 12), (24, 8), (9, 4)];
const WORDS: [&str; 24] = [
    "open", "Open file", "src/editor.rs", "src/ui/picker.rs", "README.md", "世界", "naïve", "👨‍👩‍👧 family", "e\u{301}clair", "editor", "Editor: split window",
    "config/default_config.toml", "a", "A", "src/editor/file_vim/apply.rs", "docs/a b.md", "tab\there", "save all", "Save", "window left", "quit!", "x", "tests/it.rs", "a very long label that doesn't fit into any of the columns it gets, whatever the size",
];

/// Preview files. The paths are relative, so the port reads the same ones from its fixtures.
const PREVIEWS: [(&str, &str); 4] = [
    ("main.rs", "//! A file to look at.\nuse std::fmt;\n\nfn main() {\n    let name = \"世界\";\n    println!(\"Hello {name}\"); // a comment that goes on and on, further than any preview is wide, so it has to be cut or wrapped\n}\n\nstruct Point {\n    x: u32,\n\ty: u32,\n}\n\nimpl Point {\n    fn sum(&self) -> u32 {\n        self.x + self.y\n    }\n}\n// 19\n// 20\n// 21\n// 22\n// 23\n// 24\n// 25\n// 26\n// 27\n// 28\n// 29\n// 30\n// 31\n// 32\n// 33\n// 34\n"),
    ("notes.md", "# Notes\n\nSome *text* with `code` and a [link](https://example.com).\n\n- one\n- two 👨‍👩‍👧\n\n```rust\nlet x = 1;\n```\n"),
    ("plain.txt", "one\r\ntwo\ttab\n\n世界 wide\nlast line without an end"),
    ("empty.txt", ""),
];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    // The recorder's own folder and the fixtures get the same files.
    for root in [folder.to_path_buf(), Path::new("red/ui/fixtures").to_path_buf()] {
        std::fs::create_dir_all(root.join("preview"))?;
        for (name, text) in PREVIEWS {
            std::fs::write(root.join("preview").join(name), text)?;
        }
    }
    let themes = [crate::theme::recorder::bundled_theme("red.json")?, crate::theme::recorder::bundled_theme("github-light.json")?];
    std::fs::write(folder.join("pickers.jsonl"), lines((0..170).map(|seed| picker(seed, &themes))))?;
    std::fs::write(folder.join("panels.jsonl"), lines((0..180).map(|seed| panel(seed, &themes))))?;
    std::fs::write(folder.join("prompts.jsonl"), lines((0..200).map(prompt)))?;
    std::fs::write(folder.join("key_hints.jsonl"), lines((0..60).map(|seed| key_hints(seed, &themes))))?;
    std::fs::write(folder.join("shortcuts.jsonl"), lines((0..60).map(|seed| shortcuts(seed, &themes))))?;
    std::fs::write(folder.join("diagnostic_infos.jsonl"), lines((0..90).map(|seed| diagnostic_info(seed, &themes))))?;
    std::fs::write(folder.join("composers.jsonl"), lines((0..150).map(|seed| composer(seed, &themes))))?;
    std::fs::write(folder.join("inline_assists.jsonl"), lines((0..300).map(|seed| inline_assist(seed, &themes))))?;
    std::fs::write(folder.join("inline_histories.jsonl"), lines((0..240).map(|seed| inline_history(seed, &themes))))?;
    std::fs::write(folder.join("completions.jsonl"), lines((0..170).map(|seed| completion(seed, &themes))))?;
    std::fs::write(folder.join("hover_infos.jsonl"), lines((0..200).map(|seed| hover_info(seed, &themes))))?;
    std::fs::write(folder.join("signature_helps.jsonl"), lines((0..400).map(|seed| signature_help(seed, &themes))))?;
    Ok(())
}

/// What the screen showed last, so that a step only needs the rows that differ.
#[derive(Default)]
pub(super) struct Shown {
    rows: Vec<Value>,
    styles: Vec<Value>,
}

impl Shown {
    pub(super) fn paint(&mut self, size: (usize, usize), theme: &Theme, draw: impl FnOnce(&mut RenderBuffer) -> anyhow::Result<()>) -> Value {
        let mut buffer = RenderBuffer::new(size.0, size.1, &theme.style);
        match catch_unwind(AssertUnwindSafe(|| draw(&mut buffer))) {
            Err(_) => return json!("panics"),
            Ok(Err(error)) => return json!({"error": error.to_string()}),
            Ok(Ok(())) => {}
        }
        let rows: Vec<Value> = buffer.cells.chunks(size.0.max(1)).map(|row| json!(cells(row))).collect();
        let styles: Vec<Value> = buffer.cells.chunks(size.0.max(1)).map(|row| json!(runs(row))).collect();
        let changed = |new: &[Value], old: &[Value]| -> Map<String, Value> {
            new.iter().enumerate().filter(|(y, row)| old.get(*y) != Some(*row)).map(|(y, row)| (y.to_string(), row.clone())).collect()
        };
        let answer = json!({"rows": changed(&rows, &self.rows), "styles": changed(&styles, &self.styles)});
        *self = Self { rows, styles };
        answer
    }
}

fn word(random: &mut Random) -> String {
    WORDS[random.below(WORDS.len())].to_string()
}

pub(super) fn some<T>(random: &mut Random, one_in: usize, value: impl FnOnce(&mut Random) -> T) -> Option<T> {
    (random.below(one_in) == 0).then(|| value(random))
}

pub(super) fn size(random: &mut Random) -> (usize, usize) {
    SIZES[(random.below(SIZES.len())).min(random.below(SIZES.len()))]
}

fn event_name(event: &Event) -> Value {
    match event {
        Event::Key(key) => json!(["key", format!("{:?}", key.code), key.modifiers.bits()]),
        Event::Mouse(mouse) => json!(["mouse", format!("{:?}", mouse.kind), mouse.column, mouse.row]),
        Event::Paste(text) => json!(["paste", text]),
        other => json!(["other", format!("{other:?}")]),
    }
}

/// Mostly what `letters` offers, sometimes a key that moves or edits, a click, the wheel or a paste.
fn event(random: &mut Random, size: (usize, usize), letters: &[char]) -> Event {
    let key = |code, modifiers| Event::Key(KeyEvent::new(code, modifiers));
    let moves = [
        KeyCode::Down, KeyCode::Up, KeyCode::PageDown, KeyCode::PageUp, KeyCode::Home, KeyCode::End, KeyCode::Left, KeyCode::Right, KeyCode::Tab, KeyCode::BackTab,
        KeyCode::Backspace, KeyCode::Delete, KeyCode::Enter, KeyCode::Esc, KeyCode::F(1), KeyCode::F(6), KeyCode::F(2),
    ];
    match random.below(20) {
        0..=6 => key(KeyCode::Char(letters[random.below(letters.len())]), KeyModifiers::NONE),
        7..=12 => key(moves[random.below(moves.len()).min(random.below(moves.len()))], KeyModifiers::NONE),
        13..=14 => key(KeyCode::Char(['n', 'p', 'u', 'd', 'w', 'a', 'e', 'k', 'j', 'l', 'r', 'f', 'b', 't', 'y', 'c'][random.below(16)]), KeyModifiers::CONTROL),
        15 => key([KeyCode::Backspace, KeyCode::Enter, KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down, KeyCode::Char('b'), KeyCode::Char('p')][random.below(8)], [KeyModifiers::ALT, KeyModifiers::SHIFT, KeyModifiers::CONTROL][random.below(3)]),
        16..=18 => {
            let kind = [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Down(MouseButton::Left), MouseEventKind::ScrollDown, MouseEventKind::ScrollUp, MouseEventKind::Moved, MouseEventKind::Down(MouseButton::Right)][random.below(6)];
            Event::Mouse(MouseEvent { kind, column: random.below(size.0) as u16, row: random.below(size.1) as u16, modifiers: KeyModifiers::NONE })
        }
        _ => Event::Paste(["ed", "two\nlines", "世界", "\r\n", "tab\tin"][random.below(5)].to_string()),
    }
}

/// Fourteen steps on one dialog. Each has the event, red's answer, the cursor and the rows that changed.
/// Clicks follow each other at once, except after a step "wait", when a second click no longer counts as a double one.
pub(super) fn session(
    random: &mut Random, dialog: &mut dyn Component, first_size: (usize, usize), themes: &[Theme; 2], letters: &[char],
    mut other: impl FnMut(&mut Random, &mut dyn Component) -> Option<Value>,
) -> Value {
    let (mut size, mut theme, mut shown) = (first_size, &themes[0], Shown::default());
    let first = shown.paint(size, theme, |buffer| dialog.draw(buffer));
    let mut steps = vec![json!([["start"], null, dialog.cursor_position(), first])];
    for _ in 0..14 {
        let (name, answer) = match random.below(24) {
            0 => {
                size = SIZES[random.below(SIZES.len())];
                (json!(["resize", size.0, size.1]), json!(dialog.resize(size.0, size.1)))
            }
            1 if random.below(3) == 0 => {
                theme = &themes[random.below(2)];
                dialog.set_theme(theme);
                (json!(["theme", usize::from(std::ptr::eq(theme, &themes[1]))]), Value::Null)
            }
            2 if random.below(3) == 0 => {
                std::thread::sleep(Duration::from_millis(420));
                (json!(["wait"]), Value::Null)
            }
            3..=5 => match other(random, dialog) {
                Some(done) => (done, Value::Null),
                None => continue,
            },
            _ => {
                let event = event(random, size, letters);
                let name = event_name(&event);
                match catch_unwind(AssertUnwindSafe(|| dialog.handle_event(&event))) {
                    // Some actions of the message history can't be serialized.
                    Ok(answer) => (name, serde_json::to_value(&answer).unwrap_or_else(|_| json!({"debug": format!("{answer:?}")}))),
                    Err(_) => {
                        steps.push(json!([name, "panics"]));
                        break;
                    }
                }
            }
        };
        let screen = shown.paint(size, theme, |buffer| dialog.draw(buffer));
        steps.push(json!([name, answer, dialog.cursor_position(), screen]));
    }
    json!({"context": dialog.shortcut_context(), "actions": dialog.surface_actions(), "steps": steps})
}

fn preview(random: &mut Random) -> Value {
    match random.below(6) {
        0 => json!({"text": "plain text\nwith 世界\tand a tab\n\nand a line that is a good deal longer than most previews are wide, so it gets cut"}),
        1 => json!({"text": "fn main() {\n    let x = 1;\n}\n", "language": "rust"}),
        2 => json!({"path": "red/ui/fixtures/preview/missing.rs", "line": 3}),
        _ => {
            let (name, text) = PREVIEWS[random.below(PREVIEWS.len())];
            let mut place = json!({"path": format!("red/ui/fixtures/preview/{name}")});
            if random.below(3) > 0 {
                place["line"] = json!(random.below(text.lines().count() + 2));
                if random.below(2) == 0 {
                    place["column"] = json!(random.below(12));
                }
                if random.below(2) == 0 {
                    let from = random.below(8);
                    place["matches"] = json!([[from, from + 1 + random.below(9)]]);
                }
            }
            place
        }
    }
}

fn item(random: &mut Random, at: usize, tree: bool) -> Value {
    let label = word(random);
    let mut item = json!({"id": if random.below(4) == 0 { label.clone() } else { format!("item {at}") }, "label": label});
    let kinds = ["FilePath", "Command", "Function", "Struct", "Theme", "Folder", "unknown"];
    let fields = [
        ("kind", some(random, 2, |r| json!(kinds[r.below(kinds.len())]))),
        ("annotation", some(random, 2, |r| json!(word(r)))),
        ("detail", some(random, 3, |r| json!(word(r)))),
        ("preview", some(random, 3, preview)),
        ("icon", some(random, 5, |r| [json!("★"), json!({"text": "世", "role": "warning"}), json!({"kind": "folder", "role": "error"}), json!({"kind": "nothing"})][r.below(4)].clone())),
        ("matches", some(random, 6, |r| { let from = r.below(4); json!([[from, from + 1 + r.below(3)]]) })),
        ("detail_matches", some(random, 8, |r| { let from = r.below(4); json!([[from, from + 1 + r.below(3)]]) })),
    ];
    for (name, value) in fields {
        if let Some(value) = value {
            item[name] = value;
        }
    }
    let data = match random.below(8) {
        0 => json!({"search_path": word(random)}),
        1 => json!({"shortcut": "Ctrl-w s", "colon": ":split", "category": "Window"}),
        2 => json!({"line": random.below(3000), "column": random.below(200)}),
        3 => json!({"annotation_right_margin": random.below(5)}),
        _ if tree && at > 0 => json!({"parent_id": format!("item {}", random.below(at))}),
        _ => Value::Null,
    };
    item["data"] = data;
    item
}

fn items(random: &mut Random) -> Value {
    let count = [0, 1, 3, 7, 14, 40][random.below(6)];
    let tree = random.below(4) == 0;
    (0..count).map(|at| item(random, at, tree)).collect()
}

/// A picker as a plugin opens it, with the updates that a plugin sends.
fn picker(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let size = size(random);
    let config = json!({
        "input_position": (["top", "bottom"][random.below(2)]), "tree_guides": random.below(4) > 0,
        "icons": {"style": (["unicode", "nerd_font", "ascii", "none"][random.below(4)]), "color": random.below(3) > 0},
    });
    let list = items(random);
    let mut options = json!({
        "external_filter": random.below(4) == 0, "initial_query": some(random, 4, |r| ["ed", "src", "o", "世"][r.below(4)]).unwrap_or(""),
        "item_layout": (["default", "label_first"][random.below(2)]), "presentation": (["default", "default", "compact"][random.below(3)]),
        "badges": some(random, 4, |r| vec![word(r), "hidden".to_string()]).unwrap_or_default(),
    });
    let fields = [
        ("placeholder", some(random, 2, |_| json!("Type to search"))), ("status", some(random, 3, |r| json!(word(r)))),
        ("initial_selection", some(random, 3, |r| json!(format!("item {}", r.below(12))))), ("preview", some(random, 8, preview)),
        ("actions", some(random, 3, |_| json!([{"key": "c-r", "action": "reload", "label": "Reload"}, {"key": "f2", "action": "rename"}, {"key": "tab", "action": "mark", "label": "Mark"}]))),
    ];
    for (name, value) in fields {
        if let Some(value) = value {
            options[name] = value;
        }
    }
    let title = some(random, 2, word);
    let parsed: PickerConfig = serde_json::from_value(config.clone()).unwrap();
    let preferences = PreferencesStore::in_memory();
    let surface = SurfaceView { theme: &themes[0], width: size.0, height: size.1 };
    let view = PickerView { surface, registry: &REGISTRY, config: &parsed, preferences: &preferences, editing_model: EditingModel::default() };
    let mut picker = Picker::new_dynamic(title.clone(), &view, serde_json::from_value(list.clone()).unwrap(), 7, serde_json::from_value(options.clone()).unwrap());
    let update = |random: &mut Random, dialog: &mut dyn Component| {
        let (name, value) = match random.below(6) {
            0 => ("items", items(random)),
            1 => ("query", json!(["", "e", "src", "zz"][random.below(4)])),
            2 => ("selection", json!(format!("item {}", random.below(9)))),
            3 => ("status", json!(some(random, 2, word))),
            4 => ("badges", json!((0..random.below(3)).map(|_| word(random)).collect::<Vec<_>>())),
            _ => ("preview", json!(some(random, 2, preview))),
        };
        let from = value.clone();
        let update = match name {
            "items" => PickerUpdate::Items(serde_json::from_value(from).unwrap()),
            "query" => PickerUpdate::Query(serde_json::from_value(from).unwrap()),
            "selection" => PickerUpdate::Selection(serde_json::from_value(from).unwrap()),
            "status" => PickerUpdate::Status(serde_json::from_value(from).unwrap()),
            "badges" => PickerUpdate::Badges(serde_json::from_value(from).unwrap()),
            _ => PickerUpdate::Preview(serde_json::from_value(from).unwrap()),
        };
        dialog.update_picker(7, update);
        Some(json!(["update", name, value]))
    };
    let played = session(random, &mut picker, size, themes, &['e', 'd', 's', 'r', 'o', ' ', 'c', '世', '/', '.', 'E', 'z'], update);
    json!({"title": title, "size": [size.0, size.1], "config": config, "items": list, "options": options, "played": played})
}

fn mode(random: &mut Random) -> Option<ThemeMode> {
    [None, Some(ThemeMode::Light), Some(ThemeMode::Dark)][random.below(3)]
}

/// The small dialogs: the input prompt, a text popup, messages, the status line's layout, and both theme dialogs.
fn panel(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let size = size(random);
    let theme = &themes[0];
    let view = SurfaceView { theme, width: size.0, height: size.1 };
    let config = PickerConfig::default();
    let preferences = PreferencesStore::in_memory();
    let pickers = PickerView { surface: view, registry: &REGISTRY, config: &config, preferences: &preferences, editing_model: EditingModel::default() };
    let handle = some(random, 2, |_| 9);
    let nothing = |_: &mut Random, _: &mut dyn Component| None;
    let (kind, with, letters, mut dialog): (&str, Value, Vec<char>, Box<dyn Component>) = match seed % 6 {
        0 => {
            let (title, initial, masked) = (word(random), ["", "name", "世界 e\u{301}", "two\nlines", "tab\tin it and a text that is longer than the field is wide, by a good deal"][random.below(5)], random.below(4) == 0);
            let submit = crate::action::Action::Print;
            let prompt = if masked { InputPrompt::secret(&view, title.clone(), submit) } else { InputPrompt::new(&view, title.clone(), initial, submit) };
            ("input", json!({"title": title, "initial": initial, "secret": masked}), vec!['a', 'b', ' ', '世', '\u{301}', '-'], Box::new(prompt))
        }
        1 => {
            let text: String = (0..random.below(9)).map(|_| word(random) + "\n").collect();
            let cursor = (random.below(size.0), random.below(size.1));
            ("info", json!({"text": text, "cursor": [cursor.0, cursor.1]}), vec!['q', 'j'], Box::new(Info::for_view(view, cursor, text)))
        }
        2 => messages(random, size, theme),
        3 => {
            let names = ["mode", "git_branch", "filename", "syntax", "position", "diagnostics", "git_changes", "lsp_status", "current_symbol", "selection", "recording", "search_matches"];
            let mut sides = [Vec::new(), Vec::new()];
            for name in names {
                match random.below(4) {
                    0 | 1 => sides[random.below(2)].push(name),
                    _ => {}
                }
            }
            let config = json!({"left": sides[0], "right": sides[1]});
            let parsed: StatuslineConfig = serde_json::from_value(config.clone()).unwrap();
            ("statusline", config, vec!['h', 'j', 'k', 'l', 'H', 'J', 'K', 'L', 'x', 's', ' ', 'q'], Box::new(StatuslineLayoutPanel::for_view(view, &parsed)))
        }
        4 => {
            let catalog: Vec<_> = (0..random.below(20)).map(|at| (format!("{} {at}", word(random)), format!("theme{at}.json"), mode(random), word(random))).collect();
            let (slot, back, current) = (mode(random), random.below(2) == 0, format!("theme{}.json", random.below(12)));
            let pair = AppearanceConfig { mode: AppearanceMode::Fixed, light_theme: Some("theme1.json".into()), dark_theme: some(random, 2, |_| "theme2.json".to_string()) };
            let with = json!({
                "catalog": catalog.iter().map(|(name, file, mode, detail)| json!([name, file, mode.map(|mode| mode.label()), detail])).collect::<Vec<_>>(),
                "slot": slot.map(|mode| mode.label()), "return": back, "current": current, "pair": pair, "handle": handle,
            });
            let catalog = catalog.into_iter().map(|(name, file, mode, detail)| ThemeCatalogEntry { name, file, mode, detail }).collect();
            let browser = ThemeBrowser::new(&pickers, catalog, slot, back, &current, pair, handle.map(PickerHandle::from_raw));
            ("themes", with, vec!['e', 'o', 's', '1', ' ', 'a'], Box::new(browser))
        }
        _ => {
            let (enabled, light, dark, appearance) = (random.below(2) == 0, word(random), word(random), mode(random));
            let with = json!({"enabled": enabled, "light": light, "dark": dark, "appearance": appearance.map(|mode| mode.label()), "handle": handle});
            let settings = ThemeSettings::new(&pickers, enabled, light, dark, appearance, handle.map(PickerHandle::from_raw));
            ("theme_settings", with, vec!['j', 'k', ' ', 'q'], Box::new(settings))
        }
    };
    let played = session(random, dialog.as_mut(), size, themes, &letters, nothing);
    json!({"kind": kind, "with": with, "size": [size.0, size.1], "played": played})
}

fn messages(random: &mut Random, size: (usize, usize), theme: &Theme) -> (&'static str, Value, Vec<char>, Box<dyn Component>) {
    let severities = [Severity::Info, Severity::Success, Severity::Warning, Severity::Error];
    let rows: Vec<_> = (0..random.below(14)).map(|at| (at + 1, random.below(4), word(random), word(random))).collect();
    let (tasks, selected, scroll) = (random.below(3) == 0, random.below(rows.len() + 1), random.below(4));
    let detail = (0..random.below(12)).map(|_| word(random)).collect::<Vec<_>>().join(["\n", " "][random.below(2)]);
    let (query, searching, filter) = (["", "ed", "世"][random.below(3)], random.below(3) == 0, ["all", "errors", "unread"][random.below(3)]);
    let counts = [rows.len(), random.below(5), random.below(3), random.below(4), random.below(2), random.below(3)];
    let flags = [0; 4].map(|_| random.below(3) == 0);
    let feedback = some(random, 3, word);
    let with = json!({
        "rows": rows.iter().map(|(id, severity, summary, metadata)| json!([id, severities[*severity].label(), summary, metadata])).collect::<Vec<_>>(),
        "tasks": tasks, "selected": selected, "scroll": scroll, "detail": detail, "query": query, "searching": searching, "filter": filter,
        "counts": counts, "can_cancel": flags[0], "can_install": flags[1], "has_pack_tools": flags[2], "confirming_install": flags[3], "feedback": feedback,
    });
    let rows = rows.into_iter().map(|(id, severity, summary, metadata)| MessageRow {
        id: serde_json::from_value(json!(id)).unwrap(), severity: severities[severity], summary, metadata,
    }).collect();
    let view = MessagesView {
        tasks, rows, selected, detail, scroll, query: query.into(), searching, filter,
        counts: NotificationCounts { total: counts[0], active: counts[1], running: counts[2], unread: counts[3], needs_acknowledgment: counts[4], unseen: counts[5] },
        can_cancel: flags[0], can_install: flags[1], has_pack_tools: flags[2], confirming_install: flags[3], feedback,
    };
    let letters = "jkgGdux/fariytcq?".chars().collect();
    ("messages", with, letters, Box::new(MessagesPanel::new(view, size.0, size.1, theme)))
}

/// The multi-line prompt field with its small Vim, its history and the three rules for Enter.
fn prompt(seed: u64) -> Value {
    let random = &mut Random(seed + 1);
    let texts = ["", "one line", "first line\nsecond 世界 line\n\n  fourth (a [b] c), \"quoted text\"", "e\u{301}x 👨‍👩‍👧 family\ttab\nlast"];
    let text = texts[random.below(texts.len())];
    let history: Vec<&str> = ["fix the test", "explain this\nin two lines", "fix the build", "世界", "Fix it"].into_iter().take(random.below(6)).collect();
    let (policy, name) = [(PromptKeyPolicy::Vim, "vim"), (PromptKeyPolicy::EnterSends, "enter_sends"), (PromptKeyPolicy::EnterSendsWithShellHistory, "shell_history")][random.below(3)];
    let width = [40, 12, 1, 80][random.below(4)];
    let layout = crate::text_layout::LayoutOptions::grapheme(width);
    let mut buffer = PromptBuffer::with_history(text, history.iter().map(|text| text.to_string()).collect()).with_key_policy(policy);
    let state = |buffer: &PromptBuffer| {
        json!([buffer.text(), buffer.cursor(), format!("{:?}", buffer.mode()), buffer.display_text(), buffer.display_cursor(), buffer.has_pending_input(), buffer.history_search_query(), buffer.history_search_match_position()])
    };
    let first = state(&buffer);
    let mut last = first.clone();
    let mut steps = Vec::new();
    let letters: Vec<char> = "ihlwbexdcyrfta0$^GgjkvVpPuoOAIsSDCxJ~/n;,\"({w2 世".chars().collect();
    for _ in 0..40 {
        let event = event(random, (width, 5), &letters);
        let Ok(answer) = catch_unwind(AssertUnwindSafe(|| buffer.handle_event_with_layout_options(&event, layout))) else {
            steps.push(json!([event_name(&event), "panics"]));
            break;
        };
        let mut now = state(&buffer);
        let after = now.clone();
        if now == last {
            now = Value::Null;
        }
        last = after;
        steps.push(json!([event_name(&event), format!("{answer:?}"), now]));
        if format!("{answer:?}") == "Submit" && random.below(2) == 0 {
            let sent = buffer.take_submission();
            last = state(&buffer);
            steps.push(json!([["take"], sent, last]));
        }
    }
    json!({"text": text, "history": history, "policy": name, "width": width, "start": first, "steps": steps})
}

/// The floating prompt for an agent, for plugins that answer by event and for those that pass a callback.
fn composer(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let size = size(random);
    let view = SurfaceView { theme: &themes[0], width: size.0, height: size.1 };
    let long = "a prompt that is longer than the dialog is wide, so its words go on in the next row, and 世界 too ".repeat(12);
    let queries = ["", "", " \n\t", "inspect the workspace", "first\tline\r\n  second\rthird\n", "e\u{301}x 👨‍👩‍👧 family", long.as_str()];
    let (title, query) = (some(random, 2, word), queries[random.below(queries.len())].to_string());
    let history: Vec<String> = ["fix the test", "explain this\r\nin two lines", "世界"].into_iter().take(random.below(4)).map(String::from).collect();
    let handle = some(random, 2, |_| 9);
    let with = json!({"title": title, "query": query, "history": history, "handle": handle});
    let mut composer = match handle {
        Some(handle) => AgentComposer::new_callback(&view, title, query, history, crate::plugin_contract::dialogs::ComposerHandle::from_raw(handle)),
        None => AgentComposer::new(&view, title, 802, query, history, "agent".to_string()),
    };
    let letters: Vec<char> = "ihlwbexdcyra0$^GgjkvVpPuoOA /n 世\u{301}".chars().collect();
    let played = session(random, &mut composer, size, themes, &letters, |_, _| None);
    json!({"with": with, "size": [size.0, size.1], "played": played})
}

fn inline_state(random: &mut Random) -> (Value, InlineAssistPopupState) {
    use InlineAssistPopupState::*;
    let texts = [
        "", "no agent", "first line\nsecond line", "世界 and 👨‍👩‍👧 family", "one\n\ntwo\nthree\nfour\nfive\nsix",
        "a message that is a good deal longer than the popup is wide, so that it needs more than one row, and then it still goes on and on until all of its rows are full and the rest of it doesn't show, whatever the size of the window",
    ];
    let prompts = [
        "", "", "  ", "rename this", "first\nsecond", "世界 e\u{301}x 👨‍👩‍👧",
        "a prompt that is longer than the popup is wide, so its words go on in the next row, and in the one after it, and in many more rows than the popup shows at once, because somebody has a lot to say about a few lines of code and doesn't stop before everything is said, not even when the popup has been full for a long time",
    ];
    let (text, stale) = (texts[random.below(texts.len())].to_string(), random.below(2) == 0);
    match random.below(14) {
        0..=5 => {
            let prompt = prompts[random.below(prompts.len())];
            (json!(["prompt", prompt, stale]), Prompt { initial: prompt.into(), refining: stale })
        }
        6 => (json!(["working"]), Working),
        7 => (json!(["ready", stale]), Ready { stale }),
        8 => (json!(["wider", text, stale]), WiderReady { stale, summary: text }),
        9 => (json!(["retained", text]), AnswerRetained(text)),
        10 => {
            let comments = random.below(3);
            (json!(["applied", stale, comments]), Applied { edited: stale, comments })
        }
        11 => (json!(["needs agent", text]), NeedsAgent(text)),
        12 => (json!(["declined", text]), Declined(text)),
        _ => (json!(["failed", text]), Failed(text)),
    }
}

/// Mostly a window with room, and sometimes one with only a few cells.
fn inline_layout(random: &mut Random, size: (usize, usize)) -> (Value, OverlayLayout) {
    let (x, y) = (random.below(size.0 / 3 + 1), random.below(size.1 / 3 + 1));
    let (mut width, mut height) = (size.0 - x, size.1 - y);
    if random.below(4) == 0 {
        (width, height) = (random.below(width + 1), random.below(height + 1));
    }
    let anchor = (x + random.below(width + 2), y + random.below(height + 2));
    let mut rows = |one_in| some(random, one_in, |r| { let from = y + r.below(height + 1); (from, from + r.below(6)) });
    let (avoid_rows, protected_rows) = (rows(2), rows(3));
    let told = json!([x, y, width, height, anchor.0, anchor.1, avoid_rows, protected_rows]);
    (told, OverlayLayout { viewport: ScreenRect { x, y, width, height }, anchor, avoid_rows, protected_rows })
}

/// The popup for a small change by an agent. The editor also moves it, and asks it before it closes an unsent prompt.
fn inline_assist(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let size = size(random);
    let (told, state) = inline_state(random);
    let is_prompt = matches!(state, InlineAssistPopupState::Prompt { .. });
    let history: Vec<String> = ["fix the test", "explain this\nin two lines", "世界"].into_iter().take(random.below(4)).map(String::from).collect();
    let navigation = if is_prompt { None } else { some(random, 2, |r| (uuid::Uuid::from_u128(7 + r.below(3) as u128), 1 + r.below(3), 3)) };
    let label = if is_prompt { some(random, 3, |r| ["1 comment", "About 2 comments of an agent and a label that doesn't fit into a narrow window at all"][r.below(2)].to_string()) } else { None };
    let scope = ["line 1", "lines 3–12", "世界"][random.below(3)];
    let (place, layout) = inline_layout(random, size);
    let with = json!({"state": told, "history": history, "navigation": navigation.map(|(id, at, count)| json!([id.to_string(), at, count])), "label": label, "scope": scope, "place": place});
    let mut popup = InlineAssistPopup::for_layout(&themes[0], history, navigation, label, scope, state, layout);
    let letters: Vec<char> = "hl[]cdesvrApukHq iaw世x".chars().collect();
    let other = |random: &mut Random, dialog: &mut dyn Component| {
        if random.below(3) == 0 {
            let (told, layout) = inline_layout(random, size);
            dialog.update_overlay_layout(layout);
            return Some(json!(["place", told]));
        }
        let answer = dialog.request_inline_assist_close();
        let typed = match dialog.inline_assist_state() {
            Some(InlineAssistPopupState::Prompt { initial, refining }) => json!([initial, refining]),
            _ => Value::Null,
        };
        Some(json!(["close", answer, dialog.is_inline_draft_confirmation(), typed, dialog.is_sensitive_input()]))
    };
    let played = session(random, &mut popup, size, themes, &letters, other);
    json!({"with": with, "size": [size.0, size.1], "played": played})
}

/// One block of a conversation. The port gets it as its name and its parts.
fn history_block(random: &mut Random) -> (Value, HistoryBlock) {
    let texts = [
        "Explain this", "", "What does this do,\nand why is it so long that it can't fit into one line of a narrow panel, or even of a wide one?",
        "Context read:\nRead c/main.c:125–183 · editor revision 0\nsee https://example.com/a?b=c", "世界 naïve 👨\u{200d}👩\u{200d}👧 /abs/file.rs:3",
        "**Useful answer** with [another file](src/other.rs:7:2), `code` and [a page](https://example.com).\n\n- one\n- two\n\n```rust\nfn demo() -> u32 { return 1; }\n```\n\n---\n\nThe end.",
    ];
    let text = texts[random.below(texts.len())].to_string();
    let files = ["main.rs", "a/notes.md", "x.unknown"];
    let file = files[random.below(files.len())].to_string();
    let sources = ["fn demo() { return 1; }\n", "", "// 世界\nlet name = \"a\";\n\tif name.len() > 1 {\n\t\tpanic!(\"a line that goes on and on, further than any panel here is wide, so it has to be wrapped somewhere\");\n\t}\n", "# Notes\n\nold\n1\n2\n3\n4\n5\n6\n7\n8\n9\nlast"];
    let source = sources[random.below(sources.len())].to_string();
    match random.below(9) {
        0 => (json!(["request", text]), HistoryBlock::Request(text)),
        1 => (json!(["plain", text]), HistoryBlock::Plain(text)),
        2 | 3 => (json!(["markdown", text]), HistoryBlock::Markdown(text)),
        4 => {
            let (told, status) = history_status(random);
            (json!(["status", told]), HistoryBlock::Status(status))
        }
        5 => {
            let (path, line) = (["src/a.rs", "/abs/b.rs", "c d.txt"][random.below(3)].to_string(), 1 + random.below(200));
            let text = format!("Open {path} at line {line}");
            (json!(["link", text, path, line]), HistoryBlock::FileLink { text, path, line })
        }
        6 => (json!(["code", file, source]), HistoryBlock::Code { file, source }),
        _ => {
            let after = if random.below(4) == 0 { source.clone() } else { source.replace("return 1", "return 2").replace("old", "new").replace("name", "title") + ["", "one more\n"][random.below(2)] };
            let label = ["after", "saved", "proposed"][random.below(3)].to_string();
            (json!(["diff", file, source, after, label]), HistoryBlock::Diff { file, before: source, after, label })
        }
    }
}

fn history_status(random: &mut Random) -> (Value, HistoryStatus) {
    let tones = [HistoryTone::Muted, HistoryTone::Info, HistoryTone::Success, HistoryTone::Warning, HistoryTone::Error];
    let (at, text) = (random.below(5), ["✓ Applied", "Unsaved", "source unchanged", "a state that takes many words, so that it gets a line or more for itself"][random.below(4)]);
    (json!([text, at]), HistoryStatus::new(text, tones[at]))
}

/// The browser for inline conversations. Its keys only become actions, so most of a session is what it shows.
fn inline_history(seed: u64, themes: &[Theme; 2]) -> Value {
    use crate::inline_history::HistoryView;
    let random = &mut Random(seed + 1);
    let size = size(random);
    let count = random.below(9);
    let rows: Vec<(String, bool)> = (0..count).map(|_| {
        let text = ["Explain this\nfile.c:1 · running", "Only one line", "", "界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界界\n👋👋👋 wide.rs:3 · kept", "Rename it, and tell me where else this name is used in the whole project, please\nsrc/a/very/long/path/to/some/file.rs:120–180 · applied · unsaved"][random.below(5)];
        (text.to_string(), random.below(4) == 0)
    }).collect();
    let selected = random.below(count.max(1));
    let location = some(random, 2, |r| ["src/main.rs:10–12", "a/path/that/is/much/too/long/for/the/narrow/panels/and/for/most/of/the/wide/ones/as/well/main.rs:10"][r.below(2)].to_string());
    let (told_statuses, statuses): (Vec<Value>, Vec<HistoryStatus>) = (0..random.below(4)).map(|_| history_status(random)).unzip();
    let (told_blocks, blocks): (Vec<Value>, Vec<HistoryBlock>) = (0..random.below(6)).map(|_| history_block(random)).unzip();
    let views = [HistoryView::Conversation, HistoryView::Reviewed, HistoryView::Before, HistoryView::Compare, HistoryView::Changes];
    let (view, can_jump, open_label) = (random.below(5), random.below(3) > 0, ["open", "review changes"][random.below(2)]);
    let cwd = ["/workspace", "/workspace/a b", ""][random.below(3)];
    let (searching, confirm_forget, can_restore) = (random.below(5) == 0, random.below(6) == 0, random.below(2) == 0);
    let (query, title, scroll) = (["", "two words", "世"][random.below(3)], ["Inline history", "Inline history · all workspaces"][random.below(2)], random.below(3) * random.below(12));
    let with = json!({"rows": rows, "selected": selected, "location": location, "can_jump": can_jump, "cwd": cwd, "statuses": told_statuses, "blocks": told_blocks, "view": view,
        "open_label": open_label, "scroll": scroll, "searching": searching, "query": query, "confirm_forget": confirm_forget, "title": title, "can_restore": can_restore});
    let detail = HistoryDetail { location, can_jump, cwd: cwd.into(), statuses, blocks, view: views[view], open_label };
    let rows = rows.into_iter().map(|(text, running)| InlineHistoryRow { text, running }).collect();
    let surface = SurfaceView { theme: &themes[0], width: size.0, height: size.1 };
    let mut panel = InlineHistoryPanel::for_view(surface, REGISTRY.clone(), rows, selected, detail, scroll, searching, query.into(), confirm_forget, title.into(), can_restore, std::time::Instant::now(), Default::default());
    let start = panel.scroll();
    let letters: Vec<char> = "jkGlhw/vgpsqrRdDyn x世".chars().collect();
    let other = |random: &mut Random, dialog: &mut dyn Component| {
        let delta = random.below(13) as isize - 6;
        Some(json!(["scroll", delta, dialog.scroll_inline_history(delta)]))
    };
    let played = session(random, &mut panel, size, themes, &letters, other);
    json!({"with": with, "starts": start, "size": [size.0, size.1], "played": played})
}

fn key_hints(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let size = SIZES[random.below(SIZES.len())];
    let hints: Vec<_> = (0..random.below(40)).map(|_| (["a", "Ctrl-w", "g", "Space", "世", "Enter"][random.below(6)].to_string(), word(random), random.below(3) == 0)).collect();
    let prefix = ["Space", "Ctrl-w", "g", "a very long prefix that nobody would ever configure, but that has to fit"][random.below(4)];
    let given: Vec<_> = hints.iter().cloned().map(|(key, label, is_group)| KeymapHint { key, label, is_group }).collect();
    let screen = Shown::default().paint(size, &themes[0], |buffer| draw_keymap_hints(buffer, &themes[0], prefix, &given));
    json!({"size": [size.0, size.1], "prefix": prefix, "hints": hints, "screen": screen})
}

fn shortcut_entry(entry: &ShortcutEntry) -> Value {
    json!([entry.group, entry.key, entry.label, entry.description])
}

/// The list of keyboard shortcuts, which has a search field of its own.
fn shortcuts(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let mut size = size(random);
    let mut entries = |limit: usize| -> Vec<ShortcutEntry> {
        (0..random.below(limit)).map(|_| {
            let mut entry = ShortcutEntry::new(["Files", "Window", "世界", ""][random.below(4)], ["a", "Ctrl-w s", "F1", "Space f"][random.below(4)], word(random));
            entry.description = some(random, 3, word).unwrap_or_default();
            entry.target = some(random, 2, |r| ShortcutTarget::Surface(["save", "open"][r.below(2)].into()));
            entry
        }).collect()
    };
    let (current, all) = (entries(12), entries(30));
    let targets = |entries: &[ShortcutEntry]| entries.iter().map(|entry| json!([shortcut_entry(entry), entry.target.as_ref().map(|target| format!("{target:?}"))])).collect::<Vec<_>>();
    let given = json!({"context": "Editor", "current": targets(&current), "all": targets(&all)});
    let mut list = KeyboardShortcuts::new("Editor".into(), current, all);
    let topic = some(random, 4, |r| ["save", "zz", "win"][r.below(3)]);
    if let Some(topic) = topic {
        list.search_all(topic);
    }
    let first_size = size;
    let mut shown = Shown::default();
    let mut steps = vec![json!([["start"], null, shown.paint(size, &themes[0], |buffer| list.render(buffer, &themes[0]))])];
    for _ in 0..14 {
        let (name, answer) = if random.below(12) == 0 {
            size = SIZES[random.below(SIZES.len())];
            (json!(["resize", size.0, size.1]), Value::Null)
        } else {
            let event = event(random, size, &['j', 'k', '/', 's', 'w', 'a', 'q', ' ', 'g', 'G', '世']);
            (event_name(&event), json!(format!("{:?}", list.handle_event(&event, size.0, size.1))))
        };
        steps.push(json!([name, answer, shown.paint(size, &themes[0], |buffer| list.render(buffer, &themes[0]))]));
    }
    json!({"with": given, "topic": topic, "size": [first_size.0, first_size.1], "steps": steps})
}

fn diagnostic(random: &mut Random) -> Value {
    let messages = [
        "unused variable: `one`", "", "mismatched types\nexpected `u8`, found `&str`", "first\r\nsecond\r\n\r\nlast  ", "世界 👨‍👩‍👧 e\u{301}clair", "tab\there",
        "a message that goes on and on, further than most windows are wide, and-it-has/some.words_that::are<very>long,so(they)have to be broken in the middle",
        "ends with its own code [E0308]", "    indented\n        more", "averyveryveryveryveryveryveryveryveryveryveryveryveryverylongwordwithoutanyspace",
    ];
    let mut value = json!({"range": {"start": {"line": 1, "character": 2}, "end": {"line": 1, "character": 4}}, "message": messages[random.below(messages.len())]});
    let related = |random: &mut Random| {
        let uri = ["file:///work/src/b.rs", "file:///work/a%20b%C3%A9.rs", "untitled:Untitled-1", "file:///"][random.below(4)];
        json!({"location": {"uri": uri, "range": {"start": {"line": random.below(200), "character": random.below(90)}, "end": {"line": 200, "character": 0}}}, "message": word(random)})
    };
    let fields = [
        ("severity", some(random, 1, |r| json!(1 + r.below(4))).filter(|_| random.below(6) > 0)),
        ("code", some(random, 2, |r| [json!("E0308"), json!(17), json!(""), json!("世")][r.below(4)].clone())),
        ("relatedInformation", some(random, 3, |r| (0..r.below(3)).map(|_| related(r)).collect())),
    ];
    for (name, given) in fields {
        if let Some(given) = given {
            value[name] = given;
        }
    }
    value
}

/// The window with the popup gets another place.
fn place(random: &mut Random, dialog: &mut dyn Component) -> Option<Value> {
    let (x, y) = (random.below(20), random.below(6));
    let (width, height) = (random.below(90), random.below(24));
    let anchor = (x + random.below(width + 3), y + random.below(height + 3));
    let layout = OverlayLayout { viewport: ScreenRect { x, y, width, height }, anchor, avoid_rows: None, protected_rows: None };
    dialog.update_overlay_layout(layout);
    Some(json!(["place", x, y, width, height, anchor.0, anchor.1]))
}

/// The popup that shows the diagnostics of a line. It stays at the cursor when the window gets another place.
fn diagnostic_info(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let size = size(random);
    let given: Value = (0..1 + random.below(5)).map(|_| diagnostic(random)).collect();
    let (anchor, offset) = ((random.below(size.0), random.below(size.1)), random.below(3));
    let surface = SurfaceView { theme: &themes[0], width: size.0, height: size.1 };
    let mut info = DiagnosticInfo::for_view(AnchoredView { surface, anchor, offset }, serde_json::from_value(given.clone()).unwrap());
    let letters = ['j', 'k', 'g', 'G', 'q', 'x', 'j', 'j', 'G'];
    let played = session(random, &mut info, size, themes, &letters, place);
    json!({"with": {"diagnostics": given, "anchor": [anchor.0, anchor.1], "offset": offset}, "size": [size.0, size.1], "played": played})
}

const NAMES: [&str; 22] = [
    "open", "openFile", "OpenOptions", "open_file", "• push_str", "  println!", "世界", "naïve", "Größe", "é", "👨‍👩‍👧family", "a", "A", "ab", "aB", "x\ty",
    "into_iter", "iter", "Iterator", "a_very_long_name_that_does_not_fit_into_the_popup_whatever_the_size_of_it_is_or_was", "", "STRASSE",
];
const DETAILS: [&str; 7] = ["(self)", "(…) -> Option<&str>", " as Größe", "std::fs", "core::iter::traits::collect", "世界", "a description that goes on and on until nobody reads it"];

fn candidate(random: &mut Random) -> Value {
    let name = |random: &mut Random| NAMES[random.below(NAMES.len())];
    let detail = |random: &mut Random| DETAILS[random.below(DETAILS.len())];
    let mut item = json!({"label": name(random)});
    if random.below(2) == 0 {
        item["labelDetails"] = json!({"detail": some(random, 2, detail), "description": some(random, 2, detail)});
    }
    if random.below(4) > 0 {
        item["kind"] = json!(1 + random.below(25));
    }
    for (field, one_in) in [("sortText", 3), ("filterText", 6), ("insertText", 4)] {
        if random.below(one_in) == 0 {
            item[field] = json!(name(random));
        }
    }
    for (field, one_in) in [("deprecated", 6), ("preselect", 15)] {
        if random.below(one_in) == 0 {
            item[field] = json!(random.below(4) > 0);
        }
    }
    if random.below(5) == 0 {
        item["commitCharacters"] = json!([([".", "("][random.below(2)]), ";", "ab", ""]);
    }
    item
}

/// The popup with completions. The editor also gives it new items or another filter, and asks where it is and what's selected.
fn completion(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let size = size(random);
    let filters = ["", "", "o", "op", "OP", "it", "é", "世", "zz", "strasse", "a", "_"];
    let items = |random: &mut Random| -> Value { (0..[0, 1, 3, 8, 14, 40][random.below(6)]).map(|_| candidate(random)).collect() };
    let given = items(random);
    let filter = filters[random.below(filters.len())];
    let anchor = (random.below(size.0), random.below(size.1));
    let bounded = random.below(5) > 0;
    let mut popup = CompletionUI::with_theme(&themes[0]);
    let read = |given: &Value| serde_json::from_value::<Vec<crate::lsp::types::CompletionResponseItem>>(given.clone()).unwrap();
    if bounded {
        popup.show_filtered_with_bounds(read(&given), filter, anchor.0, anchor.1, size.0, size.1);
    } else {
        popup.show(read(&given), anchor.0, anchor.1);
    }
    let shown = asked(&popup);
    let other = |random: &mut Random, dialog: &mut dyn Component| {
        if random.below(3) == 0 {
            let (given, filter) = (items(random), filters[random.below(filters.len())]);
            dialog.update_completion(read(&given), filter);
            return Some(json!(["update", given, filter, asked(dialog)]));
        }
        Some(json!(["ask", asked(dialog)]))
    };
    let letters = ['o', 'p', 'e', 'n', 'i', 't', '.', '(', ';', 'a', 'é', '_', 'O'];
    let played = session(random, &mut popup, size, themes, &letters, other);
    json!({"with": {"items": given, "filter": if bounded { filter } else { "" }, "anchor": [anchor.0, anchor.1], "bounded": bounded}, "shown": shown, "size": [size.0, size.1], "played": played})
}

fn asked(popup: &dyn Component) -> Value {
    json!({"bounds": popup.completion_popup_bounds(), "selected": popup.selected_completion(), "empty": popup.is_empty_completion(), "shortcuts": popup.has_shortcut_context()})
}

const DOCUMENTS: [&str; 14] = [
    "", "fn open(path: &str) -> File", "```rust\nfn open(path: &str) -> io::Result<File>\n```", "Opens a file.\n\nSee `File::open` and [the book](https://example.com/book) for *more* **about** ~~this~~ it.",
    "```rust\nstd::fs\n```\n\n```rust\npub fn read_to_string<P: AsRef<Path>>(path: P) -> io::Result<String>\n```\n\n---\n\nReads the entire contents of a file into a string.\n\n# Errors\n\n- one\n- two\n  1. inner\n\n> a quote\n> that goes on",
    "plain\r\ntext\twith a tab and 世界 👨\u{200d}👩\u{200d}👧 e\u{301}clair", "a sentence that goes on and on, further than most windows are wide, and-it-has/some.words_that::are<very>long,so(they)have to be broken in the middle",
    "| a | b |\n|---|--:|\n| one | 1 |\n| a longer cell | 世界 |", "~~~json\n{\"key\": [1, true, null]}\n~~~\n***\nafter the rule", "> ---\n\n- [x] done\n- [ ] open\n\n---",
    "```\nno language\n```\n```nosuch\nx = 1\n```\n    indented code", "one\n\ntwo\n\nthree\n\nfour\n\nfive\n\nsix\n\nseven\n\neight\n\nnine\n\nten\n\neleven\n\ntwelve", "<b>html</b> &amp; \\*escaped\\* <https://example.com>",
    "```python\ndef one(first, second=None):\n    \"\"\"Doc.\"\"\"\n    return first  # a comment that is long enough to reach far beyond the hundred and twenty columns that such a popup may have at most, really\n```",
];

fn hover_action(random: &mut Random, places: bool) -> HoverAction {
    use crate::action::Action;
    use crate::plugin_contract::location::{LocationColumnEncoding, OpenLocationTarget, PluginLocation};
    let label = ["Go to File", "Implementations", "", "Go to /work/src/a/very/long/path/that/does/not/fit/into/a/small/window.rs:12:3", "世界 é", "two\nlines"][random.below(6)];
    let action = if places || random.below(2) == 0 {
        let place = PluginLocation { path: format!("/work/{}", word(random)), line: random.below(90), column: random.below(9), column_encoding: LocationColumnEncoding::Utf16 };
        Action::OpenLocation(place, OpenLocationTarget::Current)
    } else {
        Action::Print(word(random))
    };
    HoverAction { label: label.to_string(), action }
}

fn hover_actions(random: &mut Random, most: usize, places: bool) -> Vec<HoverAction> {
    (0..random.below(most + 1)).map(|_| hover_action(random, places)).collect()
}

fn told(actions: &[HoverAction]) -> Value {
    actions.iter().map(|item| json!([item.label, item.action])).collect()
}

/// What a server says about a name, and the same popup with parts that agents use. Focus comes with a second K, and types when a server knows them.
fn hover_info(seed: u64, themes: &[Theme; 2]) -> Value {
    use crate::action::Action;
    let random = &mut Random(seed + 1);
    let size = size(random);
    let source = DOCUMENTS[random.below(DOCUMENTS.len())];
    let markdown = random.below(5) > 0;
    let actions = if random.below(2) == 0 { hover_actions(random, 11, false) } else { Vec::new() };
    let focus = [None, Some(HoverFocus::Preview), Some(HoverFocus::Preview), Some(HoverFocus::Loading(7)), Some(HoverFocus::Focused)][random.below(5)];
    let (anchor, offset) = ((random.below(size.0), random.below(size.1)), random.below(3));
    let surface = SurfaceView { theme: &themes[0], width: size.0, height: size.1 };
    let format = if markdown { HoverInfoFormat::Markdown } else { HoverInfoFormat::Plaintext };
    let focused = match focus { None => "none", Some(HoverFocus::Preview) => "preview", Some(HoverFocus::Loading(_)) => "loading", Some(HoverFocus::Focused) => "focused" };
    let mut given = json!({"source": source, "markdown": markdown, "actions": told(&actions), "focus": focused, "anchor": [anchor.0, anchor.1], "offset": offset});
    let mut info = HoverInfo::for_view(AnchoredView { surface, anchor, offset }, REGISTRY.clone(), source.to_string(), format, actions, focus);
    if focus.is_none() {
        let id = uuid::Uuid::from_u128(5);
        if random.below(2) == 0 {
            given["label"] = json!("A remark");
            info = info.with_label("A remark");
        }
        if random.below(3) == 0 {
            let (before, after) = ("one\ntwo\nthree\n", ["one\n2\nthree\n", "one\ntwo\nthree\nfour\n", "one\ntwo\nthree\n"][random.below(3)]);
            given["diff"] = json!(["src/a.rs", before, after, "after"]);
            info = info.with_diff("src/a.rs", before, after, "after");
        }
        if random.below(3) == 0 {
            given["close"] = json!(Action::Refresh);
            info = info.with_close_action(Action::Refresh);
        }
        if random.below(3) == 0 {
            given["navigation"] = json!(id.to_string());
            info = info.with_inline_navigation(id);
        }
        if random.below(3) == 0 {
            given["card"] = json!(id.to_string());
            info = info.with_inline_card(id);
        }
        if random.below(3) == 0 {
            given["shortcut"] = json!(["a", "accept", Action::Undo]);
            info = info.with_shortcut('a', "accept", Action::Undo);
        }
        if random.below(3) == 0 {
            let layout = OverlayLayout { viewport: ScreenRect { x: 2, y: 1, width: size.0.saturating_sub(4), height: size.1.saturating_sub(3) }, anchor, avoid_rows: None, protected_rows: None };
            given["source_card"] = json!(id.to_string());
            info = info.with_inline_source(id, layout);
        }
    }
    let before = json!([info.inline_comment_id().map(|id| id.to_string()), info.anchors_to_cursor()]);
    let mut asked_types = 7;
    let other = move |random: &mut Random, dialog: &mut dyn Component| {
        if random.below(3) == 0 {
            return place(random, dialog);
        }
        let passes = dialog.allows_event_passthrough();
        let Some(info) = dialog.lsp_hover() else { return Some(json!(["asked", passes, null])) };
        Some(match random.below(8) {
            0 => {
                info.focus();
                json!(["focus"])
            }
            1 | 2 => {
                asked_types += 1;
                info.loading_types(asked_types);
                json!(["loading", asked_types])
            }
            3..=6 => {
                let (id, targets) = (asked_types - i64::from(random.below(5) == 0), hover_actions(random, 3, true));
                let given = told(&targets);
                json!(["types", id, given, info.finish_types(id, targets)])
            }
            _ => json!(["asked", passes, [info.is_preview(), info.needs_type_definition()]]),
        })
    };
    let letters = ['j', 'k', 'j', 'g', 'G', 'q', 'K', 'h', 'l', 'a', '1', '2', '9', '0', '[', 'x'];
    let played = session(random, &mut info, size, themes, &letters, other);
    json!({"with": given, "asked": before, "size": [size.0, size.1], "played": played})
}

fn signature(random: &mut Random) -> Value {
    let labels = ["open(path: &str, mode: Mode) -> File", "f()", "add(int, int, int)", "名前(世界: 文字, é: e\u{301}, 👨\u{200d}👩\u{200d}👧: x)", "",
        "a_function_with_a_name_that_goes_on(first: Option<HashMap<String, Vec<usize>>>, second: impl Fn(&str) -> bool, third: &mut dyn Iterator<Item = u8>) -> Result<(), Box<dyn Error>>",
        "tab\tand\nline(x: a\tb)"];
    let label = labels[random.below(labels.len())];
    let documentation = |random: &mut Random| {
        let text = ["", "The path.", "words  that\n\ngo on `and` on, further than the popup is wide, so that they have to be cut off at its end, wherever that is on this screen", "世界 é"][random.below(4)];
        if random.below(2) == 0 { json!(text) } else { json!({"kind": "markdown", "value": text}) }
    };
    let units = label.encode_utf16().count();
    let parts: Vec<&str> = label.split([',', '(', ')']).map(str::trim).skip(1).collect();
    let parameter = |random: &mut Random| {
        let label = match random.below(3) {
            0 => json!([random.below(units + 2), random.below(units + 2)]),
            1 if !parts.is_empty() => json!(parts[random.below(parts.len())]),
            _ => json!(["int", "nowhere", "", "x"][random.below(4)]),
        };
        let mut value = json!({"label": label});
        if random.below(2) == 0 {
            value["documentation"] = documentation(random);
        }
        value
    };
    let mut value = json!({"label": label});
    if random.below(6) > 0 {
        value["parameters"] = if random.below(3) == 0 { parts.iter().map(|part| json!({"label": part})).collect() } else { (0..random.below(5)).map(|_| parameter(random)).collect() };
    }
    if random.below(2) == 0 {
        value["documentation"] = documentation(random);
    }
    if random.below(3) == 0 {
        value["activeParameter"] = json!(random.below(5));
    }
    value
}

/// The popup with the parameters of a call. It has no keys of its own, so each line is one screen.
fn signature_help(seed: u64, themes: &[Theme; 2]) -> Value {
    let random = &mut Random(seed + 1);
    let size = size(random);
    let theme = random.below(2);
    let mut help = json!({"signatures": (0..[1, 1, 1, 2, 3, 0][random.below(6)]).map(|_| signature(random)).collect::<Vec<_>>()});
    for name in ["activeSignature", "activeParameter"] {
        if random.below(2) == 0 {
            help[name] = json!(random.below(4));
        }
    }
    let (x, y) = (random.below(6), random.below(4));
    let (width, height) = if random.below(8) == 0 { (random.below(14), random.below(6)) } else { (size.0.saturating_sub(x), size.1.saturating_sub(y + 1)) };
    let anchor = (x + random.below(width + 1), y + random.below(height + 1));
    let layout = OverlayLayout { viewport: ScreenRect { x, y, width, height }, anchor, avoid_rows: None, protected_rows: Some((anchor.1, anchor.1)) };
    let completion = some(random, 3, |r| ScreenRect { x: anchor.0.min(r.below(size.0)), y: (anchor.1 + r.below(3)).saturating_sub(r.below(9)), width: 5 + r.below(40), height: 3 + r.below(8) });
    let documented = random.below(4) > 0;
    let read = serde_json::from_value::<crate::lsp::SignatureHelp>(help.clone()).unwrap();
    let screen = Shown::default().paint(size, &themes[theme], |buffer| crate::ui::signature_help::render(buffer, &themes[theme], &read, layout, completion, documented));
    let given = json!({"help": help, "place": [x, y, width, height, anchor.0, anchor.1], "documentation": documented, "theme": theme,
        "completion": completion.map(|rect| [rect.x, rect.y, rect.width, rect.height])});
    json!({"with": given, "size": [size.0, size.1], "screen": screen})
}
