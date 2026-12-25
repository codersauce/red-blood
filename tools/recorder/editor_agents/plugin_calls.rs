//! What an agent can do with plugins, for `red/editor/fixtures/agent_plugin_calls.jsonl`: read how red's functions work,
//! check a plugin with the user's unsaved changes, and run the commands that the user has granted.
//!
//! Each line is `[files, open files, [step, answer], ...]`. "DRAFT" is the folder of the copy that gets checked, and
//! "x*300" stands for 300 times x. Commands run in red's own program, which is the recorder itself here (see `setup`).
use std::path::Path;

use serde_json::{json, Value};

use super::{pick, Buffer, Config, Editor, Random, SessionId, TextPosition, TextRange, Theme};

const WALKS: usize = 60;
const STEPS: usize = 7;
/// Lua cuts long paths in its messages. All paths in here stay short enough.
const DRAFTS: &str = "/private/tmp/red-drafts";

const COMMAND: &str = "local red = require('red')\nred.command{name='Hi', run=function() red.ui.message('hi') end}\n";
const TEST: &str = "local red = require('red')\nred.test('says hi', function(t)\n  local state = t:run{command='Hi'}\n  assert(state.screen)\nend)\n";
const MANIFEST: &str = "schema_version = 1\n\n[plugin]\nid = \"demo\"\nname = \"Demo\"\nversion = \"0.1.0\"\nred_api = \"*\"\nentry = \"init.lua\"\n";

/// What a file can hold, from working plugins to broken ones.
const SOURCES: [&str; 12] = [
    COMMAND, COMMAND, COMMAND,
    "local red = require('red')\nlocal util = require('lib.util')\nred.command{name='Hi', run=function() util.hi(red) end}\n",
    "local M = {}\nfunction M.hi(red) red.ui.message('hi') end\nreturn M\n",
    TEST,
    "local red = require('red')\nred.test('fails', function(t) error('on purpose') end)\n",
    "local red = require('red'\n",
    "error('at the top')\n",
    "local red = require('red')\nred.ui.no_such_call('x')\n",
    "",
    "return 5\n",
];

const NAMES: [&str; 16] = [
    "demo/init.lua", "demo/red-plugin.toml", "demo/lib/util.lua", "demo/tests/hi.lua", "one.lua", "one/util.lua",
    "one/lib/util.lua", "one.test.lua", "bare/init.lua", "bare/lib/util.lua", "notes.md", ".env", ".hidden.lua",
    "ignored/init.lua", ".gitignore", "demo/.secret/x.lua",
];

const QUERIES: [&str; 22] = [
    "", "ui.message", "red.ui.message", "message", "buffers", "no such thing at all", "skill lua", "skill ", "skill nothing",
    "example command", "example nothing", "example ", "events ", "events agent", "events nothing", "agent:started",
    "cursor:moved", "PICKER", " ui.message ", "é", "x*128", "x*129",
];

/// The plugin "p" that's loaded in red, in two versions.
const LOADED: [&str; 2] = ["1", "2"];

fn loaded(version: &str) -> String {
    format!(
        "local red = require('red')\nlocal function add(name, args, result, run)\n  red.command{{name=name, \
         description=name .. ' {version}', args=args, result=result, agent=true, run=run}}\nend\n\
         add('Count', {{dirty='boolean?'}}, 'integer', function(ctx, args)\n  local count = 0\n  \
         for _, buffer in ipairs(ctx.snapshot.info().buffers) do\n    if not args.dirty or buffer.dirty then count = count + 1 end\n  \
         end\n  return count\nend)\n\
         add('Names', {{}}, 'string', function(ctx)\n  local names = {{}}\n  for _, buffer in ipairs(ctx.snapshot.info().buffers) do\n    \
         names[#names + 1] = (buffer.path or 'none') .. ' ' .. buffer.name .. ' ' .. tostring(buffer.active)\n  end\n  \
         return table.concat(names, '\\n')\nend)\n\
         add('Version', {{}}, 'string', function() return '{version}' end)\n\
         add('Long', {{size='integer'}}, 'string', function(ctx, args) return ('x'):rep(args.size) end)\n\
         add('Wrong', {{}}, 'integer', function() return 'text' end)\n\
         add('Fails', {{}}, 'integer', function() error('on purpose') end)\n\
         add('Writes', {{}}, 'integer', function(ctx) ctx.ui.message('hi'); return 1 end)\n\
         red.command{{name='Private', run=function() end}}\n"
    )
}

pub async fn walks() -> anyhow::Result<Vec<Value>> {
    let before = std::env::var_os("TMPDIR");
    std::fs::create_dir_all(DRAFTS)?;
    // Nothing else runs in the recorder at this time.
    std::env::set_var("TMPDIR", DRAFTS);
    let rows = record().await;
    match before {
        Some(folder) => std::env::set_var("TMPDIR", folder),
        None => std::env::remove_var("TMPDIR"),
    }
    std::fs::remove_dir_all(DRAFTS)?;
    rows
}

async fn record() -> anyhow::Result<Vec<Value>> {
    let mut rows = vec![looks_up().await?];
    for number in 0..WALKS {
        rows.push(random_walk(number).await?);
    }
    for (files, steps) in limits() {
        rows.push(run(files, vec![], steps).await?);
    }
    Ok(rows)
}

async fn looks_up() -> anyhow::Result<Value> {
    let help = |query: &&str| json!(["call", {"tool": "plugin_help", "query": query}]);
    let mut steps: Vec<_> = QUERIES.iter().map(help).collect();
    let command = |more: Value| {
        let mut call = json!({"tool": "plugin_command"});
        for (name, value) in more.as_object().unwrap() { call[name] = value.clone() }
        json!(["call", call])
    };
    steps.push(command(json!({})));
    steps.push(json!(["load", "1"]));
    steps.push(command(json!({})));
    let all = ["Version", "Names", "Private", "Missing", "Count", "Version", "Long", "Wrong", "Fails", "Writes"].map(|name| format!("p/{name}"));
    steps.push(json!(["grant", all]));
    steps.push(command(json!({})));
    for owner in [json!("p"), json!("q"), Value::Null] {
        for name in [json!("Version"), json!("Private"), json!("Missing"), json!("Ungranted"), Value::Null] {
            steps.push(command(json!({"owner": owner, "command": name})));
        }
    }
    for args in [json!({}), json!({"dirty": true}), json!({"dirty": 1}), json!({"other": 1}), json!([]), json!("x"), json!({"dirty": null})] {
        steps.push(command(json!({"owner": "p", "command": "Count", "args": args})));
    }
    for size in [0, 10, 65_533, 65_534, 65_535, 70_000] {
        steps.push(command(json!({"owner": "p", "command": "Long", "args": {"size": size}})));
    }
    for size in [65_526, 65_527, 65_528] {
        steps.push(command(json!({"owner": "p", "command": "Count", "args": {"a": format!("x*{size}")}})));
    }
    for name in ["Wrong", "Fails", "Writes", "Names"] {
        steps.push(command(json!({"owner": "p", "command": name})));
    }
    steps.push(json!(["reload during", "2", {"tool": "plugin_command", "owner": "p", "command": "Version"}]));
    steps.push(command(json!({"owner": "p", "command": "Version"})));
    // More than 64 grants, of which only the first ones are listed.
    let many: Vec<_> = (0..63).map(|number| format!("p/None{number}")).chain(["p/Version".into(), "p/Count".into()]).collect();
    steps.push(json!(["grant", many]));
    steps.push(command(json!({})));
    steps.push(command(json!({"owner": "p", "command": "Count"})));
    // Files that the agent must not see are missing in what a command sees, unless the user allows them.
    steps.push(json!(["grant", ["p/Names", "p/Count"]]));
    steps.push(command(json!({"owner": "p", "command": "Names"})));
    steps.push(json!(["allow secrets", true]));
    steps.push(command(json!({"owner": "p", "command": "Names"})));
    steps.push(json!(["empty buffers", 510]));
    steps.push(command(json!({"owner": "p", "command": "Count"})));
    let files = json!({"a.md": "a\n", ".env": "SECRET=1\n", "ignored/x.md": "x\n", ".gitignore": "ignored\n"});
    run(files, vec!["a.md", ".env", "ignored/x.md", "../outside.md"], steps).await
}

async fn random_walk(number: usize) -> anyhow::Result<Value> {
    let random = &mut Random(9_000 + number as u64);
    let mut files = json!({".gitignore": "ignored\n"});
    files["demo/red-plugin.toml"] = json!(MANIFEST);
    files["demo/init.lua"] = json!(COMMAND);
    files["one.lua"] = json!(SOURCES[random.below(4)]);
    for _ in 0..random.below(9) {
        let name = NAMES[random.below(NAMES.len())];
        files[name] = json!(text_for(random, name));
    }
    let mut open = vec![];
    for _ in 0..random.below(4) {
        let name = NAMES[random.below(NAMES.len())];
        if files.get(name).is_some() && !open.contains(&name) { open.push(name) }
    }
    let mut steps = vec![];
    for _ in 0..STEPS {
        let path = pick(random, &[
            "demo", "demo", "demo", "demo/init.lua", "demo/red-plugin.toml", "demo/lib/util.lua", "demo/lib", "demo/tests/hi.lua",
            "one.lua", "one.lua", "one", "bare", "bare/init.lua", ".", "", "notes.md", "missing", "missing.lua", "ignored",
            "ignored/init.lua", "../x.lua", ".env", ".hidden.lua", ".git", "ROOT/demo", "demo/", "./demo/../one.lua",
        ]);
        steps.push(match random.below(10) {
            0 | 1 if !open.is_empty() => json!(["type", pick(random, &open), pick(random, &["-- typed\n", "error('typed')\n", "x = = 1\n"])]),
            2 => {
                let name = NAMES[random.below(NAMES.len())];
                json!(["disk", name, text_for(random, name)])
            }
            3 if random.below(4) == 0 => json!(["allow secrets", random.below(2) == 0]),
            _ => json!(["call", {"tool": "plugin_check", "path": path, "tests": random.below(2) == 0}]),
        });
    }
    run(files, open, steps).await
}

fn text_for(random: &mut Random, name: &str) -> String {
    match name {
        ".gitignore" => pick(random, &["ignored\n", "", "*.lua\n", "lib/\n"]).into(),
        "demo/red-plugin.toml" => match random.below(5) {
            0 => "schema = \n".into(),
            1 => MANIFEST.replace("init.lua", "gone.lua"),
            2 => MANIFEST.replace("\"demo\"", "\"Not an ID\""),
            _ => MANIFEST.into(),
        },
        "demo/tests/hi.lua" => SOURCES[5 + random.below(2)].into(),
        _ if name.ends_with("util.lua") => SOURCES[4 + 3 * random.below(2)].into(),
        _ => SOURCES[random.below(SOURCES.len())].into(),
    }
}

/// Projects at the limits, and files that nobody expects.
fn limits() -> Vec<(Value, Vec<Value>)> {
    let check = |path: &str| json!(["call", {"tool": "plugin_check", "path": path, "tests": false}]);
    let demo = json!({"demo/red-plugin.toml": MANIFEST, "demo/init.lua": COMMAND});
    let with = |name: &str, text: &str| {
        let mut files = demo.clone();
        files[name] = json!(text);
        files
    };
    let folder = |files: usize, ending: &str| json!(["many files", "demo/more", files, ending]);
    vec![
        // The manifest and init.lua count too.
        (demo.clone(), vec![folder(254, "lua"), check("demo"), folder(255, "lua"), check("demo")]),
        // Two files, and the folder itself.
        (demo.clone(), vec![folder(2045, "txt"), check("demo"), folder(2046, "txt"), check("demo")]),
        (with("demo/big.lua", "-*4193000"), vec![check("demo")]),
        (with("demo/big.lua", "-*4194304"), vec![check("demo")]),
        (with("demo/big.lua", "-*2500000"), vec![check("demo"), json!(["disk", "demo/more.lua", "-*2500000"]), check("demo")]),
        (demo.clone(), vec![json!(["bytes", "demo/bad.lua", [45, 45, 255, 10]]), check("demo")]),
        (demo.clone(), vec![json!(["link", "demo/link.lua", "init.lua"]), check("demo"), check("demo/link.lua")]),
        (demo.clone(), vec![json!(["link", "other", "demo"]), check("other"), check("other/init.lua")]),
        // A folder can have the ending of a file.
        (json!({"x.lua/init.lua": COMMAND, "x.lua/deep.lua/y.lua": ""}), vec![check("x.lua"), check("x.lua/deep.lua")]),
        // Nested packages: the inner one counts.
        (json!({"red-plugin.toml": MANIFEST, "init.lua": COMMAND, "in/red-plugin.toml": MANIFEST, "in/init.lua": TEST}),
            vec![check("."), check("in/init.lua"), check("init.lua")]),
        // So many mistakes or names that the report gets too long.
        (json!({"names.lua": "local red = require('red')\nfor i = 1, 1500 do red.command{name='C' .. i .. ('x'):rep(40), run=function() end} end\n"}),
            vec![check("names.lua")]),
    ]
}

fn full(text: &str) -> String {
    match text.split_once('*') {
        Some((unit, count)) if unit.len() == 1 && count.parse::<usize>().is_ok() => unit.repeat(count.parse().unwrap()),
        _ => text.into(),
    }
}

async fn run(files: Value, open: Vec<&str>, steps: Vec<Value>) -> anyhow::Result<Value> {
    let home = std::env::temp_dir().join("home");
    let root = home.join("work");
    std::fs::create_dir_all(&root)?;
    let root = root.canonicalize()?;
    std::fs::write(home.join("outside.md"), "outside\n")?;
    for (name, text) in files.as_object().unwrap() {
        write(&root.join(name), full(text.as_str().unwrap()).as_bytes())?;
    }
    let config = Config::default();
    let lsp = Box::new(crate::lsp::LspManager::new(config.lsp.clone()));
    let mut buffers = vec![];
    for name in &open {
        buffers.push(Buffer::load_or_create(Some(root.join(name).to_string_lossy().into_owned())).await?);
    }
    if buffers.is_empty() { buffers.push(Buffer::new(None, String::new())) }
    let mut editor = Editor::with_size(lsp, 80, 24, config, Theme::default(), buffers)?;
    editor.test_disable_terminal_output();
    editor.agent_manager.set_root(Some(root.clone()));
    editor.agent_manager.begin_conversation("t", &root);
    editor.agent_manager.mark_session_active("t");
    let mut runtime = crate::plugin::Runtime::new();
    let mut told = vec![];
    for step in steps {
        let answer = take(&mut editor, &mut runtime, &root, &step).await?;
        told.push(json!([step, answer]));
    }
    std::fs::remove_dir_all(&home)?;
    let mut row = vec![files, json!(open)];
    row.extend(told);
    let text = json!(row).to_string().replace(&*root.to_string_lossy(), "ROOT").replace(&*home.canonicalize().unwrap_or(home).to_string_lossy(), "OUTSIDE");
    Ok(serde_json::from_str(&without_draft(&text))?)
}

/// The copy has another name each time.
fn without_draft(text: &str) -> String {
    let start = format!("{DRAFTS}/.tmp");
    let mut parts = text.split(&start);
    let mut clean = parts.next().unwrap().to_owned();
    for part in parts {
        clean.push_str("DRAFT");
        clean.push_str(&part[6..]);
    }
    clean
}

fn write(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    std::fs::create_dir_all(path.parent().unwrap())?;
    Ok(std::fs::write(path, bytes)?)
}

async fn take(
    editor: &mut Editor, runtime: &mut crate::plugin::Runtime, root: &Path, step: &Value,
) -> anyhow::Result<Value> {
    let text = |at: usize| step[at].as_str().unwrap();
    match text(0) {
        "call" => return ask(editor, runtime, root, &step[1], None).await,
        "reload during" => return ask(editor, runtime, root, &step[2], Some(text(1))).await,
        "load" => runtime.load_plugin_at("p", "p.lua", &loaded(text(1))).await?,
        "grant" => editor.config.agent.plugin_commands = serde_json::from_value(step[1].clone())?,
        "allow secrets" => editor.config.agent.allow_sensitive_paths = step[1].as_bool().unwrap(),
        "type" => {
            let file = root.join(text(1)).to_string_lossy().into_owned();
            let index = editor.buffer_manager.iter().position(|buffer| buffer.file.as_deref() == Some(&file)).unwrap();
            let at = TextRange::insertion(TextPosition::new(0, 0));
            let buffer = &mut editor.buffer_manager[index];
            buffer.replace_range_raw(at, text(2));
            buffer.refresh_dirty();
        }
        "disk" => write(&root.join(text(1)), full(text(2)).as_bytes())?,
        "bytes" => write(&root.join(text(1)), &serde_json::from_value::<Vec<u8>>(step[2].clone())?)?,
        "link" => std::os::unix::fs::symlink(text(2), root.join(text(1)))?,
        "many files" => {
            for number in 0..step[2].as_u64().unwrap() {
                write(&root.join(text(1)).join(format!("{number}.{}", text(3))), b"")?;
            }
        }
        "empty buffers" => {
            for _ in 0..step[1].as_u64().unwrap() { editor.buffer_manager.push(Buffer::new(None, String::new())) }
        }
        other => anyhow::bail!("unknown step {other}"),
    }
    Ok(Value::Null)
}

/// As `dispatch_agent_plugin` does, with the plugin loaded again while the call is on its way.
async fn ask(
    editor: &Editor, runtime: &mut crate::plugin::Runtime, root: &Path, told: &Value, reload: Option<&str>,
) -> anyhow::Result<Value> {
    let mut told: Value = serde_json::from_str(&told.to_string().replace("ROOT", &root.to_string_lossy()))?;
    for field in ["/query", "/args/a"] {
        if let Some(value) = told.pointer_mut(field) { *value = json!(full(value.as_str().unwrap())) }
    }
    let request = crate::agent_tools::EditorToolRequest {
        session_id: SessionId::from_raw("t".into()), turn: None, call: serde_json::from_value(told)?,
    };
    let answer = match editor.prepare_agent_plugin(&request, runtime) {
        Err(error) => Err(error),
        Ok(work) => {
            if let Some(version) = reload { runtime.load_plugin_at("p", "p.lua", &loaded(version)).await? }
            work.await
        }
    };
    Ok(match answer {
        Ok(value) => json!({"ok": value}),
        Err(error) => json!({"error": format!("{error:#}")}),
    })
}
