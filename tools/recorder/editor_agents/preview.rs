//! The preview of an agent's latest edit, for `red/editor/fixtures/agent_preview.jsonl`: what it draws over the active
//! window, and what its keys, clicks and the wheel do.
//!
//! Each line is `[size, side of the conversation, its width, [step, answer, rows], ...]`. A row of the screen is null if
//! it looks as before, or else `[text, [start, foreground, background, bold], ...]`.
use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use serde_json::{json, Value};

use super::super::super::RenderBuffer;
use super::{agent_follow, pick, Action, Buffer, Config, Editor, Random, Theme};
use crate::color::Color;
use crate::config::KeyAction;
use crate::plugin;

const WALKS: usize = 48;
/// More walks, which start with splits. The active window is often too small then, and Follow borrows the largest one.
const SPLIT_WALKS: usize = 16;
const STEPS: usize = 12;
const PANEL: &str = "agent-conversation";

/// `[name, text]`. The first one is the user's own.
fn files() -> Vec<(&'static str, String)> {
    let numbered = |count: usize| (0..count).map(|line| format!("line {line} of a longer file\n")).collect::<String>();
    vec![
        ("mine.txt", numbered(30)),
        ("garden.txt", "seed\nplants\n".into()),
        ("long.txt", numbered(300)),
        ("wide.txt", format!("{}\nshort\n日本語 👩‍👩‍👧 é\n\ttab\n", "wide ".repeat(40))),
        ("empty.txt", String::new()),
        ("no_end.txt", "first\nsecond".into()),
        ("a/folder/with/a/very/long/path/that/needs/to/be/cut/because/it/does/not/fit/日本語.txt", numbered(12)),
    ]
}

pub async fn walks() -> anyhow::Result<Vec<Value>> {
    let mut rows = vec![];
    for number in 0..WALKS + SPLIT_WALKS { rows.push(walk(number).await?) }
    Ok(rows)
}

fn theme() -> Theme {
    let mut theme = Theme::default();
    theme.style.fg = Some(Color::Rgb { r: 200, g: 201, b: 202 });
    theme.style.bg = Some(Color::Rgb { r: 20, g: 24, b: 32 });
    theme.gutter_style.fg = Some(Color::Rgb { r: 90, g: 91, b: 92 });
    theme.ui_style.popup_title.fg = Some(Color::Rgb { r: 250, g: 180, b: 40 });
    theme
}

async fn walk(number: usize) -> anyhow::Result<Value> {
    let random = &mut Random(31_000 + number as u64);
    let (width, height): (usize, usize) = pick(random, &[(100, 24), (100, 24), (80, 14), (64, 10), (60, 8), (44, 24), (160, 30)]);
    let side = pick(random, &["left", "right", "bottom"]);
    let panel = if side == "bottom" { pick(random, &[4, 7]) } else { pick(random, &[20, 30, 42]) };
    let mut config = Config::default();
    config.lsp.enabled = false;
    config.clipboard.enabled = false;
    config.agent.follow_tool_calls = true;
    let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
    let buffers = files().into_iter().map(|(name, text)| Buffer::new(Some(format!("/work/{name}")), text)).collect();
    let mut editor = Editor::with_size(lsp, width, height, config, theme(), buffers)?;
    editor.test_disable_terminal_output();
    editor.test_create_text_panel(PANEL, plugin::PanelConfig {
        title: Some("Agent".into()),
        side: serde_json::from_value(json!(side))?,
        width: panel,
        composer: Some(plugin::TextPanelComposerConfig { placeholder: String::new(), rows: 3 }),
        ..Default::default()
    });
    editor.test_focus_text_panel_composer(PANEL);
    let mut row = vec![json!([width, height]), json!(side), json!(panel)];
    let mut before = vec![];
    let start = Instant::now();
    let mut last = Value::Null;
    let (first, end) = if number < WALKS { (vec![], vec![]) } else { (splits(random), questions(random)) };
    for at in 0..first.len() + STEPS + end.len() {
        // Mostly brings a preview back that the step before has hidden.
        let step = match last[0].as_str() {
            _ if at < first.len() => first[at].clone(),
            _ if at >= first.len() + STEPS => end[at - first.len() - STEPS].clone(),
            None => shown(random),
            Some("type") if random.below(4) > 0 => shown(random),
            Some("focus editor") if random.below(4) > 0 => json!(["focus panel"]),
            Some("key") if last[1] == "f" && random.below(4) > 0 => last.clone(),
            _ => next_step(random, width, height),
        };
        let answer = take(&mut editor, &step, start).await?;
        let mut frame = RenderBuffer::new(width, height, &crate::theme::Style::default());
        editor.render(&mut frame)?;
        let screen: Vec<_> = frame.cells.chunks(width).map(drawn_row).collect();
        let changed: Vec<_> = screen.iter().enumerate()
            .map(|(y, now)| if before.get(y) == Some(now) { Value::Null } else { now.clone() })
            .collect();
        row.push(json!([step, answer, changed]));
        before = screen;
        last = step;
    }
    Ok(json!(row))
}

fn drawn_row(cells: &[crate::ui::render_buffer::Cell]) -> Value {
    let text: String = cells.iter().map(|cell| cell.text.as_str()).collect();
    let mut row = vec![json!(text)];
    let mut last = None;
    for (x, cell) in cells.iter().enumerate() {
        let color = |color: &Option<Color>| color.as_ref().map(|color| color.to_string());
        let look = (color(&cell.style.fg), color(&cell.style.bg), cell.style.bold);
        if last.as_ref() != Some(&look) { row.push(json!([x, look.0, look.1, look.2])) }
        last = Some(look);
    }
    json!(row)
}

fn shown(random: &mut Random) -> Value {
    let file = random.below(files().len());
    let count = files()[file].1.lines().count();
    let mut lines = vec![];
    for _ in 0..random.below(4) + 1 {
        let first = random.below(count + 1);
        lines.push(json!([first, first + random.below(4)]));
    }
    lines.sort_by_key(|line| line[0].as_u64());
    let anchor = lines[0][0].as_u64().unwrap().min(count.saturating_sub(1) as u64);
    json!(["edit", file, {"created": random.below(3) == 0, "saved": random.below(3) > 0, "lines": lines, "anchor": anchor,
        "added": random.below(300), "removed": random.below(12)}, random.below(5) == 0])
}

fn splits(random: &mut Random) -> Vec<Value> {
    (0..random.below(3) + 1).map(|_| json!([pick(random, &["split", "split", "split below"])])).collect()
}

/// The second question finds the first one in its way.
fn questions(random: &mut Random) -> Vec<Value> {
    vec![json!(["focus panel"]), shown(random), json!(["key", "q"]), json!(["key", "q"]), json!(["message"])]
}

fn next_step(random: &mut Random, width: usize, height: usize) -> Value {
    match random.below(24) {
        0..=2 => shown(random),
        3..=5 => json!(["age", pick(random, &[0, 54, 110, 170, 230, 300, 400, 450, 1100, 1200]), random.below(2) == 0]),
        6..=10 => json!(["key", pick(random, &["j", "k", "j", "k", "q", "x"])]),
        11 => json!(["key", "f"]),
        12..=20 => {
            let kind = pick(random, &["click", "click", "click", "up", "up", "down", "down", "right", "release"]);
            json!(["mouse", kind, random.below(width), random.below(height)])
        }
        21 => json!(["type", random.below(files().len())]),
        22 => json!([pick(random, &["focus editor", "focus panel"])]),
        _ => json!([pick(random, &["split", "go to 20", "only"])]),
    }
}

async fn take(editor: &mut Editor, step: &Value, start: Instant) -> anyhow::Result<Value> {
    let number = |value: &Value| value.as_u64().unwrap() as usize;
    match step[0].as_str().unwrap() {
        "edit" => {
            let (buffer, told) = (&editor.buffer_manager[number(&step[1])], &step[2]);
            let target = agent_follow::Target {
                id: buffer.id(), revision: buffer.revision(), name: files()[number(&step[1])].0.into(),
                created: told["created"] == true, saved: told["saved"] == true,
                lines: told["lines"].as_array().unwrap().iter().map(|line| number(&line[0])..number(&line[1])).collect(),
                anchor: number(&told["anchor"]), added: number(&told["added"]), removed: number(&told["removed"]),
            };
            editor.agent_follow.record(target, start, step[3] == true);
        }
        "age" => {
            let now = start + Duration::from_millis(step[1].as_u64().unwrap());
            return Ok(json!(editor.agent_follow.poll(now, step[2] == true)));
        }
        "key" => {
            let key = KeyCode::Char(step[1].as_str().unwrap().chars().next().unwrap());
            return Ok(json!(editor.handle_follow_key(key)));
        }
        "mouse" => {
            let kind = match step[1].as_str().unwrap() {
                "click" => MouseEventKind::Down(MouseButton::Left),
                "right" => MouseEventKind::Down(MouseButton::Right),
                "up" => MouseEventKind::ScrollUp,
                "down" => MouseEventKind::ScrollDown,
                _ => MouseEventKind::Up(MouseButton::Left),
            };
            let event = MouseEvent { kind, column: number(&step[2]) as u16, row: number(&step[3]) as u16, modifiers: KeyModifiers::NONE };
            // The action itself isn't run, so that the next steps still have a preview.
            return Ok(match editor.handle_preview_mouse(&event) {
                None => Value::Null,
                Some(KeyAction::Single(Action::Refresh)) => json!("refresh"),
                Some(KeyAction::Single(Action::OpenLocation(place, _))) => json!([place.path, place.line, place.column]),
                Some(other) => anyhow::bail!("unexpected action {other:?}"),
            });
        }
        "type" => {
            let at = crate::undo::TextRange::insertion(crate::undo::TextPosition::new(0, 0));
            editor.buffer_manager[number(&step[1])].replace_range_raw(at, "typed ");
        }
        "focus editor" => editor.panel_manager.focus_editor(),
        "focus panel" => { editor.test_focus_text_panel_composer(PANEL); }
        "split" => editor.test_execute_production_action(Action::SplitVertical).await?,
        "split below" => editor.test_execute_production_action(Action::SplitHorizontal).await?,
        "message" => return Ok(json!(editor.last_error)),
        "only" => editor.test_execute_production_action(Action::OnlyWindow).await?,
        "go to 20" => editor.test_execute_production_action(Action::GoToLine(20)).await?,
        other => anyhow::bail!("unknown step {other}"),
    }
    Ok(Value::Null)
}
