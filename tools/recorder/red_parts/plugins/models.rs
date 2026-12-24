//! Random walks through what plugins draw into the text: decorations, signs, overlays and window bars.
//!
//! Each line is one walk. A step is what was done, with the arguments a plugin would send, and what can be seen afterwards.
use serde_json::{json, Value};

use super::printed;
use crate::{
    plugin::{overlay::PluginOverlay, Decoration, DecorationManager, GutterSign, GutterSignManager, OverlayConfig, OverlayManager, WindowBarConfig, WindowBarManager, WindowBarSegment},
    recorder::{ui::screen, Random},
    theme::{Style, Theme},
    ui::render_buffer::RenderBuffer,
    window::Point,
    window_types::WindowId,
};

const WALKS: u64 = 25;
const STEPS: usize = 30;
const TEXTS: [&str; 10] = ["", "a", "main.rs", "世界 wide", "e\u{301}x", "👨‍👩‍👧 family", "tab\tin", "🇧🇷🇦🇷", "a longer line of text that does not fit", " "];
const NAMES: [&str; 4] = ["one", "two", "three", "four"];

pub fn answers() -> anyhow::Result<Vec<Value>> {
    let mut all = Vec::new();
    for seed in 0..WALKS {
        all.push(json!({"of": "decorations", "steps": decorations(&mut Random(seed + 1))?}));
        all.push(json!({"of": "signs", "steps": signs(&mut Random(seed + 1))?}));
        all.push(json!({"of": "overlays", "steps": overlays(seed)?}));
        all.push(json!({"of": "bars", "steps": bars(&mut Random(seed + 1))?}));
    }
    Ok(all)
}

fn style(random: &mut Random) -> Value {
    let color = |random: &mut Random| match random.below(3) {
        0 => Value::Null,
        1 => json!({"Rgb": {"r": random.below(256), "g": 2, "b": 3}}),
        _ => json!({"Rgba": {"r": 1, "g": random.below(256), "b": 3, "a": 128}}),
    };
    json!({"fg": color(random), "bg": color(random), "bold": random.below(2) == 0, "italic": random.below(4) == 0, "underline": random.below(4) == 0})
}

fn told<T: std::fmt::Debug>(value: &T) -> Value {
    printed::to_json(&format!("{value:?}"))
}

fn sorted(buffers: std::collections::HashSet<usize>) -> Vec<usize> {
    let mut buffers: Vec<_> = buffers.into_iter().collect();
    buffers.sort();
    buffers
}

fn decorations(random: &mut Random) -> anyhow::Result<Vec<Value>> {
    let mut manager = DecorationManager::default();
    let mut steps = Vec::new();
    let mut last = json!([]);
    for _ in 0..STEPS {
        let name = NAMES[random.below(3)];
        let step = if random.below(4) == 0 {
            json!({"clear": name, "changed": manager.clear(name)})
        } else {
            // Now and then the same ones again, which changes nothing.
            if random.below(5) != 0 {
                last = (0..random.below(5)).map(|_| {
                    let buffer = if random.below(6) == 0 { Value::Null } else { json!(random.below(2)) };
                    json!({"buffer_index": buffer, "anchor": (["column", "eol", "right_align"][random.below(3)]), "line": random.below(3), "column": random.below(4),
                        "text": TEXTS[random.below(TEXTS.len())], "priority": random.below(4) as i64 - 1})
                }).collect();
            }
            let decorations: Vec<Decoration> = serde_json::from_value(last.clone())?;
            json!({"set": name, "with": last, "changed": manager.set(name.into(), decorations)})
        };
        let seen: Vec<Value> = (0..2).flat_map(|buffer| (0..3).map(move |line| (buffer, line)))
            .map(|(buffer, line)| manager.decorations_for_line(buffer, line).map(told).collect()).collect();
        let buffers: Vec<_> = NAMES.iter().map(|name| sorted(manager.buffers_for_namespace(name))).collect();
        steps.push(json!({"step": step, "lines": seen, "buffers": buffers}));
    }
    Ok(steps)
}

fn signs(random: &mut Random) -> anyhow::Result<Vec<Value>> {
    let mut manager = GutterSignManager::default();
    let mut steps = Vec::new();
    let mut last = json!([]);
    for _ in 0..STEPS {
        let name = NAMES[random.below(3)];
        let step = if random.below(4) == 0 {
            json!({"clear": name, "changed": manager.clear(name)})
        } else {
            if random.below(5) != 0 {
                last = (0..random.below(5)).map(|_| {
                    let text = ["+", "世", "", "abc", "\n", "e\u{301}", "🇧🇷", "\u{200b}"][random.below(8)];
                    json!({"buffer_index": random.below(2), "line": random.below(3), "text": text, "priority": random.below(3)})
                }).collect();
            }
            let signs: Vec<GutterSign> = serde_json::from_value(last.clone())?;
            let valid: Vec<Value> = signs.iter().map(|sign| sign.validate().map_or_else(|error| json!(error.to_string()), |()| json!(true))).collect();
            json!({"set": name, "with": last, "valid": valid, "changed": manager.set(name.into(), signs)})
        };
        let seen: Vec<Value> = (0..2).flat_map(|buffer| (0..3).map(move |line| (buffer, line)))
            .map(|(buffer, line)| told(&manager.visible_sign(buffer, line))).collect();
        let buffers: Vec<_> = NAMES.iter().map(|name| sorted(manager.buffers_for_namespace(name))).collect();
        steps.push(json!({"step": step, "lines": seen, "buffers": buffers}));
    }
    Ok(steps)
}

/// A spinner's first picture lasts for 80 ms. A walk that took longer starts again, so the answer doesn't depend on the clock.
fn overlays(seed: u64) -> anyhow::Result<Vec<Value>> {
    loop {
        let began = std::time::Instant::now();
        let steps = overlay_walk(&mut Random(seed + 1))?;
        if began.elapsed().as_millis() < 80 {
            return Ok(steps);
        }
    }
}

fn overlay_walk(random: &mut Random) -> anyhow::Result<Vec<Value>> {
    let mut manager = OverlayManager::new();
    let mut steps = Vec::new();
    let sizes = |overlay: &PluginOverlay| json!([overlay.width, overlay.height, overlay.position.map(|at| [at.x, at.y]), overlay.is_dirty()]);
    for _ in 0..STEPS / 2 {
        let name = NAMES[random.below(3)];
        let mut step = match random.below(6) {
            0 | 1 => {
                let config = json!({"align": (["top", "bottom", "avoid_cursor"][random.below(3)]), "x_padding": random.below(4), "y_padding": random.below(3), "relative": "editor",
                    "max_width": ([0, 0, 5, 12][random.below(4)]), "overflow": (["truncate_left", "truncate_right"][random.below(2)]), "truncate_marker": (["…", "", "..", "世"][random.below(4)])});
                manager.create_overlay(name.into(), serde_json::from_value::<OverlayConfig>(config.clone())?);
                json!({"create": name, "with": config})
            }
            2 | 3 => {
                let rows: Vec<Value> = (0..random.below(4)).map(|_| json!([TEXTS[random.below(TEXTS.len())], style(random)])).collect();
                let lines: Vec<(String, Style)> = serde_json::from_value(json!(rows))?;
                json!({"update": name, "with": rows, "changed": manager.get_overlay_mut(name).map(|overlay| overlay.update_content(lines))})
            }
            4 => {
                let busy = random.below(3) != 0;
                json!({"busy": name, "with": busy, "changed": manager.get_overlay_mut(name).map(|overlay| overlay.set_busy(busy))})
            }
            _ => json!({"remove": name, "changed": manager.remove_overlay(name).is_some()}),
        };
        let (width, height) = ([24, 40, 3, 10][random.below(4)], [8, 3, 1, 12][random.below(4)]);
        let cursor = (random.below(4) != 0).then(|| Point::new(random.below(width), random.below(height)));
        let dirty = manager.has_dirty_overlays();
        manager.update_positions(width, height, cursor);
        step["screen"] = json!({"size": [width, height], "cursor": cursor.map(|at| [at.x, at.y]), "dirty": [dirty, manager.has_dirty_overlays()],
            "content": manager.has_visible_content(), "empty": manager.is_empty()});
        step["overlays"] = NAMES[..3].iter().map(|name| manager.get_overlay_mut(name).map_or(Value::Null, |overlay| sizes(overlay))).collect();
        let mut buffer = RenderBuffer::new(width, height, &Style::default());
        manager.render_all(&mut buffer);
        step["drawn"] = screen(&buffer);
        steps.push(step);
    }
    Ok(steps)
}

fn bars(random: &mut Random) -> anyhow::Result<Vec<Value>> {
    let mut manager = WindowBarManager::default();
    let theme = Theme::default();
    let mut steps = Vec::new();
    for _ in 0..STEPS {
        let name = NAMES[random.below(4)];
        let window = random.below(3) as u64;
        let step = match random.below(8) {
            0..=2 => {
                let config = json!({"priority": random.below(3), "overflow": (["truncate_left", "truncate_right"][random.below(2)]), "truncate_marker": (["…", "", "..", "世"][random.below(4)]),
                    "style": {"semantic": ([json!(null), json!("editor.background"), json!({"foreground": ["a"], "bold": true})][random.below(3)]), "style": style(random)}});
                json!({"create": name, "with": config, "changed": manager.create_bar(name.into(), serde_json::from_value::<WindowBarConfig>(config.clone())?)})
            }
            3..=5 => {
                let segments: Vec<Value> = (0..random.below(5)).map(|at| json!({"id": ([json!(null), json!(format!("s{at}"))][random.below(2)]), "text": TEXTS[random.below(TEXTS.len())],
                    "style": {"style": ([json!(null), style(random)][random.below(2)])}, "action": ([json!(null), json!("open")][random.below(2)])})).collect();
                let made: Vec<WindowBarSegment> = serde_json::from_value(json!(segments))?;
                json!({"update": name, "window": window, "with": segments, "changed": manager.update_bar(name, WindowId(window), made)})
            }
            6 => match random.below(2) {
                0 => json!({"clear": name, "window": window, "changed": manager.clear_window(name, WindowId(window))}),
                _ => json!({"close_window": window, "changed": manager.close_window(WindowId(window))}),
            },
            _ => json!({"close": name, "changed": manager.close_bar(name)}),
        };
        let width = [0, 1, 5, 12, 30, 80][random.below(6)];
        let seen: Vec<Value> = (0..3).map(|window| json!([manager.reserved_top_height(WindowId(window)), told(&manager.render(WindowId(window), width)),
            told(&manager.render_resolved(WindowId(window), width, &theme))])).collect();
        steps.push(json!({"step": step, "width": width, "windows": seen}));
    }
    Ok(steps)
}
