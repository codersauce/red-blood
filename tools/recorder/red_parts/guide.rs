//! Asks the parts of Flare that work without an editor, for `red/guide/fixtures`, and what else it needs from red's text,
//! windows and code exploring. Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/guide.rs`, where it
//! can ask private code. The editor's side is in `flare.rs`.
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use serde_json::{json, Value};

use super::dialogs::{size, some, Shown};
use super::samples::{hash, read, SAMPLES};
use super::ui::{cells, runs};
use super::{lines, Random};
use crate::action::Action;
use crate::buffer::Buffer;
use crate::command_palette::{entries, shared_shortcut_entries, CommandPaletteEntry, Effect};
use crate::config::{Config, Keys};
use crate::editor::recorder::plugins;
use crate::explore::{definitions_named, files_defining, NamedDefinition};
use crate::guide::reach::{self, Command};
use crate::guide::script::{Script, Step, Target};
use crate::guide::sight::{self, Catalog, SeenWindow, Sight};
use crate::highlighter::LanguageRegistry;
use crate::theme::{Style, Theme};
use crate::ui::guide::{Exchange, Fact, GuideKey, GuideLayer, Phase};
use crate::ui::guide_arrows::{self, Arrow};
use crate::ui::guide_light::{self, Glow, Layer, Light, Lit, Mood, Tone};
use crate::ui::{RenderBuffer, ScreenRect, ShortcutEntry};
use crate::undo::{CursorSnapshot, HistoryDirection, TextPosition, TextRange};
use crate::window::{WindowId, WindowManager};

pub fn run(root: &Path) -> anyhow::Result<()> {
    let folder = root.join("red/guide/fixtures");
    std::fs::create_dir_all(&folder)?;
    std::fs::write(folder.join("scripts.jsonl"), lines(scripts()))?;
    std::fs::write(folder.join("commands.jsonl"), lines(commands()))?;
    std::fs::write(folder.join("catalogs.jsonl"), lines(catalogs()?))?;
    std::fs::write(folder.join("sights.jsonl"), lines(sights()))?;
    std::fs::write(folder.join("manual.jsonl"), lines(QUESTIONS.iter().map(|question| manual(question))))?;
    std::fs::write(root.join("red/commands/fixtures/effects.jsonl"), lines(effects()))?;
    std::fs::write(root.join("red/commands/fixtures/shared_shortcuts.jsonl"), lines(shared_shortcuts()?))?;

    let themes = [crate::theme::recorder::bundled_theme("red.json")?, crate::theme::recorder::bundled_theme("github-light.json")?];
    let ui = root.join("red/ui/fixtures");
    plugins::begin(true);
    std::fs::write(ui.join("guide_layers.jsonl"), lines((0..160).map(|seed| layer(seed, &themes))))?;
    std::fs::write(ui.join("guide_arrows.jsonl"), lines((0..250).map(|seed| arrows(seed, &themes))))?;
    std::fs::write(ui.join("guide_lights.jsonl"), lines((0..120).map(|seed| light(seed, &themes))))?;
    plugins::begin(false);

    std::fs::write(root.join("red/text/fixtures/undo_ways.jsonl"), lines((0..150).map(undo_ways)))?;
    std::fs::write(root.join("red/editing/fixtures/arrangements.jsonl"), lines((0..150).map(arrangement)))?;
    let syntax = root.join("red/syntax/fixtures");
    std::fs::write(syntax.join("named_definitions.jsonl"), lines(named_definitions(&syntax)?))?;
    std::fs::write(syntax.join("defining_files.jsonl"), lines(defining_files()?))?;
    Ok(())
}

// The answer as steps and text

const STEPS: [&str; 46] = [
    ">do window.move_to_right", ">do window.move_to_left w12", ">do window.wider 20", ">do window.wider w3 0", ">do window.taller 9999 w1",
    ">do window.close w2 w3", ">do window.balance w3", ">do window.balance 4", ">do window.focus w7", ">do window.focus", ">do window.focus 7",
    ">do cursor.go_to | main", ">do cursor.go_to w2 | save file in src/a.rs", ">do cursor.go_to |", ">do cursor.go_to main", ">do edit.comment 3",
    ">do edit.comment all", ">do edit.comment w4 all 7", ">do edit.join lines", ">do terminal.new right", ">do terminal.new w3 beside",
    ">do terminal.new bottom up", ">do terminal.new sideways", ">do file.picker | read | me", ">do file.picker w3 | x", ">do file.save | now", ">do",
    ">do    ", ">  do  window.balance  ", ">do no.such.command w1", ">do window.wider w", ">do window.wider -3", ">point w3 | here it is",
    ">point divider w3 | drag | this", ">point divider | edge", ">point divider 9 | edge", ">point cursor|you", ">point statusline |  ",
    ">point menu:window.balance | this one", ">point panel:agent | the agent", ">point somewhere | there", ">offer window.move_to_top w2 | Stack them",
    ">offer window.focus | Go there", ">offer window.balance", ">agent | explain the parser", ">agent",
];
const OTHER_STEPS: [&str; 7] = [">undo", ">undo everything", ">undo\r", ">", "> ", ">dance w3 | now", ">offer edit.comment w1 4 | the | rest"];
const PROSE: [&str; 13] = [
    "There, side by side.", "  Next time: {key:window.move_to_right}.  ", "", " ", "a > b", " >do window.balance", "世界 — done…", "\t>undo", "One `>do x`", "> not a step?",
    "\r", "Take it back with `u`.", "👨‍👩‍👧",
];

/// The text comes in pieces of any length, and each step counts as soon as its line ends.
fn scripts() -> Vec<Value> {
    let mut texts: Vec<String> = STEPS.iter().chain(&OTHER_STEPS).map(|step| format!("{step}\n")).collect();
    let mut random = Random(5);
    texts.extend((0..200).map(|_| {
        (0..random.below(9)).map(|_| {
            let line = match random.below(9) {
                0..=3 => STEPS[random.below(STEPS.len())],
                4 => OTHER_STEPS[random.below(OTHER_STEPS.len())],
                _ => PROSE[random.below(PROSE.len())],
            };
            format!("{line}{}", ["\n", "\n", "\n", "\n\n", ""][random.below(5)])
        }).collect()
    }));
    texts.iter().map(|text| {
        let mut script = Script::default();
        let mut left: &str = text;
        let mut pushed = Vec::new();
        while !left.is_empty() {
            let count = 1 + random.below(24);
            let end = left.char_indices().nth(count).map_or(left.len(), |(at, _)| at);
            let (piece, rest) = left.split_at(end);
            left = rest;
            let steps: Vec<Value> = script.push(piece).iter().map(step).collect();
            pushed.push(json!([piece, steps, script.prose()]));
        }
        let end: Vec<Value> = script.finish().iter().map(step).collect();
        json!({"pushed": pushed, "end": end, "prose": script.prose()})
    }).collect()
}

fn command(command: &Command) -> Value {
    json!({
        "id": command.id, "window": command.window, "cells": command.cells, "whole": command.whole, "side": command.side, "topic": command.topic,
    })
}

fn step(step: &Step) -> Value {
    match step {
        Step::Do(asked) => json!({"do": command(asked)}),
        Step::Point { target, label } => json!({"point": pointed(target), "label": label}),
        Step::Offer { command: offered, label } => json!({"offer": command(offered), "label": label}),
        Step::Undo => json!("undo"),
        Step::HandOver(text) => json!({"agent": text}),
        Step::TooMany => json!("too many"),
        Step::Refused { why, acts } => json!({"refused": why, "acts": acts}),
    }
}

fn pointed(target: &Target) -> Value {
    match target {
        Target::Window(id) => json!({"window": id}),
        Target::Divider(id) => json!({"divider": id}),
        Target::Cursor => json!("cursor"),
        Target::StatusLine => json!("statusline"),
        Target::MenuEntry(id) => json!({"menu": id}),
        Target::Panel(id) => json!({"panel": id}),
    }
}

// The commands

const EFFECTS: [Option<Effect>; 9] = [
    None, Some(Effect::Looks), Some(Effect::Focuses), Some(Effect::Toggles), Some(Effect::Moves), Some(Effect::Edits), Some(Effect::Opens), Some(Effect::Lasts),
    Some(Effect::Discards),
];

fn effect(effect: Option<Effect>) -> Option<String> {
    effect.map(|effect| format!("{effect:?}"))
}

/// What every command changes. A plugin's command doesn't say.
fn effects() -> Vec<Value> {
    entries(&Keys::default(), &[]).iter().map(|entry| json!([entry.id, effect(entry.effect)])).collect()
}

/// What each command takes, and what it means for the steps after it, whatever it changes.
fn commands() -> Vec<Value> {
    let palette = entries(&Keys::default(), &[]);
    let mut ids: Vec<&str> = palette.iter().map(|entry| entry.id.as_str()).collect();
    ids.extend([reach::FOCUS, reach::GO_TO, "plugin.anything", "lsp.rename", ""]);
    let mut rows = vec![json!({"asks_first": EFFECTS.map(|one| json!([effect(one), reach::asks_first(one)]))})];
    rows.extend(ids.into_iter().map(|id| {
        json!({
            "id": id,
            "takes": format!("{:?}", reach::takes(id)),
            "focus_after": EFFECTS.map(|one| format!("{:?}", reach::focus_after(id, one))),
            "leads_elsewhere": EFFECTS.map(|one| reach::leads_elsewhere(id, one)),
            "is_a_choice": reach::is_a_choice(id),
            "actions": palette.iter().find(|entry| entry.id == id).map(sized),
        })
    }));
    rows.extend(["w12", "w0", "w", "12", "W3", "w-1", "w3x", "w18446744073709551616", "w+4", ""].map(|word| json!({"handle": word, "is": reach::window_handle(word)})));
    rows
}

/// The action for some numbers of cells or lines, where it depends on them.
fn sized(entry: &CommandPaletteEntry) -> Value {
    let action = |cells| {
        let asked = Command { id: entry.id.clone(), window: None, cells, whole: false, side: None, topic: None };
        written(&asked.action(entry))
    };
    let answers = [action(None), action(Some(1)), action(Some(17))];
    if answers[0] == answers[1] && answers[1] == answers[2] { json!(answers[0]) } else { json!({"none": answers[0], "one": answers[1], "seventeen": answers[2]}) }
}

fn written(action: &Action) -> Value {
    serde_json::to_value(action).unwrap_or_else(|_| json!({"debug": format!("{action:?}")}))
}

const KEYS: &str = r#"
[keys.normal]
Q = { Quit = false }
"Ctrl-x" = ["MoveDown", { RunInTerminal = "secret --token" }]
F7 = { "a" = "MoveDown", "B" = { SearchKeyboardShortcuts = "private words" }, " " = { EnterMode = "Insert" } }
"Alt-1" = { ExploreCommand = "show Thing" }
"#;

fn keys() -> anyhow::Result<[Keys; 3]> {
    let own: Config = toml::from_str(&format!("theme = \"none\"\n{KEYS}"))?;
    let red: Config = toml::from_str(include_str!("../../default_config.toml"))?;
    Ok([red.keys, own.keys, Keys::default()])
}

/// Shortcuts as Flare's model hears of them, without what the user wrote into them.
fn shared_shortcuts() -> anyhow::Result<Vec<Value>> {
    Ok(keys()?.iter().map(|keys| {
        let found = shared_shortcut_entries(keys, &[]);
        json!({"keys": keys, "entries": found.iter().map(|entry| json!([entry.group, entry.key, entry.label, entry.description])).collect::<Vec<_>>()})
    }).collect())
}

const ANSWERS: [&str; 44] = [
    "Use {key:window.move_to_right} next time.", "Press {key:u} or {key:Ctrl-w} to go on.", "Try {key:Ctrl-Alt-9}.", "Use {key:window.mo", "`Ctrl+W L` or `Ctrl-w [`",
    "Press Ctrl-w, then `L`.", "Press `Ctrl-Alt-9 t` or Cmd-Shift-T.", "There, commented out. Next time, `Ctrl-Alt-9` does it. All 3 lines.", "`{key:file.save}` saves.",
    "A brace { stays open", "A brace {x} closes", "{key:no.such} and {key:debug.anything}", "`F1` and `F99`, `F1x`, `F` and `Fn`", "`Space e` or `<leader>x`!",
    "Ctrl-w. Alt-x: Meta-q? Super+l!", "One. Two! Three? Four… Ctrl-Alt-9 five.\nSix.", "Ctrl-Alt-9.\n\nStays here.", "`Ctrl-W l`, `ctrl-w l`, `Ctrl+w  l`", "", "   ",
    "Text with trailing space   ", "`Ctrl-w -` and `Ctrl-w +`, `Ctrl--`, `Ctrl-+`", "Say `Alt-/` or `Esc` or `u`.", "世界 `Ctrl-Alt-9` 世界。 Next.", "e.g. Ctrl-Alt-9 it. Fine",
    "`one` `two` ` three", "`Ctrl-w", "Alt-g opens me", "Alt+G opens me", "{key:}", "{key:window.balance}{key:window.close}", "`{key:window.balance}", "{key:edit.comment}`",
    "XCtrl-Alt-9 no word starts here", "(Ctrl-Alt-9), [Ctrl-w]", "`Ctrl-b [` or `Ctrl-b .`", "`Ctrl-w :`", "{key:terminal.toggle} brings it back", "{key:Alt-g}",
    "{key:view.enable_wrap} or :wrap", "{key:window.move_to_right} {key:window.mo", "Ctrl-w;Ctrl-Alt-9;", "3.5 lines. Ctrl-Alt-9.", "`Meta-x y z`",
];

fn catalogs() -> anyhow::Result<Vec<Value>> {
    let [red, own, plain] = keys()?;
    let groups = |list: &[(&str, &str, &str)]| list.iter().map(|(group, key, label)| ShortcutEntry::new(*group, *key, *label)).collect::<Vec<_>>();
    let few: Vec<CommandPaletteEntry> = entries(&plain, &[]).into_iter().filter(|entry| entry.id.starts_with("window.")).collect();
    let nameless = few.iter().cloned().take(4).map(|entry| CommandPaletteEntry { effect: None, shortcuts: Vec::new(), ..entry }).collect();
    let cases = [
        (entries(&red, &[]), shared_shortcut_entries(&red, &[]), "Ctrl-w"),
        (entries(&own, &[]), shared_shortcut_entries(&own, &[]), "Ctrl-b"),
        (few, groups(&[("Editor · Normal · Window", "Ctrl-w L", "Right"), ("Editor · Insert", "Ctrl-w", "Word"), ("Alone", "F5 x y", "Run"), ("", "", "")]), "F12"),
        (nameless, Vec::new(), ""),
        (Vec::new(), Vec::new(), "Ctrl-w"),
    ];
    Ok(cases.into_iter().map(|(commands, shortcuts, prefix)| {
        let given: Vec<Value> = commands.iter().map(|entry| {
            json!([entry.id, effect(entry.effect), entry.title, entry.category, entry.description, entry.colon, entry.shortcuts])
        }).collect();
        let bound: Vec<Value> = shortcuts.iter().map(|entry| json!([entry.group, entry.key, entry.label])).collect();
        let catalog = Catalog::new(commands, shortcuts, prefix.to_string());
        let ways: Vec<Value> = catalog.commands.iter().map(|entry| json!([entry.id, catalog.way(&entry.id)])).collect();
        json!({
            "commands": given, "shortcuts": bound, "prefix": prefix, "ways": ways, "unknown": [json!(catalog.way("no.such")), json!(effect(catalog.effect("no.such")))],
            "answers": ANSWERS.iter().map(|text| json!([text, catalog.fill_in(text)])).collect::<Vec<_>>(),
            "briefing": sight::briefing(&catalog),
        })
    }).collect())
}

// What the model is told of the editor

fn sights() -> Vec<Value> {
    (0..120).map(|seed| {
        let mut random = Random(seed + 1);
        let words = |random: &mut Random, list: &[&str], most: usize| (0..random.below(most)).map(|_| list[random.below(list.len())].to_string()).collect::<Vec<_>>();
        let windows: Vec<SeenWindow> = (0..random.below(5)).map(|index| SeenWindow {
            handle: 1 + index as u64 * 3,
            kind: ["file", "terminal", "directory", "scratch"][random.below(4)],
            name: ["", "main.rs", "@shell", "say \"hi\".txt", "世界\t.md", "back\\slash"][random.below(6)].to_string(),
            x: random.below(3) * 40, y: random.below(3) * 12, width: [39, 40, 80, 120][random.below(4)], height: [11, 12, 24, 36][random.below(4)],
            focused: random.below(3) == 0, zoomed: random.below(6) == 0, wrap: random.below(2) == 0,
        }).collect();
        let seen = Sight {
            width: [80, 120, 0][random.below(3)], height: [24, 36, 0][random.below(3)], mode: ["Normal", "Insert", "VisualLine", "Terminal"][random.below(4)].into(),
            windows: windows.clone(),
            hidden_terminals: words(&mut random, &["@shell", "@tests", "@fish-2"], 3),
            shell: ["", "fish", "sh"][random.below(3)].into(),
            panels: words(&mut random, &["agent", "files"], 3).into_iter().map(|id| (id, "left".to_string(), random.below(2) == 0)).collect(),
            menu: some(&mut random, 3, |_| "a menu or a dialog"),
            settings: words(&mut random, &["on", "off", "Ctrl-w"], 4).into_iter().map(|value| ("wrap", value)).collect(),
        };
        let question = QUESTIONS[random.below(QUESTIONS.len())];
        let last = some(&mut random, 2, |_| "Window: move right; Side by side (this did not happen)");
        json!({
            "windows": windows.iter().map(|w| json!([w.handle, w.kind, w.name, w.x, w.y, w.width, w.height, w.focused, w.zoomed, w.wrap])).collect::<Vec<_>>(),
            "size": [seen.width, seen.height], "mode": seen.mode, "hidden_terminals": seen.hidden_terminals, "shell": seen.shell, "panels": seen.panels,
            "menu": seen.menu, "settings": seen.settings, "question": question, "last": last,
            "described": seen.describe(),
            // The manual's sections are long, and `manual.jsonl` has them.
            "request": hash(&sight::request(question, &seen, last)), "once_more": sight::once_more(question, "Red could not read this step: x."),
        })
    }).collect()
}

const QUESTIONS: [&str; 40] = [
    "how do I detach a session and come back later?", "hmm", "", "how do I search the project?", "which keys split a window?", "take me to the main function",
    "put the terminal beside my file", "what does clipboard osc52 mean", "how can I recover my unsaved work after a crash?", "open the markdown preview",
    "where is the message history", "update red to the newest version", "how do I install a language server for python", "explore calls of a function",
    "does visual block mode work like in vim", "macros and registers", "make these windows the same size", "comment out the next 3 lines of main",
    "wie teile ich das Fenster?", "世界", "agent permissions review changes", "copy to the system clipboard over ssh", "keyboard shortcuts for windows",
    "how do i undo", "images in markdown kitty", "tmux", "relative line numbers", "session recovery swap files", "diagnostics errors warnings next",
    "rename a symbol", "format on save", "theme colors", "THE AND FOR HOW", "folding", "jump list back forward", "autosave", "plugins", "update channel nightly",
    "multiple cursors", "why is the status line red",
];

/// The sections of the manual, each by its first line, its bytes and its hash.
fn manual(question: &str) -> Value {
    let found = |count| sight::find_docs(question, count).iter().map(|text| json!([text.lines().next(), text.len(), hash(text)])).collect::<Vec<_>>();
    json!({"question": question, "sections": found(5), "two": found(2).len(), "none": found(0).len()})
}

// The layer

const LINES: [&str; 12] = [
    "", "There, side by side. Next time: `Ctrl-w L`.", "One `code` and **bold** words, 世界 and 👨‍👩‍👧.", "because it goes on and on, further than any layer is wide, so it wraps",
    "`open tick", "a\nb\n\nc", "Move the window to the right", "Opened src/editor/guide/late.rs, line 128", "e\u{301}clair\twith a tab", "averyveryveryveryveryverylongwordwithoutanyspaceatallinitanywhereok",
    "Split this window", "No “thing” in this project",
];
const FAILURE: &str = "Codex was not found";

fn text(random: &mut Random) -> String {
    LINES[random.below(LINES.len())].to_string()
}

fn exchange(random: &mut Random) -> (Exchange, Value) {
    let fact = |random: &mut Random| Fact {
        done: random.below(3) > 0, already: random.below(5) == 0, text: text(random), told: some(random, 3, |_| "Told instead, line 12 of a.rs".into()),
        key: some(random, 2, |r| ["Ctrl-w L", ":terminal, Ctrl-w H", "u"][r.below(3)].into()),
        searching: false,
    };
    let long = random.below(8) == 0;
    let one = Exchange {
        asked: if random.below(5) == 0 { String::new() } else { text(random) },
        answer: if long { "because ".repeat(120) } else { text(random) },
        facts: if random.below(2) == 0 { (0..random.below(4)).map(|_| fact(random)).collect() } else { Vec::new() },
        note: some(random, 6, |_| "I'll go on when you are back."),
        offers: if random.below(3) == 0 { (0..random.below(4)).map(|_| text(random)).collect() } else { Vec::new() },
        agent_offered: random.below(5) == 0,
        phase: match random.below(7) {
            0 | 1 => Phase::Waiting,
            2 => Phase::Answering,
            3 => Phase::Stopped,
            4 => Phase::Failed(if random.below(2) == 0 { FAILURE.into() } else { text(random) }),
            _ => Phase::Idle,
        },
        can_undo: random.below(2) == 0,
        asks_first: random.below(8) == 0,
    };
    let given = json!({
        "asked": one.asked, "answer": one.answer, "note": one.note, "offers": one.offers, "agent_offered": one.agent_offered,
        "phase": match &one.phase { Phase::Failed(why) => json!({"failed": why}), other => json!(format!("{other:?}")) },
        "can_undo": one.can_undo, "asks_first": one.asks_first,
        "facts": one.facts.iter().map(|f| json!([f.done, f.already, f.text, f.told, f.key])).collect::<Vec<_>>(),
        "for_model": one.facts.iter().map(Fact::for_model).collect::<Vec<_>>(),
    });
    (one, given)
}

fn rect(random: &mut Random, size: (usize, usize)) -> ScreenRect {
    ScreenRect { x: random.below(size.0), y: random.below(size.1), width: random.below(size.0 / 2 + 1), height: random.below(size.1 / 2 + 1) }
}

fn place(rect: ScreenRect) -> [usize; 4] {
    [rect.x, rect.y, rect.width, rect.height]
}

fn asked(key: &GuideKey) -> Value {
    match key {
        GuideKey::Submit(text) => json!({"submit": text}),
        GuideKey::Offer(index) => json!({"offer": index}),
        other => json!(format!("{other:?}")),
    }
}

fn key(random: &mut Random) -> (Event, Value) {
    let codes = [
        KeyCode::Enter, KeyCode::Esc, KeyCode::Tab, KeyCode::Backspace, KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down, KeyCode::Home, KeyCode::End, KeyCode::Delete,
        KeyCode::F(3),
    ];
    let letters = ['u', 'u', '1', '2', '9', '0', 'a', ' ', 'é', '世', 'x', 'c', 'U'];
    let (code, modifiers) = match random.below(12) {
        0 => (KeyCode::Char(['c', 'C', 'u', 'w', 'a', 'j', '1'][random.below(7)]), [KeyModifiers::CONTROL, KeyModifiers::ALT, KeyModifiers::SUPER][random.below(3)]),
        1..=3 => (codes[random.below(codes.len())], if random.below(5) == 0 { KeyModifiers::SHIFT } else { KeyModifiers::NONE }),
        4 => {
            let pasted = text(random);
            return (Event::Paste(pasted.clone()), json!(["paste", pasted]));
        }
        _ => (KeyCode::Char(letters[random.below(letters.len())]), KeyModifiers::NONE),
    };
    let kind = if random.below(15) == 0 { KeyEventKind::Release } else { KeyEventKind::Press };
    (Event::Key(KeyEvent::new_with_kind(code, modifiers, kind)), json!(["key", format!("{code:?}"), modifiers.bits(), kind == KeyEventKind::Release]))
}

fn layer(seed: u64, themes: &[Theme; 2]) -> Value {
    let mut random = Random(seed + 1);
    let theme = &themes[seed as usize % 2];
    let first = size(&mut random);
    let mut size = first;
    let mut shown = Shown::default();
    let mut layer = GuideLayer::default();
    layer.still = random.below(3) == 0;
    layer.suggestions = (0..random.below(3)).map(|_| text(&mut random)).collect();
    let (still, suggestions) = (layer.still, layer.suggestions.clone());
    let mut steps = Vec::new();
    for _ in 0..14 {
        let mut step = json!({});
        match random.below(10) {
            0 | 1 => {
                let (next, given) = exchange(&mut random);
                layer.exchange = next;
                layer.asked_at = some(&mut random, 2, |_| plugins::clock());
                step["exchange"] = given;
                step["was_asked"] = json!(layer.asked_at.is_some());
            }
            2 => {
                let milliseconds = [100, 2_999, 3_000][random.below(3)];
                plugins::wait(milliseconds);
                step["wait"] = json!(milliseconds);
            }
            3 => {
                layer.has_keyboard = !layer.has_keyboard;
                step["has_keyboard"] = json!(layer.has_keyboard);
            }
            4 => {
                size = super::dialogs::size(&mut random);
                step["size"] = json!(size);
            }
            5 => {
                layer.type_text("typed é ");
                step["type"] = json!("typed é ");
            }
            _ => {
                let keys: Vec<Value> = (0..1 + random.below(5)).map(|_| {
                    let (event, name) = key(&mut random);
                    json!([name, asked(&layer.handle(&event))])
                }).collect();
                step["keys"] = json!(keys);
            }
        }
        let avoid: Vec<(ScreenRect, usize)> = (0..random.below(4)).map(|_| (rect(&mut random, size), [1, 20, 50][random.below(3)])).collect();
        layer.yields_to = if random.below(12) == 0 { vec![rect(&mut random, size)] } else { Vec::new() };
        step["avoid"] = json!(avoid.iter().map(|(rect, weight)| json!([place(*rect), weight])).collect::<Vec<_>>());
        step["yields_to"] = json!(layer.yields_to.iter().map(|rect| place(*rect)).collect::<Vec<_>>());
        let area = ScreenRect { x: 0, y: 0, width: size.0, height: size.1.saturating_sub(2) };
        let mut overlays = Vec::new();
        step["screen"] = shown.paint(size, theme, |buffer| {
            layer.draw(buffer, theme, area, &avoid);
            overlays = buffer.overlay_rects.iter().map(|rect| place(*rect)).collect();
            Ok(())
        });
        step["overlays"] = json!(overlays);
        step["rect"] = json!(place(layer.rect()));
        step["cursor"] = json!(layer.cursor());
        step["busy"] = json!(layer.busy());
        step["has_text"] = json!(layer.has_text());
        step["shown_answer"] = json!(layer.exchange.shown_answer());
        steps.push(step);
    }
    json!({"theme": seed % 2, "size": first, "still": still, "suggestions": suggestions, "steps": steps})
}

// Arrows and light

/// A page with text on some rows, for what must not hide or change any.
fn page(random: &mut Random, size: (usize, usize), theme: &Theme) -> (RenderBuffer, Vec<Value>) {
    let mut buffer = RenderBuffer::new(size.0, size.1, &theme.style);
    let mut given = Vec::new();
    for y in 0..size.1 {
        if random.below(3) == 0 {
            continue;
        }
        let (x, text) = (random.below(size.0), ["fn main() {", "    let x = 1;", "世界", "// a comment that is longer than the others are", "}"][random.below(5)]);
        let mut style = theme.style.clone();
        if random.below(3) == 0 {
            style.bg = None;
        }
        if random.below(4) == 0 {
            style.fg = theme.error_style.as_ref().and_then(|style| style.fg);
        }
        given.push(json!([x, y, text, crate::theme::recorder::style(&style)]));
        buffer.set_text(x, y, text, &style);
    }
    (buffer, given)
}

fn arrows(seed: u64, themes: &[Theme; 2]) -> Value {
    let mut random = Random(seed + 1);
    let theme = &themes[seed as usize % 2];
    let size = [(100, 30), (60, 16), (80, 24), (30, 9)][random.below(4)];
    let (mut buffer, page) = page(&mut random, size, theme);
    let wanted: Vec<Arrow> = (0..1 + random.below(4)).map(|_| {
        let target = match random.below(5) {
            0 => ScreenRect { x: random.below(size.0), y: 0, width: 1, height: size.1 - 2 },
            1 => ScreenRect { x: 0, y: random.below(size.1), width: size.0, height: 1 },
            2 => ScreenRect { x: random.below(size.0), y: random.below(size.1), width: 1, height: 1 },
            3 => ScreenRect { x: 0, y: 0, width: size.0, height: size.1 },
            _ => rect(&mut random, size),
        };
        Arrow { target, label: ["drag here", "the status line", "世界", "", "a label that is far too long for any arrow to show"][random.below(5)].into() }
    }).collect();
    let keep: Vec<ScreenRect> = (0..random.below(3)).map(|_| rect(&mut random, size)).collect();
    let used = guide_arrows::draw(&mut buffer, theme, &wanted, &keep);
    let rows: Vec<Value> = buffer.cells.chunks(size.0).map(|row| json!(cells(row))).collect();
    json!({
        "theme": seed % 2, "size": size, "page": page, "arrows": wanted.iter().map(|arrow| json!([place(arrow.target), arrow.label])).collect::<Vec<_>>(),
        "keep": keep.iter().map(|rect| place(*rect)).collect::<Vec<_>>(), "used": used.iter().map(|rect| place(*rect)).collect::<Vec<_>>(),
        "rows": rows, "styles": runs(&buffer.cells),
    })
}

/// A frame of light has another color in almost every cell. Small screens are written down, the others as a hash.
fn frame(buffer: &RenderBuffer, whole: bool) -> Value {
    let rows: Vec<Value> = buffer.cells.chunks(buffer.width).map(|row| json!([cells(row), runs(row)])).collect();
    if whole { json!(rows) } else { json!(hash(&json!(rows).to_string())) }
}

fn light(seed: u64, themes: &[Theme; 2]) -> Value {
    let mut random = Random(seed + 1);
    let whole = seed < 12;
    let theme = &themes[seed as usize % 2];
    let glow = Glow::new(theme);
    let size = if whole { (44, 12) } else { [(100, 30), (60, 16), (80, 24)][random.below(3)] };
    let (page, given) = page(&mut random, size, theme);
    let width = 22 + random.below(size.0 - 26);
    let rect = ScreenRect { x: random.below(size.0 - width), y: random.below(size.1 - 8), width, height: 6 };
    let mut covered = page.clone();
    covered.fill_rect(rect.x, rect.y, rect.width, rect.height, ' ', &Style { bg: Some(glow.surface), ..theme.style.clone() }, theme);
    let mut light = Light::default();
    light.still = random.below(5) == 0;
    let still = light.still;
    let from = some(&mut random, 1, |r| (r.below(size.0), r.below(size.1)));
    let mut steps = Vec::new();
    for _ in 0..if whole { 8 } else { 24 } {
        let milliseconds = [0, 16, 30, 50, 90, 200, 400, 1_100][random.below(8)];
        plugins::wait(milliseconds);
        let now = plugins::clock();
        let does = random.below(14);
        let mut skipped = None;
        let name = match does {
            0 | 1 => { light.wake(now); "wake" }
            2 => { light.leave(now); "leave" }
            3 => { light.typed(now); "typed" }
            4 => { light.burst(now); "burst" }
            5 => { light.snow(now); "snow" }
            6 => { skipped = Some(light.skip()); "skip" }
            7 => { light.dim_to(0.24, now); "dim" }
            8 => { light.dim_to(0.0, now); "undim" }
            _ => "nothing",
        };
        let mood = [Mood::Listening, Mood::Thinking, Mood::Quiet][random.below(3)];
        let before = light.is_waking(now) || light.is_leaving(now);
        let mut buffer = covered.clone();
        light.draw(&mut buffer, &glow, Layer { rect, before: before.then_some(&page), from }, mood, now);
        // What else shines at the same time.
        let tone = [Tone::Ember, Tone::Ash][random.below(2)];
        let target = self::rect(&mut random, size);
        let age = [0, 40, 90, 300, 610, 900][random.below(6)];
        let lit = match random.below(4) {
            0 => Some(Lit::Window(target)),
            1 => Some(Lit::Rows((target.y..(target.y + target.height).min(size.1)).map(|y| ScreenRect { x: target.x, y, width: target.width, height: 1 }).collect())),
            _ => None,
        };
        let kind = match &lit { Some(Lit::Window(_)) => "window", Some(Lit::Rows(_)) => "rows", None => "none" };
        let mut arrives = json!(null);
        if let Some(lit) = &lit {
            lit.draw(&mut buffer, &glow, tone, Duration::from_millis(age), rect);
            arrives = json!([lit.target(rect), lit.lasts().as_millis() as u64]);
            if let Some(to) = lit.target(rect) {
                guide_light::fly(&mut buffer, &glow, tone, guide_light::anchor(rect), to, age as f32 / 700.0);
            }
        }
        let points = random.below(4) == 0;
        if points {
            guide_light::point_out(&mut buffer, &glow, target, (age as f32 / 500.0).min(1.0), rect);
        }
        steps.push(json!({
            "wait": milliseconds, "do": name, "skipped": skipped, "mood": format!("{mood:?}"), "tone": format!("{tone:?}"), "lit": kind, "target": place(target), "age": age,
            "arrives": arrives, "points": points, "waking": light.is_waking(now), "leaving": light.is_leaving(now), "moves": light.moves(now), "frame": frame(&buffer, whole),
        }));
    }
    let colors = [glow.hot, glow.ember, glow.surface, glow.text()].map(|color| color.to_string());
    json!({"theme": seed % 2, "size": size, "page": given, "rect": place(rect), "from": from, "still": still, "colors": colors, "whole": whole, "steps": steps})
}

// The way back

/// Edits, undos and redos on several branches, and the way from the last state to every other one.
fn undo_ways(seed: u64) -> Value {
    let mut random = Random(seed + 1);
    let mut buffer = Buffer::new(None, "one\ntwo\n".into());
    let cursor = CursorSnapshot::new(0, 0, 0);
    let mut steps = Vec::new();
    for number in 0..14 {
        let step = match random.below(9) {
            0..=4 => {
                buffer.undo_history.begin_transaction(format!("edit {number}"), cursor);
                buffer.apply_transactional_replacement(TextRange::insertion(TextPosition::new(0, 0)), &format!("{number}"));
                buffer.undo_history.commit_transaction(cursor);
                json!({"insert": format!("{number}")})
            }
            5 | 6 => json!({"undo": buffer.replay(HistoryDirection::Undo).is_some()}),
            7 => json!({"redo": buffer.replay(HistoryDirection::Redo).is_some()}),
            _ => json!({"next_branch": buffer.undo_history.select_next_branch()}),
        };
        let history = &buffer.undo_history;
        let ids: Vec<String> = history.undo_tree().iter().map(|entry| entry.transaction_id.clone()).collect();
        let number_of = |id: &str| ids.iter().position(|other| other == id);
        let about = |id: Option<&str>| {
            let way = history.way_to(id).map(|(direction, count)| json!([if matches!(direction, HistoryDirection::Undo) { "Undo" } else { "Redo" }, count]));
            json!([way, history.first_change_since(id).map(|change| number_of(&change.id))])
        };
        let mut ways = vec![about(None)];
        ways.extend(ids.iter().map(|id| about(Some(id))));
        steps.push(json!({"step": step, "at": history.current_index(), "ways": ways, "unknown": about(Some("no such change"))}));
    }
    json!({"steps": steps})
}

/// Splits, sizes and closed windows, then back to an arrangement from before. Windows are named by when they opened.
fn arrangement(seed: u64) -> Value {
    let mut random = Random(seed + 1);
    let size = [(80, 24), (120, 40), (30, 10)][seed as usize % 3];
    let mut manager = WindowManager::new(0, size);
    let mut seen: Vec<WindowId> = Vec::new();
    let mut steps = Vec::new();
    let mut saved = manager.arrangement();
    let mut shape = manager.shape();
    for step in 0..24 {
        let count = manager.window_count();
        let direction = super::editing::DIRECTIONS[random.below(4)];
        let does = match random.below(13) {
            0 | 1 if count < 7 => { manager.split_horizontal(step); json!(["split_horizontal", step]) }
            2 | 3 if count < 7 => { manager.split_vertical(step); json!(["split_vertical", step]) }
            4 | 5 => { manager.close_window(); json!(["close_window"]) }
            6 => { manager.move_window_to_edge(direction); json!(["move_window_to_edge", direction]) }
            7 => { manager.resize_window(direction, 3); json!(["resize_window", direction, 3]) }
            8 => {
                let window = manager.active_window_mut().unwrap();
                (window.wrap, window.vleft, window.skipcol) = (!window.wrap, step, step + 1);
                json!(["wrap", step])
            }
            9 => { saved = manager.arrangement(); shape = manager.shape(); json!(["save"]) }
            10 | 11 => {
                // Some closed windows can come back, with a buffer that has another place now.
                let closed: HashMap<WindowId, usize> =
                    seen.iter().enumerate().filter(|_| random.below(3) > 0).map(|(index, id)| (*id, 50 + index)).collect();
                let mut known: Vec<usize> = closed.values().map(|index| index - 50).collect();
                known.sort();
                json!(["restore", known, manager.restore_arrangement(&saved, &closed).is_some()])
            }
            _ => { let index = random.below(count); manager.set_active(index); json!(["set_active", index]) }
        };
        let windows: Vec<Value> = manager.windows().iter().map(|window| {
            let first = seen.iter().position(|id| *id == window.id).unwrap_or_else(|| { seen.push(window.id); seen.len() - 1 });
            json!([first, window.buffer_index, [window.position.x, window.position.y], window.size, window.active, window.wrap, window.vleft, window.skipcol])
        }).collect();
        let mut dividers: Vec<(usize, usize, usize, usize)> = (0..size.0).flat_map(|x| (0..size.1).map(move |y| (x, y)))
            .filter_map(|(x, y)| Some(manager.divider_span(&manager.divider_at_position(x, y)?)?.cells())).collect();
        dividers.sort();
        dividers.dedup();
        steps.push(json!({"do": does, "windows": windows, "active": manager.active_window_id(), "as_saved": manager.shape() == shape, "dividers": dividers}));
    }
    json!({"size": size, "steps": steps})
}

// Definitions by name

fn definition(found: &NamedDefinition) -> Value {
    json!([found.name, found.line, found.column, found.lines, found.exact])
}

fn named_definitions(folder: &Path) -> anyhow::Result<Vec<Value>> {
    let registry = LanguageRegistry::bundled();
    let mut files = SAMPLES.to_vec();
    files.extend([("real/main.rs", "rust"), ("real/bench.py", "python"), ("real/dashboard.lua", "lua"), ("real/install.sh", "bash")]);
    let mut rows = Vec::new();
    for (file, language) in files {
        let source = read(folder, file)?;
        let mut names: Vec<String> = Vec::new();
        for word in source.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-')).filter(|word| word.len() > 1 && !word.starts_with(|c: char| c.is_numeric())) {
            if !names.iter().any(|name| name == word) {
                names.push(word.to_string());
            }
        }
        let mut wanted = Vec::new();
        for name in names {
            let ask = |name: &str| definitions_named(&registry, language, &source, name).map(|found| found.iter().map(definition).collect::<Vec<_>>());
            // Most words are the name of nothing.
            if let Some(found) = ask(&name).filter(|found| !found.is_empty()) {
                let part = name.split(['_', '-']).next().unwrap_or_default().to_string();
                let spoken = name.replace(['_', '-'], " ").to_uppercase();
                wanted.push(json!([name, found, [json!([part, ask(&part)]), json!([spoken, ask(&spoken)])]]));
            }
            if wanted.len() >= 25 {
                break;
            }
        }
        let none = ["", " _ ", "nothing_like_this"].map(|name| definitions_named(&registry, language, &source, name).map(|found| found.len()));
        rows.push(json!({"file": file, "language": language, "wanted": wanted, "none": none}));
    }
    Ok(rows)
}

const PROJECT: [(&str, &str); 15] = [
    ("src/main.rs", "mod a;\nfn main() { save_file(); }\n"), ("src/a.rs", "pub fn save_file() {}\npub struct SaveFile;\nfn other_save_file() {}\n"),
    ("src/deep/down/b.rs", "// save_file is only mentioned here\n"), ("src/deep/c.rs", "fn save_file() {}\nfn main() {}\n"), ("tests/it.rs", "fn main() {}\nfn save_file() {}\n"),
    ("examples/show.rs", "fn main() {}\n"), ("tool.py", "class SaveFile:\n    def save_file(self):\n        pass\n\ndef main():\n    pass\n"),
    ("web/app.js", "function saveFile() {}\nfunction main() {}\n"), ("web/app.test.ts", "function saveFile(): void {}\n"), ("script", "#!/usr/bin/env bash\nmain() { :; }\nsave-file() { :; }\n"),
    ("notes.md", "# main\n\nsave_file\n"), ("ignored/x.rs", "fn main() {}\n"), (".gitignore", "ignored/\n"), (".hidden.rs", "fn main() {}\n"), ("src/größe.rs", "fn größe() {}\nfn main2() {}\n"),
];

/// A project in a folder of its own. The files that define a name come back with their paths inside it.
fn defining_files() -> anyhow::Result<Vec<Value>> {
    let folder = tempfile::tempdir()?;
    let root = folder.path().canonicalize()?;
    for (name, text) in PROJECT {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, text)?;
    }
    anyhow::ensure!(std::process::Command::new("git").args(["init", "-q"]).current_dir(&root).status()?.success(), "git init");
    let registry = LanguageRegistry::bundled();
    let mut rows = vec![json!({"files": PROJECT})];
    for from in ["src/main.rs", "src/deep/c.rs", "tests/it.rs", "web/app.js", "tool.py", "not/there.rs"] {
        for wanted in ["main", "save_file", "saveFile", "save file", "SaveFile", "größe", "GRÖSSE", "other", "nothing", "", "a.*"] {
            let found = files_defining(&root, &root.join(from), &registry, wanted, &AtomicBool::new(false));
            let found: Vec<_> = found.iter().map(|path| path.strip_prefix(&root).unwrap_or(path).to_string_lossy().into_owned()).collect();
            rows.push(json!({"from": from, "wanted": wanted, "found": found}));
        }
    }
    let stopped = files_defining(&root, &root.join("src/main.rs"), &registry, "main", &AtomicBool::new(true));
    rows.push(json!({"stopped": stopped.len()}));
    Ok(rows)
}
