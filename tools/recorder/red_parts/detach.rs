//! What a terminal that's attached to a detached red draws and sends, for `red/detach/fixtures/attached.jsonl`.
//! `main_attach.rs` has these functions, cut out of red's `main.rs` by `record-parts`.
//!
//! `["paint", [[how, delta, height], …], [bytes, …]]`: frames in a row, all with the same kept rows. `how` is `all`, `changed` or
//! `resize`. `["failed", 0, bytes]`: a frame whose painting fails. `["key", key, event]`: the event is null if nothing gets sent.
//! `["leaves", key, answer]`: whether the key detaches.
use std::path::Path;

use serde_json::{json, Value};

use super::{lines, main_attach::*, Random};
use crate::session_ipc::{LinePatch, RenderDelta};

const TEXTS: [&str; 14] = ["", " ", "let x", "a  ", "   ", " b", "世界", "👩‍👩‍👧 ", "e\u{301}é", "\t|", "\u{1}", "trailing\u{a0} ", "🇫🇷", "~~~~~~~~~~~~~~~~~~~~"];
const SHAPES: [&str; 7] = ["default", "blinking_block", "steady_block", "blinking_underscore", "steady_underscore", "blinking_bar", "steady_bar"];

pub fn run(root: &Path) -> anyhow::Result<()> {
    let mut asked = Vec::new();
    let random = &mut Random(29);
    for _ in 0..150 {
        let (mut rows, mut last_revision, mut steps, mut answers) = (Vec::new(), 0, Vec::new(), Vec::new());
        for number in 0..1 + random.below(6) {
            let delta = delta(random)?;
            let how = if number == 0 { "all" } else { ["all", "changed", "changed", "resize"][random.below(4)] };
            let height = random.below(8) as u16;
            let mut bytes = Vec::new();
            match how {
                "all" => {
                    paint_detached_delta(&mut bytes, &mut rows, &delta)?;
                    last_revision = delta.revision;
                }
                "changed" => paint_detached_if_changed(&mut bytes, &mut rows, &delta, &mut last_revision)?,
                _ => {
                    paint_detached_resize(&mut bytes, &mut rows, &delta, height)?;
                    last_revision = delta.revision;
                }
            }
            steps.push(json!([how, delta, height]));
            answers.push(String::from_utf8(bytes)?);
        }
        asked.push(json!(["paint", steps, answers]));
    }
    let mut bytes = Vec::new();
    let failed = detached_frame(&mut bytes, |_| anyhow::bail!("no"));
    anyhow::ensure!(failed.is_err());
    asked.push(json!(["failed", 0, String::from_utf8(bytes)?]));

    let codes = ["Backspace", "Enter", "Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Tab", "BackTab", "Delete", "Insert", "Null", "Esc", "CapsLock", "Menu", "KeypadBegin"]
        .map(|name| json!(name)).into_iter().chain(["a", "A", "\\", "4", "é", "\u{0}", "世"].map(|c| json!({"Char": c}))).chain([0, 1, 12, 255].map(|n| json!({"F": n})))
        .chain([json!({"Media": "Play"}), json!({"Modifier": "LeftShift"})]);
    for code in codes {
        for modifiers in ["", "SHIFT", "CONTROL", "ALT", "SUPER", "SHIFT | CONTROL | ALT | SUPER"] {
            for kind in ["Press", "Repeat", "Release"] {
                let key = json!({"code": code, "modifiers": modifiers, "kind": kind, "state": ""});
                let event: crossterm::event::KeyEvent = serde_json::from_value(key.clone())?;
                asked.push(json!(["key", key, detached_key_input(event)]));
                asked.push(json!(["leaves", key, is_detach_key(&event)]));
            }
        }
    }
    let folder = root.join("red/detach/fixtures");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("attached.jsonl"), lines(asked)).map_err(Into::into)
}

fn delta(random: &mut Random) -> anyhow::Result<RenderDelta> {
    let mut lines: Vec<LinePatch> = Vec::new();
    for _ in 0..random.below(4) {
        let spans: Vec<Value> = (0..random.below(5)).map(|_| json!({"text": text(random), "style": style(random)})).collect();
        lines.push(serde_json::from_value(json!({"row": random.below(9), "text": text(random), "spans": spans}))?);
    }
    let position = [random.below(120), random.below(40)];
    let state = match random.below(4) {
        0 => Value::Null,
        1 => json!({"position": null, "shape": SHAPES[random.below(7)], "color": null}),
        _ => json!({"position": position, "shape": SHAPES[random.below(7)], "color": color(random)}),
    };
    Ok(serde_json::from_value(json!({"revision": random.below(3), "lines": lines, "cursor": position, "cursor_state": state}))?)
}

fn text(random: &mut Random) -> &'static str {
    TEXTS[random.below(TEXTS.len())]
}

fn style(random: &mut Random) -> Value {
    let on = random.below(12);
    json!({"fg": color(random), "bg": color(random), "bold": on & 1 == 1, "italic": on & 2 == 2, "underline": on & 4 == 4})
}

/// Only a few, so that neighbors often share one.
fn color(random: &mut Random) -> Value {
    match random.below(4) {
        0 | 1 => Value::Null,
        2 => json!({"Rgb": {"r": 1, "g": 20, "b": 255}}),
        _ => json!({"Rgba": {"r": 1, "g": 20, "b": 255, "a": random.below(2) * 100}}),
    }
}
