//! Writes down how red reads configs, for `red/config/fixtures`. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/recorder/config.rs`, where it can ask private code.
//! A config is written down as the settings that differ from red's own, each with its path.
use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

use super::lines;
use crate::action::Action;
use crate::config::{Config, KeyAction, LoadedConfig};

type Settings = BTreeMap<String, Value>;

const DEFAULTS: &str = crate::assets::DEFAULT_CONFIG;

/// Values of every type. A setting accepts some of them.
const VALUES: [&str; 12] =
    ["true", "0", "7", "-1", "1.5", "''", "'no such value'", "[]", "['a', 'b']", "[1, 'a']", "{}", "{ a = 1 }"];

/// Whole files, for what one setting at a time doesn't show.
const FILES: [&str; 44] = [
    "",
    "  \n# only a comment\n",
    "theme = ",
    "theme = 'a'\ntheme = 'b'\n",
    "x = 1\n\n[agent\n",
    "\u{feff}wrap = false\n",
    "wrap = false\r\nscrolloff = 3\r\n",
    "no_such_setting = 1\nwrap = false\n",
    "wrap = 'yes'\nscrolloff = 3\n",
    "[search]\nignorecase = 'x'\nsmartcase = false\nnope = 1\n",
    "[keys.normal]\nj = 'MoveUp'\n",
    "[keys.normal]\nj = 'NoSuchAction'\nk = 'MoveDown'\n",
    "[keys.normal]\nj = 5\nk = []\n",
    "[keys.normal]\nj = ['MoveUp', 'MoveDown']\nk = ['MoveUp', 'Nope']\n",
    "[keys.normal]\nj = { EnterMode = 'Insert' }\nk = { EnterMode = 'Nope' }\n",
    "[keys.normal]\n'x' = { PluginCommand = 'a' }\n'y' = { PluginCommand = 5 }\n",
    "[keys.normal.g]\ng = 'MoveUp'\nz = 'MoveDown'\n",
    "[keys.normal.g]\ng = { q = 'MoveUp' }\n",
    "[keys.normal.j]\na = 'MoveUp'\n",
    "[keys.normal]\ng = 'MoveUp'\n",
    "[keys]\nnormal = 5\n",
    "[keys]\nnope = { a = 'MoveUp' }\n",
    "keys = 'x'\n",
    "[keys.insert]\n'Ctrl-x' = 'MoveUp'\n[keys.visual]\nx = 'Nope'\n",
    "[keys.normal.' ']\nq = 'Save'\nw = { a = 'Save', b = 'Nope' }\n",
    "[plugins]\nagent = 5\n",
    "[plugins]\nmine = 'no/such/file.lua'\n",
    "disabled_plugins = ['agent']\n",
    "disabled_plugins = ['no such plugin']\ndisable_ai = true\n",
    "[plugin_permissions.a]\nprocess = 'x'\n",
    "[plugin_permissions.a]\nprocess = true\ninherit_env = ['A']\n",
    "[plugin_config.a]\nx = 1\ny = { z = [1, 2.5, true, 'a'] }\n",
    "[agent]\nadapter = 'nope'\n",
    "[agent]\nnope = 1\n",
    "[lsp]\nenabled = 'x'\n",
    "[lsp]\nformat_on_save = true\n",
    "[lsp]\nformat_on_save = true\n[formatting]\non_save = false\n",
    "[lsp.servers.mine]\ncommand = 'mine'\nargs = ['a']\nlanguage_id = 'x'\nfile_extensions = ['x']\n",
    "[lsp.servers.mine]\nargs = 5\n[lsp.servers.rust]\ncommand = 'other'\n",
    "[languages.mine]\nextensions = ['m']\ntabstop = 3\n[languages.mine.lsp]\ncommand = 'm'\n",
    "[languages.mine]\nextensions = 5\n[languages.other]\nnope = 1\n",
    "[matchit]\npairs = [['a', 'b']]\n[matchit.languages.x]\ngroups = 5\n",
    "[[filetypes.rules]]\nfiletype = 'x'\npattern = '*.x'\n[filetypes.preferences]\ncpp = 'c'\n",
    "[statusline]\nleft = ['mode', 'nope']\nright = []\n[statusline.icons]\nstyle = 'nope'\n",
];

/// Values that a conversion to JSON would change, lists in place of tables, and bindings left over from a
/// table with a mistake in it. The key of normal mode says which kind of binding to write down.
const LEFTOVERS: [(&str, &[&str], &str); 22] = [
    ("[keys.normal.j]\nSaveAs = nan\n", &[], "j"),
    ("[keys.normal.j]\nSaveAs = inf\n", &[], "j"),
    ("[keys.normal.j]\nSaveAs = 1979-05-27\n", &[], "j"),
    ("", &["keys.normal.j.SaveAs=inf"], "j"),
    ("[[filetypes.rules]]\nfiletype = inf\npattern = '*'\n", &[], ""),
    ("[[filetypes.rules]]\nfiletype = 'x'\npattern = nan\n", &[], ""),
    ("[filetypes.preferences]\ncpp = 1979-05-27\n", &[], ""),
    ("[lsp.servers.mine]\ncommand = 'mine'\ndocuments = [{ language_id = inf, extensions = ['x'] }]\n", &[], ""),
    ("theme = inf\n", &[], ""),
    ("[plugin_config.a]\nx = nan\ny = 1979-05-27\n", &[], ""),
    ("[keys.normal]\nQ = { SaveAs = 'Undo', b = 0 }\n", &[], "Q"),
    ("[keys.normal]\nQ = { SaveAs = 'Undo' }\n", &[], "Q"),
    ("[keys.normal]\nQ = { SaveAs = 'Undo', b = 'Undo' }\n", &[], "Q"),
    ("[keys.normal]\nQ = { EnterMode = 'Insert', b = 0 }\n", &[], "Q"),
    ("[keys.normal]\nQ = { a = 'Undo', b = 0 }\n", &[], "Q"),
    ("[keys.normal]\nQ = { MoveTo = [1, 2], b = 0, c = 'Undo' }\n", &[], "Q"),
    ("search = [false]\n", &[], ""),
    ("search = [false, true]\n", &[], ""),
    ("search = ['x']\n", &[], ""),
    ("plugin_permissions.x = [['git']]\n", &[], ""),
    ("plugin_permissions.x = [true]\n", &[], ""),
    ("statusline = [['mode']]\n", &[], ""),
];

/// Groups on a key that has a single action. Rust red 0.17.0 ends when a mistake stands next to a valid action, and
/// red.patch makes it report the mistake.
const GROUPS: [&str; 7] = [
    "[keys.normal]\nj = { a = 'MoveUp', b = 'Nope' }\n",
    "[keys.normal]\nj = { a = 'Nope', b = 'MoveUp' }\n",
    "[keys.normal]\nj = { a = 'Nope' }\n",
    "[keys.normal]\nj = { a = { c = 'MoveUp', d = 'Nope' }, b = 'MoveDown' }\n",
    "[keys.normal]\nj = { a = 'MoveUp', b = 'MoveDown' }\n",
    "[keys.normal]\nj = { a = { c = 'MoveUp' }, b = 5 }\nk = 'Nope'\n",
    "[keys.normal]\ni = { a = 'MoveUp', b = 'Nope' }\n",
];

/// What `-c` can say, right and wrong.
const OVERRIDES: [&[&str]; 40] = [
    &["theme=onedark"], &["theme='onedark'"], &["theme = \"one dark\""], &["wrap=false"], &["wrap=no"], &["wrap"], &[""],
    &["  "], &["="], &["=x"], &["wrap="], &["scrolloff=3", "scrolloff=5"], &["scrolloff=-1"], &["scrolloff=1.5"],
    &["them=x"], &["serach.ignorecase=true"], &["search.ignorecse=true"], &["search.nope.deeper=true"], &["zzzzzzzzzz=1"],
    &["search.ignorecase=true", "search.smartcase=nope"], &["[search]\nignorecase = true\nsmartcase = false"],
    &["search={ignorecase=true}"], &["keys.normal.j=MoveUp"], &["keys.normal.j=Nope"], &["keys.normal.g.g=MoveUp"],
    &["agent.command=x"], &["agent.nope=x"], &["lsp.format_on_save=true"], &["lsp.servers.mine.command=x"],
    &["lsp.servers.mine={command='x', file_extensions=['x']}"], &["languages.rust.tabstop=2"], &["languages.rust.nope=2"],
    &["statusline.left=['mode']"], &["statusline.left=mode"], &["a.b=1"], &["\"quoted key\"=1"], &["theme='it''s'"],
    &["theme=it's"], &["theme=\"it's\"", "nope=\"it's\""], &["disabled_plugins=['agent']"],
];

/// Actions as configs, plugins and sessions write them.
const ACTIONS: [&str; 26] = [
    "\"MoveUp\"", "\"Nope\"", "\"\"", "5", "null", "[]", "{}", "{\"EnterMode\":\"Insert\"}", "{\"EnterMode\":\"Nope\"}",
    "{\"EnterMode\":5}", "\"EnterMode\"", "{\"MoveUp\":null}", "{\"MoveUp\":1}", "{\"MoveUp\":null,\"MoveDown\":null}",
    "{\"MoveTo\":[1,2]}", "{\"MoveTo\":[1]}", "{\"MoveTo\":[1,2,3]}", "{\"MoveTo\":\"x\"}", "{\"GoToLine\":3}",
    "{\"GoToLine\":-3}", "{\"PluginCommand\":\"x\"}", "{\"Print\":\"a \\\"b\\\"\"}", "{\"ScrollLineUp\":null}",
    "[\"MoveUp\",\"MoveDown\"]", "{\"a\":\"MoveUp\",\"b\":{\"c\":\"MoveDown\"}}", "\"moveup\"",
];

pub fn run(folder: &Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    let default = settings(&Config::load_user_toml("", Path::new("config.toml"), &[])?.config)?;
    let write = |name: &str, text: String| std::fs::write(folder.join(name), text);
    write("default.json", format!("{}\n", serde_json::to_string_pretty(&default)?))?;
    write("files.jsonl", lines(FILES.iter().map(|file| answer(&default, file, &[]))))?;
    write("overrides.jsonl", lines(OVERRIDES.iter().map(|flags| answer(&default, "wrap = true\n", flags))))?;
    write("leftovers.jsonl", lines(LEFTOVERS.iter().map(|(file, flags, _)| answer(&default, file, flags))))?;
    write("binding_kinds.jsonl", lines(LEFTOVERS.iter().filter(|(_, flags, key)| !key.is_empty() && flags.is_empty()).map(
        |(file, _, key)| json!({"file": file, "key": key, "kind": binding_kind(file, key)}),
    )))?;
    write("groups.jsonl", lines(GROUPS.iter().map(|file| answer(&default, file, &[]))))?;
    write("settings.jsonl", lines(single_settings(&default)))?;
    write("actions.jsonl", lines(ACTIONS.iter().map(|text| {
        let action = serde_json::from_str::<Action>(text);
        let binding = serde_json::from_str::<KeyAction>(text);
        json!({
            "json": text,
            "action": action.as_ref().ok(),
            "error": action.err().map(|error| error.to_string()),
            "binding": binding.as_ref().ok(),
            "binding_error": binding.err().map(|error| error.to_string()),
        })
    })))?;
    // The user's own config, only on their computer. Nothing of it gets committed.
    if let Some(own) = std::env::var_os("RED_OWN_CONFIG") {
        let text = std::fs::read_to_string(&own)?;
        std::fs::write(".rust/own-config.json", format!("{}\n", answer(&default, &text, &[])))?;
    }
    Ok(())
}

/// A single action and a group of keys can look the same as JSON.
fn binding_kind(file: &str, key: &str) -> &'static str {
    let config = Config::load_user_toml(file, Path::new("config.toml"), &[]).unwrap().config;
    match config.keys.normal.get(key) {
        None => "none",
        Some(KeyAction::None) => "None",
        Some(KeyAction::Single(_)) => "Single",
        Some(KeyAction::Multiple(_)) => "Multiple",
        Some(KeyAction::Nested(_)) => "Nested",
        Some(KeyAction::Repeating(..)) => "Repeating",
    }
}

/// Every setting that red's own config or a type names, with a value of every type and with a typing mistake.
fn single_settings(default: &Settings) -> Vec<Value> {
    let own: toml::Value = DEFAULTS.parse().unwrap();
    let mut paths = std::collections::BTreeSet::new();
    for path in default.keys().map(|path| serde_json::from_str::<Vec<String>>(path).unwrap()) {
        // One is enough of what has names of its own.
        let named = ["keys", "plugins", "plugin_config", "languages", "plugin_permissions"].contains(&path[0].as_str());
        if !named && !path.iter().any(|part| part == "servers") {
            paths.insert(path);
        }
    }
    collect(&own, &mut Vec::new(), &mut paths);
    let quoted = |path: &[String]| path.iter().map(|part| format!("'{part}'")).collect::<Vec<_>>().join(".");
    let mut answers = Vec::new();
    for path in paths {
        for value in VALUES {
            answers.push(answer(default, &format!("{} = {value}\n", quoted(&path)), &[]));
        }
        let mut wrong = path.clone();
        let last = wrong.last_mut().unwrap();
        last.pop();
        answers.push(answer(default, &format!("{} = 1\n", quoted(&wrong)), &[]));
        let flag = format!("{}=1", wrong.join("."));
        answers.push(answer(default, "", &[&flag]));
    }
    answers
}

fn collect(value: &toml::Value, path: &mut Vec<String>, paths: &mut std::collections::BTreeSet<Vec<String>>) {
    let skipped = ["keys", "plugins", "plugin_config", "languages", "plugin_permissions", "servers"];
    let Some(table) = value.as_table() else {
        paths.insert(path.clone());
        return;
    };
    for (key, value) in table.iter().filter(|(key, _)| !skipped.contains(&key.as_str())) {
        path.push(key.clone());
        collect(value, path, paths);
        path.pop();
    }
}

fn answer(default: &Settings, file: &str, flags: &[&str]) -> Value {
    let flags: Vec<String> = flags.iter().map(|flag| flag.to_string()).collect();
    let mut answer = json!({"file": file});
    if !flags.is_empty() {
        answer["flags"] = json!(flags);
    }
    match Config::load_user_toml(file, Path::new("config.toml"), &flags) {
        Ok(loaded) => describe(&mut answer, default, &loaded),
        Err(error) => answer["error"] = json!(error.to_string()),
    }
    answer
}

fn describe(answer: &mut Value, default: &Settings, loaded: &LoadedConfig) {
    let now = settings(&loaded.config).unwrap();
    let mut changes: Settings = now.iter().filter(|(path, value)| default.get(*path) != Some(value)).map(|(path, value)| (path.clone(), value.clone())).collect();
    changes.extend(default.keys().filter(|path| !now.contains_key(*path)).map(|path| (path.clone(), json!({"gone": true}))));
    answer["recovery"] = json!(format!("{:?}", loaded.recovery));
    answer["diagnostics"] = json!(loaded.diagnostics.iter().map(|one| json!([one.format(), one.span])).collect::<Vec<_>>());
    // A file that red refuses changes hundreds of settings, always the same ones.
    answer["changes"] = if changes.len() > 60 { json!(changes.len()) } else { json!(changes) };
}

/// All values by path. Tables without entries count as values.
fn settings(config: &Config) -> anyhow::Result<Settings> {
    let mut settings = Settings::new();
    flatten(&serde_json::to_value(config)?, &mut Vec::new(), &mut settings);
    let mut skipped: Vec<_> = config.disabled_plugin_paths.iter().collect();
    skipped.sort();
    settings.insert("[\"(disabled plugins)\"]".into(), json!(skipped));
    Ok(settings)
}

fn flatten(value: &Value, path: &mut Vec<String>, settings: &mut Settings) {
    match value.as_object() {
        Some(table) if !table.is_empty() => {
            // The port doesn't have Husk.
            for (key, value) in table.iter().filter(|(key, _)| *key != "husk") {
                path.push(key.clone());
                flatten(value, path, settings);
                path.pop();
            }
        }
        _ => {
            settings.insert(json!(path).to_string(), value.clone());
        }
    }
}
