//! Writes down what red's screen grid, action bars and dialogs do, for `red/ui/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/ui.rs`, where it can ask private code.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use serde_json::{json, Value};

use super::{lines, Random};
use crate::action::Action;
use crate::color::Color;
use crate::config::CursorShape;
use crate::editor::recorder::plugins;
use crate::plugin_contract::dialogs::PickerHandle;
use crate::terminal_output::CursorState;
use crate::theme::{SelectionForegroundPriority, Style, Theme};
use crate::ui::render_buffer::Cell;
use crate::ui::*;
use crate::window::Point;

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    let theme = crate::theme::recorder::bundled_theme("red.json")?;
    std::fs::write(folder.join("grids.jsonl"), lines((0..80).map(|seed| grid(seed, &theme))))?;
    std::fs::write(folder.join("action_bars.jsonl"), lines(action_bars(&theme)))?;
    std::fs::write(folder.join("confirmations.jsonl"), lines(confirmations(&theme)))?;
    std::fs::write(folder.join("cursors.jsonl"), lines(cursors()))?;
    std::fs::write(folder.join("popups.jsonl"), lines((0..300).map(popup)))?;
    Ok(())
}

fn style(style: &Style) -> String {
    let color = |color: Option<Color>| color.map_or("-".to_string(), |color| color.to_string());
    let mut text = format!("{} on {}", color(style.fg), color(style.bg));
    for (set, name) in [(style.bold, " bold"), (style.italic, " italic"), (style.underline, " underline")] {
        if set {
            text.push_str(name);
        }
    }
    text
}

/// The cells' texts of a row, with `\u{1}` between them only where a cell has more or less than one character.
pub(super) fn cells(row: &[Cell]) -> String {
    row.iter().map(|cell| if cell.text.chars().count() == 1 { cell.text.clone() } else { format!("\u{1}{}\u{1}", cell.text) }).collect()
}

/// The styles of cells next to each other, as runs.
pub(super) fn runs(cells: &[Cell]) -> Vec<(usize, String)> {
    let mut runs: Vec<(usize, String)> = Vec::new();
    for cell in cells {
        let style = style(&cell.style);
        match runs.last_mut() {
            Some((count, last)) if *last == style => *count += 1,
            _ => runs.push((1, style)),
        }
    }
    runs
}

/// Each row, then the styles as runs over the whole grid.
pub(super) fn screen(buffer: &RenderBuffer) -> Value {
    let rows: Vec<String> = buffer.cells.chunks(buffer.width.max(1)).map(cells).collect();
    json!({"rows": rows, "styles": runs(&buffer.cells)})
}

const TEXTS: [&str; 12] = [
    "", "a", "plain text", "世界 wide", "e\u{301}x", "👨‍👩‍👧 family", "tab\tin it", "\u{1b}[31mred", "x\u{200b}y", "🇧🇷🇦🇷", "a longer line of text that never fits",
    "line\nbreak",
];

fn color(random: &mut Random) -> Color {
    let mut byte = || random.below(256) as u8;
    let (r, g, b, a) = (byte(), byte(), byte(), byte());
    if a % 3 == 0 { Color::Rgba { r, g, b, a } } else { Color::Rgb { r, g, b } }
}

fn any_style(random: &mut Random) -> Style {
    let fg = (random.below(4) > 0).then(|| color(random));
    let bg = (random.below(3) > 0).then(|| color(random));
    Style { fg, bg, bold: random.below(4) == 0, italic: random.below(5) == 0, underline: random.below(6) == 0 }
}

/// Random drawing into a small grid, with the changes against the grid before.
fn grid(seed: u64, theme: &Theme) -> Value {
    let mut random = Random(seed + 1);
    let (width, height) = [(12, 4), (20, 5), (1, 1), (3, 2), (40, 3)][seed as usize % 5];
    let first = any_style(&mut random);
    let mut buffer = RenderBuffer::new(width, height, &first);
    let mut shown = buffer.clone();
    let mut steps = Vec::new();
    for _ in 0..12 {
        let (x, y) = (random.below(width + 2), random.below(height + 1));
        let (w, h) = (random.below(width + 2), random.below(height + 2));
        let text = TEXTS[random.below(TEXTS.len())];
        let look = any_style(&mut random);
        let paint = color(&mut random);
        let c = ['a', ' ', '│', '世', '\u{7}'][random.below(5)];
        let (from, to) = (Point::new(x, y.min(height - 1)), Point::new(w, (y + random.below(2)).min(height - 1)));
        let points: Vec<Point> = (0..random.below(6)).map(|_| Point::new(random.below(width), random.below(height))).collect();
        let places: Vec<_> = points.iter().map(|point| [point.x, point.y]).collect();
        let mut after = buffer.clone();
        let mut run = |name: &str, with: Value, draw: &dyn Fn(&mut RenderBuffer)| {
            let panics = catch_unwind(AssertUnwindSafe(|| draw(&mut after))).is_err();
            json!({"do": name, "with": with, "panics": panics})
        };
        let mut step = match random.below(11) {
            0..=2 => run("set_text", json!([x, y, text, style(&look)]), &|b| b.set_text(x, y, text, &look)),
            3 => run("fill_rect", json!([x, y, w, h, c, style(&look)]), &|b| b.fill_rect(x, y, w, h, c, &look, theme)),
            4 => run("set_char", json!([x, y, c, style(&look)]), &|b| b.set_char(x, y, c, &look, theme)),
            5 => run("set_bg", json!([x, y, paint.to_string()]), &|b| b.set_bg(x, y, &paint, theme)),
            6 => run("set_bg_for_range", json!([[from.x, from.y], [to.x, to.y], paint.to_string()]), &|b| b.set_bg_for_range(from, to, &paint, theme)),
            7 => run("set_default_bg_for_range", json!([[from.x, from.y], [to.x, to.y], paint.to_string()]), &|b| b.set_default_bg_for_range(from, to, &paint, theme)),
            8 => run("selection_content", json!([places, style(&look)]), &|b| b.apply_selection_for_points(points.clone(), &look, theme, SelectionForegroundPriority::Content)),
            9 => run("selection_selection", json!([places, style(&look)]), &|b| b.apply_selection_for_points(points.clone(), &look, theme, SelectionForegroundPriority::Selection)),
            _ => run("fill_ascii_spaces", json!([x, y, w, style(&look)]), &|b| b.fill_ascii_spaces(x, y, w, &look)),
        };
        if step["panics"] == json!(true) {
            steps.push(step);
            continue;
        }
        buffer = after;
        let changes = buffer.diff(&shown);
        step["changes"] = json!(changes.iter().map(|change| [change.x, change.y]).collect::<Vec<_>>());
        step["dump_diff"] = json!(buffer.dump_diff(&changes));
        let rows = [random.below(height + 1), 0, 0];
        step["rows"] = json!([rows.to_vec(), buffer.diff_rows(&shown, &rows).iter().map(|change| [change.x, change.y]).collect::<Vec<_>>(),
            buffer.diff_row_snapshots(&shown.snapshot_rows(&rows)).iter().map(|change| [change.x, change.y]).collect::<Vec<_>>()]);
        step["dump"] = json!([buffer.dump(false), buffer.dump(true)]);
        step["screen"] = screen(&buffer);
        shown.apply_changes(&changes);
        step["same_after_changes"] = json!(shown.cells == buffer.cells);
        steps.push(step);
    }
    json!({"size": [width, height], "style": style(&first), "steps": steps})
}

fn actions() -> Vec<UiAction> {
    let mut actions = vec![
        UiAction::new("send", "Enter", "Send").with_group("Main"),
        UiAction::new("cancel", "Esc", "Cancel").with_compact_label("No"),
        UiAction::new("scroll", "Ctrl-d/Ctrl-u", "Scroll half a page").with_compact_key("C-d/u").with_trigger("Ctrl-d"),
        UiAction::new("wide", "世", "世界 wide").with_modes([ActionMode::Normal]),
        UiAction::new("next", "n", "Next").with_modes([ActionMode::Insert, ActionMode::Visual]),
        UiAction::new("help", "?", "Help").with_description("Shows every key"),
        UiAction::new("bare", "", "No key"),
        UiAction::new("off", "x", "Disabled"),
    ];
    actions[0].priority = ActionPriority::Essential;
    actions[1].priority = ActionPriority::Essential;
    actions[5].priority = ActionPriority::Secondary;
    actions[6].priority = ActionPriority::Reference;
    actions[7].enabled = false;
    actions
}

const KEYS: [&str; 22] = [
    "", "a", "A", "Enter", "Esc", "Tab", "Shift-Tab", "Ctrl-d", "Ctrl-D", "Alt-x", "Up", "PageDown", "F1", "F12", "Space", "Backspace", "Delete", "Ctrl-Shift-a", "g g", "世",
    "Home", "Shift-Enter",
];

/// Every width of several action bars, then what a key's name means.
fn action_bars(theme: &Theme) -> Vec<Value> {
    let actions = actions();
    let modes = [None, Some(ActionMode::Normal), Some(ActionMode::Insert)];
    let mut answers = vec![json!({"actions": actions})];
    for mode in modes {
        for (status, context, help) in [(None, None, true), (Some("3 of 7 done"), Some("Search 世"), true), (Some("ok"), None, false)] {
            let mut bar = ActionBar::new(&actions).with_status(status);
            if let Some(mode) = mode {
                bar = bar.with_mode(mode);
            }
            if let Some(context) = context {
                bar = bar.with_context(context);
            }
            if !help {
                bar = bar.without_shortcut_help();
            }
            for width in (0..40).chain((40..120).step_by(7)) {
                let layout = bar.layout(width);
                let mut answer = json!({
                    "mode": mode, "status": status, "context": context, "help": help, "width": width,
                    "spans": layout.spans.iter().map(|span| json!([span.text, format!("{:?}", span.role)])).collect::<Vec<_>>(),
                    "hidden": layout.hidden_actions.iter().map(|action| action.id.clone()).collect::<Vec<_>>(),
                    "hidden_count": layout.hidden_count(),
                });
                if width % 9 == 4 {
                    let mut left = RenderBuffer::new(width + 3, 2, &theme.style);
                    let mut right = left.clone();
                    bar.render(&mut left, 1, 1, width, theme, &theme.ui_style.popup);
                    bar.render_right_aligned(&mut right, 1, 1, width, theme, &theme.ui_style.popup);
                    answer["left"] = screen(&left);
                    answer["right"] = screen(&right);
                }
                answers.push(answer);
            }
        }
    }
    for key in KEYS {
        let event = UiAction::new("id", key, "label").event();
        answers.push(json!({"key": key, "event": event.map(|event| format!("{event:?}"))}));
    }
    answers.push(json!({"menu": menu(theme, &actions)}));
    answers
}

fn menu(theme: &Theme, actions: &[UiAction]) -> Vec<Value> {
    let mut menu = ActionMenu::default();
    let mut steps = Vec::new();
    for step in ["open", "down", "j", "down", "k", "up", "activate", "open", "nothing", "down", "down", "down", "down", "down", "down", "down", "down", "activate", "open", "escape", "down"] {
        let answer = if step == "open" { menu.open(); None } else { menu.handle(step, actions) };
        let screens: Vec<_> = [(50, 16), (14, 5)].map(|(width, height)| {
            let mut buffer = RenderBuffer::new(width, height, &theme.style);
            menu.render(&mut buffer, theme, actions);
            screen(&buffer)
        }).into();
        steps.push(json!({"do": step, "answer": answer, "open": menu.is_open(), "screens": screens}));
    }
    steps
}

const MESSAGES: [&str; 4] = [
    "Close without saving?",
    "This file has changed on disk since you opened it, and your own changes aren't saved yet. What should happen to them?",
    "One\nTwo\n\n世界 wide\nfour\nfive\nsix\nseven\neight\nnine",
    "",
];

fn dialog(kind: &str, view: &SurfaceView, message: &str) -> Confirmation {
    match kind {
        "callback" => {
            let rows = vec![vec![
                ConfirmationSegment { text: "+ added 世 ".into(), style: Style { bold: true, ..Style::default() } },
                ConfirmationSegment { text: "and more text that may not fit".into(), style: Style { fg: Some(Color::Rgb { r: 1, g: 200, b: 3 }), ..Style::default() } },
            ]];
            let options = ConfirmationOptions { accept_label: Some("Do it".into()), cancel_label: None, rows, destructive: true };
            Confirmation::new_callback_with_options(view, "A title", message, PickerHandle::from_raw(7), options)
        }
        "actions" => Confirmation::new_actions(view, "Quit", message, "Quit", "Stay", Action::Quit(true), Action::CloseDialog),
        "destructive" => Confirmation::new_actions(view, "Quit", message, "Quit", "Stay", Action::Quit(true), Action::CloseDialog).destructive(),
        "prompt" => Confirmation::new_prompt(view, "Try it", message, ("Start", Action::Save), ("Later", Action::CloseDialog), ("More", Action::Undo)),
        _ => {
            let choices = vec![
                ConfirmationChoice::new("Keep mine", Some('k'), Action::Save),
                ConfirmationChoice::new("Load theirs", None, Action::Undo),
                ConfirmationChoice::new("Decide later", None, Action::CloseDialog),
            ];
            let question = Confirmation::new_choices(view, "Changed", message, choices, 2, 2);
            if kind == "to be read" { question.must_be_read() } else { question }
        }
    }
}

/// Keys and clicks on every kind of confirmation, in several sizes. Choices ignore keys that come too early or are held
/// down, so each step also says how many milliseconds passed before it. The clock stands still otherwise.
fn confirmations(theme: &Theme) -> Vec<Value> {
    let mut answers = Vec::new();
    let mut random = Random(5);
    let mut pauses = Random(6);
    plugins::begin(true);
    for kind in ["callback", "actions", "destructive", "prompt", "choices", "to be read"] {
        for message in MESSAGES {
            for (width, height) in [(80, 22), (34, 12), (24, 7), (7, 4)] {
                let view = SurfaceView { theme, width, height };
                let mut confirmation = dialog(kind, &view, message);
                let mut early = None;
                if matches!(kind, "choices" | "to be read") {
                    early = Some(json!(confirmation.handle_event(&key(KeyCode::Char('k'), KeyModifiers::NONE))));
                    plugins::wait(360);
                }
                let mut size = (width, height);
                let draw = |confirmation: &Confirmation, size: (usize, usize)| {
                    let mut buffer = RenderBuffer::new(size.0, size.1, &theme.style);
                    let failed = catch_unwind(AssertUnwindSafe(|| confirmation.draw(&mut buffer).unwrap())).is_err();
                    if failed { json!("panics") } else { screen(&buffer) }
                };
                let first = draw(&confirmation, size);
                let mut steps = Vec::new();
                for step in 0..14 {
                    let pause = [20, 280, 400, 720][pauses.below(4)];
                    plugins::wait(pause);
                    let codes = [KeyCode::Tab, KeyCode::Left, KeyCode::Right, KeyCode::Char('l'), KeyCode::Char('h'), KeyCode::Down, KeyCode::Up, KeyCode::PageDown, KeyCode::Char('j'),
                        KeyCode::Char('G'), KeyCode::BackTab, KeyCode::Enter, KeyCode::Esc, KeyCode::Char('y'), KeyCode::Char('n'), KeyCode::Char('k'), KeyCode::Char(' '), KeyCode::Char('q')];
                    let choice = random.below(codes.len() + 4);
                    let (name, answer) = if choice < codes.len() {
                        let modifiers = if random.below(8) == 0 { KeyModifiers::CONTROL } else { KeyModifiers::NONE };
                        (json!([format!("{:?}", codes[choice]), modifiers.bits()]), json!(confirmation.handle_event(&key(codes[choice], modifiers))))
                    } else if choice == codes.len() {
                        size = (20 + random.below(70), 6 + random.below(20));
                        (json!(["resize", size.0, size.1]), json!(confirmation.resize(size.0, size.1)))
                    } else {
                        let (x, y) = (random.below(size.0) as u16, random.below(size.1) as u16);
                        let kinds = [MouseEventKind::Down(MouseButton::Left), MouseEventKind::ScrollDown, MouseEventKind::ScrollUp];
                        let kind = kinds[choice - codes.len() - 1];
                        let event = Event::Mouse(MouseEvent { kind, column: x, row: y, modifiers: KeyModifiers::NONE });
                        (json!(["mouse", format!("{kind:?}"), x, y]), json!(confirmation.handle_event(&event)))
                    };
                    let drawn = if step % 5 == 4 { draw(&confirmation, size) } else { Value::Null };
                    steps.push(json!([name, answer, drawn, pause]));
                }
                answers.push(json!({
                    "kind": kind, "message": message, "size": [width, height], "early": early, "screen": first, "steps": steps,
                    "context": confirmation.shortcut_context(), "actions": confirmation.surface_actions(),
                }));
            }
        }
    }
    plugins::begin(false);
    answers
}

fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new(code, modifiers))
}

fn cursors() -> Vec<Value> {
    let shapes = [CursorShape::Default, CursorShape::BlinkingBlock, CursorShape::SteadyBlock, CursorShape::BlinkingUnderscore, CursorShape::SteadyUnderscore, CursorShape::BlinkingBar, CursorShape::SteadyBar];
    let mut answers = Vec::new();
    for shape in shapes {
        for position in [None, Some((0, 0)), Some((4, 9)), Some((70000, 1))] {
            for color in [None, Some(Color::Rgb { r: 1, g: 2, b: 250 })] {
                let state = CursorState { position, shape, color };
                let mut bytes = Vec::new();
                state.queue(&mut bytes).unwrap();
                answers.push(json!({"state": state, "bytes": String::from_utf8(bytes).unwrap()}));
            }
        }
    }
    answers
}

fn popup(seed: u64) -> Value {
    let mut random = Random(seed + 1);
    let mut rect = |limit| ScreenRect { x: random.below(6), y: random.below(6), width: random.below(limit), height: random.below(limit) };
    let viewport = rect(60);
    let point = (random.below(70), random.below(70));
    let mut band = || (random.below(3) == 0).then(|| (random.below(40), random.below(40)));
    let (avoid_rows, protected_rows) = (band(), band());
    let (width, height) = (random.below(70), random.below(40));
    let layout = OverlayLayout { viewport, anchor: point, avoid_rows, protected_rows };
    let place = catch_unwind(|| layout.popup_geometry(width, height)).ok();
    json!({
        "viewport": [viewport.x, viewport.y, viewport.width, viewport.height], "anchor": point, "avoid": avoid_rows, "protected": protected_rows,
        "content": [width, height], "place": place,
        "contains": viewport.contains(point.0, point.1), "offset": viewport.content_offset(point.1), "content_height": viewport.content_height(),
        "spinner": spinner_frame(seed * 77),
    })
}
