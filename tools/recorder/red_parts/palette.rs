//! Asks red's command palette, command completion and shortcut lists, for `red/commands/fixtures` and `red/ui/fixtures`.
//! Part of `tools/recorder`, not of red. `setup` puts it at `src/recorder/palette.rs`, where it can ask private code.
use std::path::Path;

use serde_json::{json, Value};

use super::{lines, Random};
use crate::action::{Action, KeyAction, Keys};
use crate::command_completion::{complete, CompletionDirection};
use crate::command_palette::*;
use crate::config::{Config, EditingModel};
use crate::editing::Mode;
use crate::plugin::{CommandMetadata, RegisteredPluginCommand};
use crate::ui::{common_shortcut_entries, picker_reference_actions, prompt_reference_actions, surface_reference_actions, ShortcutEntry};

/// Files to complete. Paths are relative, so the port reads the same ones from its fixtures.
const FILES: [&str; 9] = ["alpha.rs", "alpha beta.md", "Alpha.txt", ".hidden", "folder/inner.rs", "folder/deep/x", "folder two/y", "世界.md", "naïve"];
const FOLDER: &str = "red/commands/fixtures/files";

pub fn run(root: &Path) -> anyhow::Result<()> {
    let commands = root.join("red/commands/fixtures");
    for base in [commands.join("files"), Path::new(FOLDER).to_path_buf()] {
        for file in FILES {
            let path = base.join(file);
            std::fs::create_dir_all(path.parent().unwrap())?;
            std::fs::write(path, "")?;
        }
    }
    std::fs::write(commands.join("palette.jsonl"), lines((0..16).map(palette)))?;
    std::fs::write(commands.join("completion.jsonl"), lines((0..500).map(completion)))?;
    std::fs::write(root.join("red/ui/fixtures/shortcut_catalog.jsonl"), lines(catalog()))?;
    Ok(())
}

/// Red's commands that the port doesn't have yet: Flare (W34 in CATCHUP.md) and terminals (W26). The palette is asked
/// without them and their keys, and the test compares everything else.
const LATER: [&str; 3] = ["editor.guide", "terminal.new", "terminal.toggle"];

fn here(keys: &Keys, plugins: &[RegisteredPluginCommand]) -> Vec<CommandPaletteEntry> {
    let mut found = entries(keys, plugins);
    let all = found.len();
    found.retain(|entry| !LATER.contains(&entry.id.as_str()));
    assert_eq!(all, found.len() + LATER.len());
    found
}

fn some<T>(random: &mut Random, one_in: usize, value: impl FnOnce(&mut Random) -> T) -> Option<T> {
    (random.below(one_in) == 0).then(|| value(random))
}

const NAMES: [&str; 12] = ["ZapTheLine", "LspDoctor", "todo", "HTMLPreview", "w", "write", "my-command", "Größe", "x2Y", "AgentNew", "fmt", "learn"];

fn plugins(random: &mut Random) -> Vec<RegisteredPluginCommand> {
    let mut names: Vec<&str> = NAMES.to_vec();
    (0..random.below(7))
        .map(|_| {
            let name = names.remove(random.below(names.len())).to_string();
            let choices = [vec!["one", "two", "other"], vec!["世界", "alpha"], vec!["b", "a", "b"]];
            RegisteredPluginCommand {
                name,
                plugin: ["tools", "Git", "agent"][random.below(3)].into(),
                metadata: CommandMetadata {
                    title: some(random, 2, |r| ["Zap", "Ünique title", "Jobs"][r.below(3)].into()),
                    category: some(random, 2, |r| ["Edit", "A category with a very long name", "Git", "世界"][r.below(4)].into()),
                    description: some(random, 2, |_| "What it does".into()),
                    aliases: some(random, 2, |_| vec!["zip".into(), "zoom in".into()]).unwrap_or_default(),
                    visible: random.below(5) > 0,
                    arguments: random.below(3) > 0,
                    completions: (0..random.below(3)).map(|_| choices[random.below(3)].iter().map(|word| word.to_string()).collect()).collect(),
                    ..Default::default()
                },
            }
        })
        .collect()
}

fn plugin(command: &RegisteredPluginCommand) -> Value {
    let about = &command.metadata;
    json!({
        "name": command.name, "plugin": command.plugin, "title": about.title, "category": about.category, "description": about.description,
        "aliases": about.aliases, "visible": about.visible, "arguments": about.arguments, "completions": about.completions,
    })
}

fn action(action: &Action) -> Value {
    serde_json::to_value(action).unwrap_or_else(|_| json!({"debug": format!("{action:?}")}))
}

/// Settings with a few key bindings on top of red's own, as text, so that the port reads them itself.
fn settings(random: &mut Random, plugins: &[RegisteredPluginCommand]) -> String {
    let mut actions: Vec<Action> = here(&Keys::default(), plugins).into_iter().map(|entry| entry.action).collect();
    actions.extend([Action::MoveDown, Action::Undo, Action::EnterMode(Mode::Normal), Action::MoveToTop]);
    let one = |random: &mut Random| loop {
        let value = action(&actions[random.below(actions.len())]);
        if let Ok(value) = toml::Value::try_from(value) {
            return value;
        }
    };
    let mut keys = toml::Table::new();
    for mode in ["normal", "insert", "visual", "visual_line", "visual_block", "command"] {
        let mut table = toml::Table::new();
        for _ in 0..random.below(7) {
            let key = ["X", "Ctrl-x", " ", "F3", "g", "é", "Q", "Alt-1", "z", "Enter"][random.below(10)];
            let value = match random.below(5) {
                0 => toml::Value::Array((0..1 + random.below(3)).map(|_| one(random)).collect()),
                1 => {
                    let mut inner = toml::Table::new();
                    for _ in 0..1 + random.below(3) {
                        let below = ["a", "B", "Ctrl-w", " ", "g"][random.below(5)];
                        inner.insert(below.into(), one(random));
                    }
                    toml::Value::Table(inner)
                }
                _ => one(random),
            };
            table.insert(key.into(), value);
        }
        if !table.is_empty() {
            keys.insert(mode.into(), toml::Value::Table(table));
        }
    }
    let mut whole = toml::Table::new();
    whole.insert("keys".into(), toml::Value::Table(keys));
    toml::to_string(&whole).unwrap()
}

fn shortcut(entry: &ShortcutEntry) -> Value {
    json!([entry.group, entry.key, entry.label, entry.description, entry.target.as_ref().map(|target| format!("{target:?}"))])
}

/// The hints after each prefix of the keys, in the order of the prefixes.
fn hints(prefix: &mut Vec<String>, keys: &std::collections::HashMap<String, KeyAction>, out: &mut Vec<Value>) {
    let found: Vec<Value> = keymap_hints(prefix, keys).into_iter().map(|hint| json!([hint.key, hint.label, hint.is_group])).collect();
    out.push(json!([prefix, found]));
    let mut nested: Vec<_> = keys.iter().filter_map(|(key, action)| match action {
        KeyAction::Nested(inner) => Some((key, inner)),
        _ => None,
    }).collect();
    nested.sort_by_key(|(key, _)| *key);
    for (key, inner) in nested {
        prefix.push(if key == " " { "Space".into() } else { key.clone() });
        hints(prefix, inner, out);
        prefix.pop();
    }
}

const QUERIES: [&str; 20] = [
    "", "s", "sa", "save", "split window", "Ctrl-w", "Space f", "space", ":w", ":wr file", "git", "jobs", "zip", "世界", "Zap", "lsp st", "xyz", "pick", "E", "ALL",
];

fn palette(seed: u64) -> Value {
    let random = &mut Random(seed * 7919 + 1);
    let (plugins, text) = if seed == 0 { (Vec::new(), String::new()) } else { let plugins = plugins(random); let text = settings(random, &plugins); (plugins, text) };
    let mut config = match Config::from_user_toml_with_overrides(&text, &[]) {
        Ok(config) => config,
        Err(error) => return json!({"settings": text, "error": error.to_string()}),
    };
    let normal = &mut config.keys.normal;
    assert_eq!(normal.remove("Alt-g"), Some(KeyAction::Single(Action::Guide)));
    let Some(KeyAction::Nested(windows)) = normal.get_mut("Ctrl-w") else { panic!("Ctrl-w has no keys") };
    assert_eq!(windows.remove("t"), Some(KeyAction::Single(Action::ToggleTerminal)));
    let found = here(&config.keys, &plugins);
    let items = picker_items(&found);
    let scores: Vec<Value> = QUERIES.iter().map(|query| {
        let hits: Vec<Value> = items.iter().enumerate().filter_map(|(at, item)| filter_score(item, query).map(|score| json!([at, score]))).collect();
        json!([query, hits])
    }).collect();
    let mut after = Vec::new();
    for keys in [&config.keys.normal, &config.keys.insert, &config.keys.visual, &config.keys.visual_line, &config.keys.visual_block, &config.keys.command] {
        hints(&mut Vec::new(), keys, &mut after);
    }
    let modes = [None, Some(Mode::Normal), Some(Mode::Insert), Some(Mode::Visual), Some(Mode::VisualLine), Some(Mode::VisualBlock), Some(Mode::Command), Some(Mode::Search)];
    json!({
        "settings": text, "plugins": plugins.iter().map(plugin).collect::<Vec<_>>(),
        "entries": found.iter().map(|entry| json!([entry.id, entry.title, entry.category, entry.description, entry.colon, entry.aliases, entry.shortcuts, action(&entry.action)])).collect::<Vec<_>>(),
        "items": items, "scores": scores, "hints": after,
        "shortcuts": modes.map(|mode| json!([mode.map(|mode| format!("{mode:?}")), shortcut_entries(&config.keys, &plugins, mode).iter().map(shortcut).collect::<Vec<_>>()])),
        "names": colon_completion_names(&plugins, EditingModel::default()).into_iter().filter(|name| *name != "terminal").collect::<Vec<_>>(),
    })
}

const STARTS: [&str; 44] = [
    "", " ", "w", "wr", "wq", "e ", "edit ", "e", "w ", "write! ", "sav", "saveas ", "sp ", "vs ", "set ", "set re", "set no", "se ", "syntax ", "syn a", "ft ", "ft ru", "languages ", "lang", "Copilot ", "Copilot s",
    "bufdo ", "bufdo w", "bufdo e ", "%bufdo ", "1,3bufdo set ", "2bufdo  ", "bufd", "InlineHistoryExport ", "todo ", "todo one ", "fmt a", "my-command ", "LspDoctor ", "x2Y ", "Lsp", "q", "zzz ", "HTMLPreview o",
];

/// Without a path in the fixtures, completing a file would list the folder that red happens to run in.
fn leaves_the_fixtures(line: &str) -> bool {
    let files = ["edit", "write", "saveas", "file", "new", "vnew", "split", "sp", "vsplit", "vs", "InlineHistoryExport"];
    let takes_file = |word: &str| {
        let found = crate::command::parse(BUILTIN_COLON_COMMANDS, word.trim_end_matches('!'));
        files.contains(&found.as_ref().and_then(|found| found.commands.first()).map_or(word, |name| name.as_str()))
    };
    let mut parts = line.split_inclusive(char::is_whitespace);
    parts.any(|word| word.ends_with(char::is_whitespace) && takes_file(word.trim())) && !line.contains(&format!("{FOLDER}/"))
}

fn completion(seed: u64) -> Value {
    (0..).map(|again| completion_session(seed * 104_729 + again * 7_000_003 + 3)).find_map(|session| session).unwrap()
}

fn completion_session(seed: u64) -> Option<Value> {
    let random = &mut Random(seed);
    let plugins = plugins(random);
    let mut line = STARTS[random.below(STARTS.len())].to_string();
    if random.below(2) == 0 && line.ends_with(' ') {
        line.push_str(FOLDER);
        line.push_str(["", "/", "/a", "/al", "/alpha ", "/folder", "/folder/", "/.", "/世", "/none/", "/folder/deep/"][random.below(11)]);
    }
    if leaves_the_fixtures(&line) {
        return None;
    }
    let (mut state, mut steps) = (None, Vec::new());
    let start = line.clone();
    for _ in 0..1 + random.below(7) {
        // Typing ends the round, as in the editor.
        if random.below(6) == 0 {
            line.push_str([" ", "a", "/", "f"][random.below(4)]);
            if leaves_the_fixtures(&line) {
                return None;
            }
            state = None;
            steps.push(json!(["type", line]));
            continue;
        }
        let forward = random.below(3) > 0;
        let direction = if forward { CompletionDirection::Next } else { CompletionDirection::Previous };
        complete(&mut state, &mut line, direction, &plugins, EditingModel::default(), |fragment| {
            ["rust", "ruby", "yaml", "auto"].into_iter().filter(|name| name.starts_with(fragment)).map(str::to_string).collect()
        }, || ["rust-analyzer", "ruff"].map(str::to_string).into());
        // A bare `w` lists files too, but those of the current folder aren't the same everywhere.
        let rest = line.replace(FOLDER, "");
        let own = |word: &str| std::fs::read_dir(".").unwrap().flatten().any(|entry| entry.file_name() == word.trim_end_matches('/'));
        if rest.split(' ').any(|word| !word.is_empty() && own(word)) {
            return None;
        }
        steps.push(json!([if forward { "next" } else { "previous" }, line]));
    }
    Some(json!({"plugins": plugins.iter().map(plugin).collect::<Vec<_>>(), "start": start, "steps": steps}))
}

/// The common entries include those of completion, which are private.
fn catalog() -> Vec<Value> {
    let mut all: Vec<Value> = ["SCROLLBACK", "SCROLLBACK NORMAL", "NAV", "NORMAL", "VISUAL", "INSERT", "SEARCH", "other"]
        .iter().map(|mode| json!(["surface", mode, surface_reference_actions(mode)])).collect();
    for mode in [Mode::Normal, Mode::Insert, Mode::Visual, Mode::VisualLine, Mode::VisualBlock, Mode::Search, Mode::Command] {
        all.push(json!(["prompt", format!("{mode:?}"), prompt_reference_actions(mode)]));
    }
    all.push(json!(["picker", null, picker_reference_actions()]));
    all.push(json!(["common", null, common_shortcut_entries().iter().map(shortcut).collect::<Vec<_>>()]));
    all
}
