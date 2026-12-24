//! Random walks through a plugin's full-screen workspace, such as the git status with its diff.
//!
//! Each line is one walk. A step has the action or click, the event that the plugin gets for it, and what changed on the screen.
use serde_json::{json, Value};

use super::screens::Screens;
use crate::{
    config::PickerIconsConfig,
    plugin::{WorkspaceConfig, WorkspaceManager, WorkspaceModel},
    recorder::Random,
    theme::Theme,
    ui::render_buffer::RenderBuffer,
};

const WALKS: u64 = 48;
const STEPS: usize = 50;
const ACTIONS: &[&str] = &[
    "up", "down", "down", "down", "half_page_up", "half_page_down", "page_up", "page_down", "first", "last", "g", "[", "]", "h", "h", "l", "0", "$", "W", "H", "M", "v", "ctrl_w", "ctrl_w", "w", "z", "o",
    "<", ">", "p", "c", "toggle", "toggle", "back_toggle", "activate", "escape", "/", "C", "?", "F1", "s", "u", "enter", "filter_text:a", "filter_text:世", "filter_accept", "filter_cancel", "filter_backspace",
    "focus_rows", "focus_detail", "focus_detail", "toggle_rows", "narrow_rows", "widen_rows", "visual", "previous_hunk", "next_hunk", "horizontal_start", "horizontal_end", "toggle_wrap", "toggle_metadata",
];
const CODE: [&str; 9] = [
    "fn main() {", "    let answer = 41;", "    let answer = 42; // 世界 changed", "}", "", "\tindented with a tab", "a line that is much longer than the pane and has to be wrapped or cut somewhere in the middle of it",
    "e\u{301}x 👨‍👩‍👧", "    let other = answer + 1;",
];

pub fn answers() -> anyhow::Result<Vec<Value>> {
    let themes = [Theme::default(), crate::theme::recorder::bundled_theme("mocha.json")?];
    std::thread::scope(|scope| {
        let walks: Vec<_> = (0..WALKS).map(|seed| scope.spawn({
            let theme = &themes[seed as usize % 2];
            move || walk(seed, theme)
        })).collect();
        walks.into_iter().map(|walk| walk.join().unwrap_or_else(|_| Err(anyhow::anyhow!("a walk ended early")))).collect()
    })
}

fn walk(seed: u64, theme: &Theme) -> anyhow::Result<Value> {
    let random = &mut Random(seed * 15_485_863 + 1);
    let (width, height) = [(120, 30), (100, 24), (80, 24), (60, 14), (40, 10), (160, 20)][random.below(6)];
    let icons = PickerIconsConfig::default();
    let mut manager = WorkspaceManager::default();
    let mut screens = Screens::default();
    let mut steps = Vec::new();
    for number in 0..STEPS {
        // A workspace that's gone or hidden comes back soon.
        let next = match (manager.is_active(), manager.is_suspended()) {
            _ if number < 2 => number,
            (false, true) if random.below(3) != 0 => 24,
            (false, _) if random.below(3) != 0 => 0,
            _ => random.below(24),
        };
        let mut done = match next {
            24 => json!({"do": "resume", "answer": manager.resume()}),
            0 if number == 0 || !manager.is_active() || random.below(3) == 0 => {
                let config = json!({"title": (["Git", "A title 世界"][random.below(2)]), "detail_ratio": ([55, 30, 90, 0][random.below(4)]), "min_two_pane_width": ([100, 60][random.below(2)]),
                    "min_stacked_height": ([16, 8][random.below(2)]), "detail_wrap": random.below(2) == 0, "detail_diff_highlights": (["lines", "smart_words"][random.below(2)])});
                manager.open("git".into(), serde_json::from_value::<WorkspaceConfig>(config.clone())?);
                json!({"do": "open", "with": config})
            }
            0..=3 => {
                let model = model(random);
                json!({"do": "update", "with": model, "answer": manager.update("git", serde_json::from_value::<WorkspaceModel>(model.clone())?, theme)})
            }
            4 => match random.below(8) {
                0 => json!({"do": "close", "answer": manager.close("git")}),
                1 => { manager.suspend(); json!({"do": "suspend"}) }
                2 | 3 => { manager.suspend(); json!({"do": "suspend"}) }
                4 => { manager.toggle_zoom(); json!({"do": "zoom"}) }
                5 => { manager.update_theme(theme); json!({"do": "theme"}) }
                6 => json!({"do": "update_other", "answer": manager.update("other", WorkspaceModel::default(), theme)}),
                _ => json!({"do": "close_other", "answer": manager.close("other")}),
            },
            5..=8 => {
                let action = ["mouse_click", "mouse_click", "mouse_click", "mouse_up", "mouse_down", "mouse_left", "mouse_right", "mouse_drag", "mouse_release"][random.below(9)];
                let (x, y) = (random.below(width), random.below(height));
                json!({"do": "mouse", "action": action, "at": [x, y], "answer": manager.handle_mouse(action, x, y, height, width)})
            }
            _ => {
                let actions: Vec<&str> = (0..1 + random.below(4)).map(|_| ACTIONS[random.below(ACTIONS.len())]).collect();
                let answers: Vec<Value> = actions.iter().map(|action| json!(manager.handle_action(action.to_string(), height, width))).collect();
                json!({"do": "actions", "actions": actions, "answer": answers})
            }
        };
        let mut buffer = RenderBuffer::new(width, height, &theme.style);
        manager.render(&mut buffer, theme, icons);
        done["rows"] = screens.changed(buffer);
        let (context, actions) = manager.shortcut_actions();
        done["now"] = json!([manager.is_active(), manager.is_suspended(), manager.is_filtering(), manager.accepts_command_mode(), context, actions.iter().map(|action| &action.id).collect::<Vec<_>>()]);
        steps.push(done);
    }
    Ok(json!({"size": [width, height], "theme": (["default", "mocha"][seed as usize % 2]), "steps": steps, "styles": screens.styles()}))
}

fn model(random: &mut Random) -> Value {
    let segments = |random: &mut Random| -> Vec<Value> {
        (0..random.below(3)).map(|at| json!({"text": (["main", " 世界 ", "a long piece of a header "][(at + random.below(3)) % 3]), "semantic": ([json!(null), json!({"foreground": ["editorGutter.addedBackground"], "bold": true})][random.below(2)])})).collect()
    };
    let mut rows = Vec::new();
    for section in 0..random.below(4) {
        rows.push(json!({"id": format!("section:{section}"), "selectable": random.below(3) != 0, "segments": [{"text": format!("Section {section}")}]}));
        for at in 0..random.below(9) {
            rows.push(json!({"id": format!("file:{section}:{at}"), "selectable": random.below(8) != 0, "depth": random.below(3), "path": ([json!(null), json!("src/main.rs")][random.below(2)]),
                "segments": [{"text": (["alpha.rs", "世界.md", "a/very/long/path/to/some/file/that/does/not/fit.txt"][random.below(3)])}], "right_segments": ([json!([]), json!([{"text": "+3"}])][random.below(2)]), "data": {"n": at}}));
        }
    }
    let actions = [json!([]), json!([
        {"hint": {"id": "stage", "key": "s", "label": "Stage", "modes": ["normal"]}, "focus": "rows", "sections": ["section:0"], "selection": "item"},
        {"hint": {"id": "unstage", "key": "u", "label": "Unstage hunk", "compact_label": "Un"}, "focus": "detail", "hunk_only": true},
        {"hint": {"id": "discard", "key": "x", "label": "Discard", "priority": "secondary"}, "change_only": true, "selection": "range"},
        {"hint": {"id": "activate", "key": "enter", "label": "Open", "priority": "essential"}}
    ])][random.below(2)].clone();
    let mut model = json!({"header": segments(random), "rows": rows, "footer": segments(random), "actions": actions, "status": (["", "Working"][random.below(2)]), "detail_title": (["", "main.rs"][random.below(2)]), "paired_columns": random.below(2) == 0});
    if random.below(5) == 0 {
        model["detail"] = (0..random.below(6)).map(|_| json!(segments(random))).collect();
    } else {
        model["detail_document"] = document(random);
    }
    model
}

/// A diff with file headers, hunks, and lines that were removed, added or both.
fn document(random: &mut Random) -> Value {
    let (mut old, mut new) = (1, 1);
    let mut lines = vec![json!({"id": "meta", "text": "index 1234..5678", "kind": "meta"})];
    for hunk in 0..random.below(5) {
        let hunk = format!("h{hunk}");
        lines.push(json!({"id": hunk, "text": format!("@@ -{old} +{new} @@"), "kind": "hunk", "hunk_id": hunk}));
        for at in 0..random.below(10) {
            let kind = ["context", "removed", "added", "removed", "added", "context"][random.below(6)];
            let mut line = json!({"id": format!("{hunk}:{at}"), "text": CODE[random.below(9)], "kind": kind, "hunk_id": hunk, "data": {"at": at}});
            if kind != "added" { line["old_line"] = json!(old); old += 1; }
            if kind != "removed" { line["new_line"] = json!(new); new += 1; }
            lines.push(line);
        }
        if lines.len() % 3 == 0 {
            lines.push(json!({"id": format!("{hunk}:end"), "text": r"\ No newline at end of file", "kind": "meta", "hunk_id": hunk}));
        }
    }
    json!({"path": (["src/main.rs", "notes.txt", ""][random.below(3)]), "lines": lines, "added": 3, "removed": 2, "total_lines": lines.len(), "truncated": random.below(4) == 0})
}
