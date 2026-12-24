//! Random walks through red's side panels: trees and lists, conversations with a composer, the session picker, zoom and restored layouts.
//!
//! Each line is one walk. A step has a name and its arguments, what the manager answered, and what changed on the screen:
//! the changed rows, as `screens.rs` writes them.
//! Clicks and drags go to every place of the screen, so drawing and clicking have to agree (improvement 24).
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use serde_json::{json, Value};

use super::{printed, screens::Screens};
use crate::{
    highlighter::Highlighter,
    plugin::{
        panel::{PanelPresentation, TextPanelReuseOutcome},
        PanelConfig, PanelManager, PanelManagerSnapshot, PanelRow, PanelSide, TextPanelBlock, TextPanelContextOptions, TextPanelHeaderAction, TextPanelHeaderDetail,
        TextPanelPreview, TextPanelStatus, TreePanelModel, TreePanelSpec,
    },
    plugin_contract::{TextPanelDraftRevision, TextPanelTurnPart},
    recorder::Random,
    theme::Theme,
    ui::render_buffer::RenderBuffer,
};

const WALKS: u64 = 96;
const STEPS: usize = 60;
const IDS: [&str; 4] = ["tree", "chat", "list", "log"];
const SIDES: [PanelSide; 4] = [PanelSide::Left, PanelSide::Right, PanelSide::Top, PanelSide::Bottom];
const TEXTS: [&str; 12] = [
    "", "Hello there", "One\n\nTwo words and more that wrap around the edge of the pane", "# Title\n\n- a [link](src/main.rs:3) here\n- `code` and **bold**", "世界 wide 世界 wide 世界",
    "```rust\nfn main() {\n    let a = 1;\n}\n```\nafter", "see https://example.com/a?b=c now", "| a | b |\n|---|---|\n| 1 | 2 |", "tab\tin it\r\nnext", "e\u{301}x 👨‍👩‍👧 family", "a_very_long_word_without_any_space_in_it_at_all_that_must_break", "last line\n",
];
/// What gets typed. Most keys mean something in a transcript, a composer or a list.
const KEYS: [&str; 62] = [
    "h", "j", "k", "l", "w", "b", "e", "0", "$", "^", "g", "G", "{", "}", "H", "M", "L", "v", "V", "y", "f", "t", "F", "T", ";", ",", "/", "?", "n", "N", "[", "]", "p", "m", "i", "a", "x", "d",
    "u", "o", " ", "世", "Enter", "Esc", "Backspace", "Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Tab", "Delete", "C-b", "C-f", "C-u", "C-d", "C-r", "C-n", "S-Enter",
];

pub fn answers() -> anyhow::Result<Vec<Value>> {
    let themes = [Theme::default(), crate::theme::recorder::bundled_theme("mocha.json")?];
    let count = std::thread::available_parallelism().map_or(4, |count| count.get() / 2).max(1);
    let next = std::sync::atomic::AtomicU64::new(0);
    let all = std::sync::Mutex::new(vec![Value::Null; WALKS as usize]);
    std::thread::scope(|scope| {
        for _ in 0..count {
            scope.spawn(|| loop {
                let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if seed >= WALKS {
                    break;
                }
                let walk = Walk::new(seed, &themes[seed as usize % 2]).run();
                all.lock().unwrap()[seed as usize] = walk;
            });
        }
    });
    let mut all = all.into_inner().unwrap();
    anyhow::ensure!(all.iter().all(Value::is_object), "a walk ended early");
    all.push(json!({"busy": busy(&themes[0])?}));
    Ok(all)
}

struct Walk<'a> {
    random: Random,
    theme: &'a Theme,
    /// Colors code blocks in a third of the walks.
    highlighter: Option<Highlighter>,
    panels: PanelManager,
    width: usize,
    height: usize,
    screens: Screens,
    /// Facts about the panels after the last step. They're only written down when they change.
    facts: Value,
    /// Something from an earlier step that a later one may bring back.
    saved: Option<PanelManagerSnapshot>,
    drafts: Vec<TextPanelDraftRevision>,
    presentation_hidden: bool,
}

impl<'a> Walk<'a> {
    fn new(seed: u64, theme: &'a Theme) -> Self {
        let mut random = Random(seed * 104_729 + 1);
        let (width, height) = [(80, 24), (120, 30), (40, 12), (60, 16), (30, 8), (100, 10)][random.below(6)];
        let highlighter = (seed % 3 == 0).then(|| Highlighter::new(theme).expect("a highlighter"));
        Self { random, theme, highlighter, panels: PanelManager::default(), width, height, screens: Screens::default(), facts: Value::Null, saved: None, drafts: Vec::new(), presentation_hidden: false }
    }

    fn run(mut self) -> Value {
        let mut steps = Vec::new();
        let size = [self.width, self.height];
        for id in IDS {
            if self.random.below(4) != 0 {
                let done = self.create(id);
                steps.push(self.seen(done));
                let done = self.fill(id);
                steps.push(self.seen(done));
            }
        }
        let done = self.focus(IDS[1]);
        steps.push(self.seen(done));
        for _ in 0..STEPS {
            let done = self.step();
            steps.push(self.seen(done));
        }
        json!({"size": size, "theme": if self.theme.name == Theme::default().name { "default" } else { "mocha" }, "colored": self.highlighter.is_some(), "steps": steps, "styles": self.screens.styles()})
    }

    fn content_height(&self) -> usize {
        self.height.saturating_sub(2)
    }

    fn seen(&mut self, mut done: Value) -> Value {
        let mut buffer = RenderBuffer::new(self.width, self.height, &self.theme.style);
        self.panels.render(&mut buffer, self.theme);
        done["rows"] = self.screens.changed(buffer);
        let manager = &self.panels;
        let facts = json!({
            "focused": manager.focused_panel_id(), "cursor": manager.focused_text_panel_cursor_position(self.width, self.height),
            "mode": manager.focused_text_panel_cursor_mode().map(|mode| format!("{mode:?}")), "context": manager.shortcut_context(),
            "actions": manager.surface_actions().iter().map(|action| json!([action.id, action.key, action.label])).collect::<Vec<_>>(),
            "reserved": [manager.reserved_left_width(self.width), manager.reserved_right_width(self.width), manager.reserved_top_height(), manager.reserved_bottom_height()],
            "input": manager.focused_text_input_active(), "searching": manager.focused_row_search_active(),
            "link": manager.focused_text_link_target(self.width).map(|link| format!("{link:?}")),
            "turn": manager.selected_text_turn(self.width).map(|turn| json!([turn.panel_id, turn.prompt_id, turn.number, turn.preview, turn.has_answer, turn.can_reuse])),
            "panels": IDS.iter().map(|id| json!([manager.panel_layout(id).map(|layout| told(&layout)), manager.is_visible(id), manager.is_compact_panel(id, self.width), manager.selected_index(id)])).collect::<Vec<_>>(),
            "snapshot": manager.snapshot(self.width),
        });
        let changed: serde_json::Map<String, Value> = facts.as_object().unwrap().iter()
            .filter(|(name, value)| self.facts.get(name.as_str()) != Some(value)).map(|(name, value)| (name.clone(), value.clone())).collect();
        done["now"] = Value::Object(changed);
        self.facts = facts;
        done
    }

    fn id(&mut self) -> &'static str {
        // Mostly the panel that has the focus, so that steps build on each other.
        match self.panels.focused_panel_id().and_then(|focused| IDS.iter().find(|id| **id == focused)) {
            Some(id) if self.random.below(4) != 0 => id,
            _ => IDS[self.random.below(4)],
        }
    }

    fn step(&mut self) -> Value {
        // Steps in an empty screen say little, so panels come back soon.
        if self.presentation_hidden && self.random.below(3) != 0 {
            return self.zoom();
        }
        let shown: Vec<&str> = IDS.into_iter().filter(|id| self.panels.is_visible(id)).collect();
        if shown.len() < 2 && self.random.below(2) == 0 {
            let id = IDS[self.random.below(4)];
            if self.panels.panel_layout(id).is_some() {
                return json!({"do": "visible", "id": id, "shown": true, "answer": self.panels.set_panel_visible(id, true)});
            }
            return self.create(id);
        }
        if self.panels.focused_panel_id().is_none() && !shown.is_empty() && self.random.below(2) == 0 {
            let id = shown[self.random.below(shown.len())];
            return self.focus(id);
        }
        match self.random.below(40) {
            0 => { let id = self.id(); self.create(id) }
            1..=3 => { let id = self.id(); self.fill(id) }
            4 | 5 => { let id = self.id(); self.append(id) }
            6 | 7 => { let id = self.id(); self.focus(id) }
            8..=16 => self.keys(),
            17 | 18 => self.movement(),
            19..=24 => self.mouse(),
            25..=27 => self.layout(),
            28..=30 => self.session_picker(),
            31..=33 => self.composer(),
            34 | 35 => self.search(),
            36 => self.zoom(),
            37 | 38 => self.restore(),
            _ => self.decorate(),
        }
    }

    fn create(&mut self, id: &str) -> Value {
        let action = |id: &str, key: &str, priority: &str, shown: bool| json!({"id": id, "key": key, "label": format!("Do {id}"), "compact_label": id, "priority": priority, "show_in_header": shown});
        let spec = json!({"foreground": ["editor.foreground"], "background": ["editor.selectionBackground"], "bold": true});
        let r = &mut self.random;
        let config = json!({
            "side": (["left", "right", "right", "left", "top", "bottom"][r.below(6)]), "width": ([30, 20, 5, 45, 8, 0][r.below(6)]),
            "title": ([json!(null), json!("Files"), json!("A long title that has to be cut 世界")][r.below(3)]),
            "composer": (if id == "chat" && r.below(8) != 0 { json!({"placeholder": (["", "Ask anything"][r.below(2)]), "rows": ([3, 1, 5][r.below(3)])}) } else { json!(null) }),
            "header_actions": ([json!([]), json!([action("new", "n", "essential", true), action("more", "ctrl-o", "secondary", true), action("quiet", "q", "primary", false)])][r.below(2)]),
            "surface": ([json!(null), spec.clone()][r.below(2)]), "border": ([json!(null), spec][r.below(2)]),
        });
        let made: PanelConfig = serde_json::from_value(config.clone()).unwrap();
        if is_text(id) { self.panels.create_text_panel(id.into(), made) } else { self.panels.create_panel(id.into(), made) }
        json!({"do": "create", "id": id, "with": config})
    }

    fn fill(&mut self, id: &str) -> Value {
        if is_text(id) { return self.converse(id) }
        if id == "tree" && self.random.below(3) != 0 { return self.grow(id) }
        let rows: Vec<Value> = (0..self.random.below(30)).map(|at| self.list_row(&format!("row{at}"), "file")).collect();
        let made: Vec<PanelRow> = serde_json::from_value(json!(rows)).unwrap();
        self.panels.update_panel(id, made);
        json!({"do": "rows", "id": id, "with": rows})
    }

    fn list_row(&mut self, id: &str, kind: &str) -> Value {
        let texts = ["main.rs", "世界.txt", "a very long name of a file that does not fit.rs", "", "e\u{301}"];
        let segment = json!({"text": texts[self.random.below(5)], "semantic": ([json!(null), json!({"foreground": ["gitDecoration.addedResourceForeground"]})][self.random.below(2)])});
        let right = if self.random.below(3) == 0 { json!([{"text": "M", "style": {"fg": {"Rgb": {"r": 1, "g": 2, "b": 3}}, "bg": null, "bold": true, "italic": false}}]) } else { json!([]) };
        json!({"id": id, "path": format!("src/{id}"), "expanded": null, "kind": kind, "segments": [{"text": format!("{id} ")}, segment], "right_segments": right})
    }

    fn grow(&mut self, id: &str) -> Value {
        let mut children = Vec::new();
        for parent in ["root", "d0", "d1", "d2"] {
            let rows: Vec<Value> = match parent {
                "root" => vec![self.list_row("d0", "directory"), self.list_row("d1", "directory"), self.list_row("f0", "file")],
                "d0" => vec![self.list_row("d2", "directory"), self.list_row("f1", "file")],
                other => (0..self.random.below(12)).map(|at| self.list_row(&format!("{other}-{at}"), "file")).collect(),
            };
            if parent == "root" || self.random.below(4) != 0 {
                children.push(json!({"parent": parent, "rows": rows}));
            }
        }
        if !children.iter().any(|child| child["parent"] == "d0") {
            children.retain(|child| child["parent"] != "d2");
        }
        let expanded: Vec<&str> = ["root", "d0", "d1", "d2"].into_iter().filter(|_| self.random.below(4) != 0).collect();
        let spec = json!({"root": self.list_row("root", "directory"), "children": children, "expanded": expanded});
        let made: TreePanelSpec = serde_json::from_value(spec.clone()).unwrap();
        self.panels.update_tree_panel(id, TreePanelModel::new(made).expect("a tree"));
        json!({"do": "tree", "id": id, "with": spec})
    }

    fn converse(&mut self, id: &str) -> Value {
        let kinds = ["user", "agent", "agent", "error", "activity", "action", "text", "queued"];
        let blocks: Vec<Value> = (0..self.random.below(8)).map(|at| {
            let mut block = json!({"id": format!("b{at}"), "kind": kinds[if id == "chat" { self.random.below(8) } else { 1 + self.random.below(6) }], "text": TEXTS[self.random.below(12)]});
            match self.random.below(4) {
                0 => {}
                1 => { block["format"] = json!("code"); block["language"] = json!((["rust", "nothing"])[self.random.below(2)]); }
                _ => block["format"] = json!("markdown"),
            }
            block
        }).collect();
        let made: Vec<TextPanelBlock> = serde_json::from_value(json!(blocks)).unwrap();
        let height = self.content_height();
        match &mut self.highlighter {
            Some(highlighter) => self.panels.update_text_panel_with_highlighter(id, made, highlighter, height, self.width),
            None => self.panels.update_text_panel(id, made, height, self.width),
        }
        json!({"do": "blocks", "id": id, "with": blocks})
    }

    fn append(&mut self, id: &str) -> Value {
        let (block, delta) = (["b0", "b1", "b2", "new"][self.random.below(4)], TEXTS[self.random.below(12)]);
        let height = self.content_height();
        match &mut self.highlighter {
            Some(highlighter) => self.panels.append_text_panel_with_highlighter(id, block, delta, highlighter, height, self.width),
            None => self.panels.append_text_panel(id, block, delta, height, self.width),
        }
        json!({"do": "append", "id": id, "block": block, "delta": delta})
    }

    fn focus(&mut self, id: &str) -> Value {
        // Red ends when a conversation at the top or bottom with a user's message gets the focus (BUGS.md). "log" has no such messages.
        let ends = id == "chat" && self.panels.panel_layout(id).is_some_and(|(side, _)| matches!(side, PanelSide::Top | PanelSide::Bottom));
        match if ends { self.random.below(4) } else { self.random.below(7) } {
            0 => { self.panels.focus_editor(); json!({"do": "focus_editor"}) }
            1 => json!({"do": "focus_composer", "id": id, "answer": self.panels.focus_text_panel_composer(id)}),
            2 => json!({"do": "focus_scrollback", "answer": self.panels.focus_focused_text_scrollback(self.width)}),
            3 => json!({"do": "toggle_region", "answer": self.panels.toggle_focused_text_region(self.width)}),
            4 => json!({"do": "restore_focus", "id": id, "answer": self.panels.restore_panel_focus(id)}),
            _ => json!({"do": "focus", "id": id, "answer": self.panels.focus_panel(id)}),
        }
    }

    /// A key goes to a list's search, a composer or a transcript, in the order that the editor asks them.
    fn keys(&mut self) -> Value {
        let typed: Vec<&str> = (0..1 + self.random.below(5)).map(|_| KEYS[self.random.below(KEYS.len())]).collect();
        let count = if self.random.below(5) == 0 { 3 } else { 1 };
        let height = self.content_height();
        let mut answers: Vec<Value> = Vec::new();
        for name in &typed {
            answers.push(self.key(&event(name), height, count));
        }
        if self.random.below(6) == 0 {
            let text = TEXTS[self.random.below(12)];
            answers.push(self.key(&Event::Paste(text.into()), height, count));
            return json!({"do": "keys", "keys": typed, "count": count, "paste": text, "answer": answers});
        }
        json!({"do": "keys", "keys": typed, "count": count, "answer": answers})
    }

    fn key(&mut self, event: &Event, height: usize, count: usize) -> Value {
        if let Some(answer) = self.panels.handle_focused_row_search(event, self.width, height) {
            return json!({"search": answer});
        }
        if let Some(answer) = self.panels.handle_focused_text_input(event, self.width) {
            return json!({"input": answer});
        }
        if let Some(answer) = self.panels.handle_focused_scrollback_input(event, height, self.width, count) {
            return json!({"scrollback": told(&answer)});
        }
        self.panels.action_shortcut_event(event).map_or(Value::Null, |answer| json!({"action": answer}))
    }

    fn movement(&mut self) -> Value {
        let action = ["up", "down", "down", "page_up", "page_down", "top", "bottom", "composer_focus", "other"][self.random.below(9)];
        let margin = [0, 3][self.random.below(2)];
        let answer = self.panels.handle_focused_key(action, self.content_height(), self.width, margin);
        json!({"do": "move", "action": action, "scrolloff": margin, "answer": answer})
    }

    fn mouse(&mut self) -> Value {
        let (width, height) = (self.width, self.height);
        let (mut x, mut y) = (self.random.below(width), self.random.below(height));
        match self.random.below(7) {
            6 => json!({"do": "places", "answer": self.places()}),
            0 => {
                let id = self.panels.panel_at_position(x, y, width, height).map_or_else(|| "tree".to_string(), |place| place.id);
                let delta = [-3, 3, 1][self.random.below(3)];
                json!({"do": "wheel", "id": id, "delta": delta, "answer": self.panels.handle_mouse_scroll(&id, delta, self.height - 2, width, 3)})
            }
            1 | 2 => {
                // Press, move over a few places, and let go.
                let pressed = self.panels.focus_panel_at_position(x, y, width, height);
                let path: Vec<[usize; 2]> = (0..1 + self.random.below(3)).map(|_| [self.random.below(width), self.random.below(height)]).collect();
                let dragged: Vec<bool> = path.iter().map(|[x, y]| self.panels.drag_focused_text_selection(*x, *y, width, height)).collect();
                json!({"do": "drag", "from": [x, y], "path": path, "answer": [pressed.map(|event| json!(event)), json!(dragged), json!(self.panels.finish_focused_text_selection())]})
            }
            _ => {
                // Most clicks go to a link, an action or a divider, if there is one.
                let targets: Vec<(usize, usize)> = self.places().iter().enumerate()
                    .flat_map(|(y, row)| row.chars().enumerate().filter(|(_, kind)| matches!(kind, 'l' | 'a' | '|')).map(move |(x, _)| (x, y)).collect::<Vec<_>>()).collect();
                if !targets.is_empty() && self.random.below(4) != 0 {
                    (x, y) = targets[self.random.below(targets.len())];
                }
                let twice = self.random.below(3) == 0;
                let answer: Vec<Value> = (0..1 + usize::from(twice)).map(|_| {
                    let place = self.panels.panel_at_position(x, y, width, height).map(|place| told(&place));
                    let divider = self.panels.panel_divider_at_position(x, y, width, height).map(|divider| told(&divider));
                    let link = if twice { self.panels.double_clicked_text_link_at_position(x, y, width, height) } else { self.panels.text_link_at_position(x, y, width, height) };
                    let action = self.panels.text_action_at_position(x, y, width, height);
                    json!([place, divider, link.map(|link| told(&link)), action.map(|link| told(&link)), self.panels.focus_panel_at_position(x, y, width, height)])
                }).collect();
                json!({"do": "click", "at": [x, y], "twice": twice, "answer": answer})
            }
        }
    }

    /// What a click finds at every place of the screen: a link, an action, a divider, the first letter of a panel's name, or nothing.
    fn places(&mut self) -> Vec<String> {
        let (width, height) = (self.width, self.height);
        (0..height).map(|y| (0..width).map(|x| {
            if self.panels.text_action_at_position(x, y, width, height).is_some() {
                'a'
            } else if self.panels.text_link_at_position(x, y, width, height).is_some() {
                'l'
            } else if self.panels.panel_divider_at_position(x, y, width, height).is_some() {
                '|'
            } else {
                self.panels.panel_at_position(x, y, width, height).map_or('.', |place| place.id.chars().next().unwrap().to_ascii_uppercase())
            }
        }).collect()).collect()
    }

    fn layout(&mut self) -> Value {
        let id = self.id();
        let side = SIDES[self.random.below(4)];
        let size = [0, 5, 20, 32, 50, 500][self.random.below(6)];
        match self.random.below(16) {
            0..=8 => json!({"do": "layout", "id": id, "side": side, "size": size, "answer": self.panels.update_panel_layout(id, side, size)}),
            9 => json!({"do": "restore_layout", "id": id, "side": side, "size": size, "answer": self.panels.restore_panel_layout(id, side, size, Some(25), None)}),
            10 | 11 => json!({"do": "reset_layout", "id": id, "answer": self.panels.reset_panel_layout(id)}),
            12 => { let shown = self.random.below(3) != 0; json!({"do": "visible", "id": id, "shown": shown, "answer": self.panels.set_panel_visible(id, shown)}) }
            13 => json!({"do": "hide_all", "answer": self.panels.hide_all_panels()}),
            14 => { self.panels.close_panel(id); json!({"do": "close", "id": id}) }
            _ => json!({"do": "ask_sizes", "id": id, "side": side, "answer": [told(&self.panels.panel_preferred_size(id, side)), told(&self.panels.panel_default_size(id, side)),
                told(&self.panels.panel_default_layout(id)), json!(self.panels.focusable_ids_for_side(side)), json!(self.panels.panel_ids())]}),
        }
    }

    fn session_picker(&mut self) -> Value {
        let id = ["chat", "chat", "log"][self.random.below(3)];
        match self.random.below(6) {
            0 | 1 => {
                let tab = |id: &str| json!({"id": id, "label": format!("The {id} sessions"), "compact_label": id});
                let options = json!({"key": (["", "sessions", "models"][self.random.below(3)]), "query": (["", "fix"][self.random.below(2)]),
                    "tabs": ([json!([]), json!([tab("red"), tab("all")])][self.random.below(2)]), "tab": "all", "tab_shortcut": "ctrl-t"});
                let made: TextPanelContextOptions = serde_json::from_value(options.clone()).unwrap();
                json!({"do": "enter_context", "id": id, "with": options, "answer": self.panels.enter_text_panel_context_with_options(id, "Search sessions".into(), made)})
            }
            2 => json!({"do": "enter_plain_context", "id": id, "answer": self.panels.enter_text_panel_context(id, "Filter".into())}),
            3 => json!({"do": "exit_context", "id": id, "answer": self.panels.exit_text_panel_context(id)}),
            4 => {
                let preview = [json!(null), json!({"session_id": "s", "prompt": TEXTS[self.random.below(12)], "response": TEXTS[self.random.below(12)]}), json!({"loading": true}), json!({"error": "It broke"})][self.random.below(4)].clone();
                let made: Option<TextPanelPreview> = serde_json::from_value(preview.clone()).unwrap();
                json!({"do": "preview", "id": id, "with": preview, "answer": self.panels.set_text_panel_preview(id, made, self.content_height(), self.width)})
            }
            _ => {
                let blocks: Vec<Value> = (0..2 + self.random.below(9)).map(|at| json!({"id": format!("session:{at}"), "kind": (["action", "action", "action", "text"][self.random.below(4)]), "text": (["A session", "世界 one\nwith detail", "Another long session title that wraps"][self.random.below(3)])})).collect();
                let made: Vec<TextPanelBlock> = serde_json::from_value(json!(blocks)).unwrap();
                self.panels.update_text_panel(id, made, self.content_height(), self.width);
                json!({"do": "plain_blocks", "id": id, "with": blocks})
            }
        }
    }

    fn composer(&mut self) -> Value {
        let id = "chat";
        match self.random.below(11) {
            0 => { let status = [None, Some("Not signed in".to_string())][self.random.below(2)].clone(); let on = self.random.below(4) != 0;
                json!({"do": "composer_state", "id": id, "enabled": on, "status": status.clone(), "answer": self.panels.set_text_panel_composer_state(id, on, status)}) }
            1 => { let history = ["first", "second\nline"].map(str::to_string).to_vec();
                json!({"do": "composer_history", "id": id, "with": history.clone(), "answer": self.panels.set_text_panel_composer_history(id, history)}) }
            2 => json!({"do": "composer_clear", "id": id, "answer": self.panels.clear_text_panel_composer(id)}),
            3 => json!({"do": "copy", "all": true, "answer": self.panels.focused_text_for_copy(true, self.width)}),
            4 => json!({"do": "copy", "all": false, "answer": self.panels.focused_text_for_copy(false, self.width)}),
            5 | 7 | 8 => {
                let block = ["b0", "b1", "b2", "gone"][self.random.below(4)];
                let parts = [TextPanelTurnPart::Prompt, TextPanelTurnPart::Answer].map(|part| self.panels.text_turn_for_copy(id, block, part));
                json!({"do": "turn", "id": id, "prompt": block, "answer": parts})
            }
            _ => {
                let block = ["b0", "b1", "b2"][self.random.below(3)];
                let expected = if self.random.below(2) == 0 { self.drafts.pop() } else { None };
                let confirmed = expected.is_some();
                let load = self.random.below(2) == 0;
                let answer = if load { self.panels.load_text_panel_draft(id, "a loaded draft", expected) } else { self.panels.reuse_text_panel_prompt(id, block, expected) };
                let answer = match answer {
                    Ok(TextPanelReuseOutcome::Loaded) => json!("loaded"),
                    Ok(TextPanelReuseOutcome::Confirm(draft)) => { self.drafts.push(draft); json!("confirm") }
                    Err(error) => json!({"error": error}),
                };
                json!({"do": (if load { "load_draft" } else { "reuse" }), "id": id, "prompt": block, "confirmed": confirmed, "answer": answer})
            }
        }
    }

    fn search(&mut self) -> Value {
        let id = ["tree", "list"][self.random.below(2)];
        match self.random.below(6) {
            0 | 1 => { let initial = ["", "ma"][self.random.below(2)]; json!({"do": "search_open", "id": id, "initial": initial, "answer": self.panels.open_panel_search(id, initial, "/")}) }
            2 => json!({"do": "search_update", "id": id, "answer": self.panels.update_panel_search(id, "3 of 7".into())}),
            3 => json!({"do": "search_keep", "id": id, "answer": self.panels.keep_panel_search(id)}),
            4 => json!({"do": "search_close", "id": id, "answer": self.panels.close_panel_search(id)}),
            _ => { let status = ["", "Loading 世界"][self.random.below(2)]; json!({"do": "status_line", "id": id, "with": status, "answer": self.panels.set_panel_status(id, status.into())}) }
        }
    }

    fn zoom(&mut self) -> Value {
        let id = self.id();
        let (name, presentation) = match self.random.below(6) {
            0 => ("hidden", PanelPresentation::Hidden),
            1..=3 => ("docked", PanelPresentation::Docked),
            _ => ("zoomed", PanelPresentation::Zoomed { id: id.into(), size: (self.width, self.content_height()) }),
        };
        self.presentation_hidden = name == "hidden";
        self.panels.set_presentation(presentation);
        json!({"do": "present", "id": id, "as": name})
    }

    /// Saves the panels, and later brings them back in the order that the editor does it. Now and then a step comes too early.
    fn restore(&mut self) -> Value {
        let Some(saved) = self.saved.clone() else {
            self.saved = Some(self.panels.snapshot(self.width));
            return json!({"do": "save"});
        };
        let pending = self.panels.pending_restore_snapshot();
        if pending.panels.is_empty() {
            self.panels.stage_restore(saved);
            return json!({"do": "stage", "pending": self.panels.pending_restore_snapshot()});
        }
        let id = pending.panels[self.random.below(pending.panels.len())].id.clone();
        let height = self.content_height();
        match self.random.below(6) {
            0 => {
                self.saved = None;
                self.panels.apply_pending_to_existing(height, self.width);
                json!({"do": "restore_existing", "pending": self.panels.pending_restore_snapshot()})
            }
            1 => json!({"do": "restore_content", "id": id, "answer": self.panels.apply_pending_content_restore(&id, height, self.width), "pending": self.panels.pending_restore_snapshot()}),
            _ => {
                let answer = [self.panels.apply_pending_shell_restore(&id), self.panels.apply_pending_content_restore(&id, height, self.width)];
                json!({"do": "restore_panel", "id": id, "answer": answer, "pending": self.panels.pending_restore_snapshot()})
            }
        }
    }

    fn decorate(&mut self) -> Value {
        let id = self.id();
        match self.random.below(6) {
            0 | 1 => {
                let detail = [json!(null), json!({"text": "Codex gpt", "secondary": "high", "compact_text": "Cx", "action": "models", "shortcut": "ctrl-g"}), json!({"text": "世界"})][self.random.below(3)].clone();
                let made: Option<TextPanelHeaderDetail> = serde_json::from_value(detail.clone()).unwrap();
                json!({"do": "detail", "id": id, "with": detail, "answer": self.panels.set_text_panel_header_detail(id, made)})
            }
            2 => {
                let actions = json!([{"id": "stop", "key": "ctrl-c", "label": "Stop it now", "priority": "essential"}, {"id": "off", "label": "Off", "enabled": false}]);
                let made: Vec<TextPanelHeaderAction> = serde_json::from_value(actions.clone()).unwrap();
                json!({"do": "actions", "id": id, "with": actions, "answer": self.panels.set_text_panel_actions(id, made)})
            }
            3 => { self.panels.set_header_action_label(id, "new", "Renamed"); json!({"do": "rename_action", "id": id}) }
            4 => { let key = ["n", "ctrl-o", "q", "z"][self.random.below(4)]; json!({"do": "header_key", "key": key, "answer": self.panels.header_shortcut_event(key)}) }
            _ => { let action = ["new", "more", "quiet", "stop", "models", "gone"][self.random.below(6)];
                json!({"do": "surface_action", "action": action, "answer": [json!(self.panels.owns_surface_action(action)), json!(self.panels.activate_surface_action(action))]}) }
        }
    }
}

fn is_text(id: &str) -> bool {
    matches!(id, "chat" | "log")
}

fn told<T: std::fmt::Debug>(value: &T) -> Value {
    printed::to_json(&format!("{value:?}"))
}

fn event(name: &str) -> Event {
    let (modifiers, name) = match (name.strip_prefix("C-"), name.strip_prefix("S-")) {
        (Some(name), _) => (KeyModifiers::CONTROL, name),
        (_, Some(name)) => (KeyModifiers::SHIFT, name),
        _ => (KeyModifiers::NONE, name),
    };
    let code = match name {
        "Enter" => KeyCode::Enter, "Esc" => KeyCode::Esc, "Backspace" => KeyCode::Backspace, "Left" => KeyCode::Left, "Right" => KeyCode::Right,
        "Up" => KeyCode::Up, "Down" => KeyCode::Down, "Home" => KeyCode::Home, "End" => KeyCode::End, "PageUp" => KeyCode::PageUp,
        "PageDown" => KeyCode::PageDown, "Tab" => KeyCode::Tab, "Delete" => KeyCode::Delete,
        other => KeyCode::Char(other.chars().next().unwrap()),
    };
    Event::Key(KeyEvent::new(code, modifiers))
}

/// A busy panel has a spinner and counts seconds, so these get drawn right after they start.
fn busy(theme: &Theme) -> anyhow::Result<Vec<Value>> {
    let mut all = Vec::new();
    for (label, stream, title) in [("", false, true), ("Working", true, true), ("世界 and a long label that has to be cut somewhere", true, false)] {
        for width in [80, 40, 20] {
            let status = json!({"busy": true, "label": label, "stream": stream});
            loop {
                let mut walk = Walk::new(1, theme);
                (walk.width, walk.height) = (width, 12);
                let config = json!({"side": "right", "width": 30, "title": (if title { json!("Agent") } else { json!(null) }), "composer": {"placeholder": "Ask", "rows": 2}});
                walk.panels.create_text_panel("chat".into(), serde_json::from_value(config.clone())?);
                let blocks = json!([{"id": "a", "kind": "user", "text": "Hi"}, {"id": "b", "kind": "agent", "format": "markdown", "text": "An answer"}]);
                walk.panels.update_text_panel("chat", serde_json::from_value(blocks.clone())?, 10, width);
                let began = std::time::Instant::now();
                walk.panels.set_text_panel_status("chat", serde_json::from_value::<Option<TextPanelStatus>>(status.clone())?);
                let mut step = walk.seen(json!({"config": config, "blocks": blocks, "status": status, "size": [width, 12]}));
                if began.elapsed().as_millis() < 80 {
                    step["styles"] = walk.screens.styles();
                    all.push(step);
                    break;
                }
            }
        }
    }
    Ok(all)
}
