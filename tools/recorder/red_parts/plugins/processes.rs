//! Programs that a plugin starts itself, above all the ones that go wrong, and what the plugin hears of them.
//!
//! `{folder}` stands for a fresh folder with the files `plain`, `script`, `lost` and `bare`, and `{x*1000}` for a run of
//! equal characters. The two streams of a program come in any order, so each has a list of its own.
use std::{collections::HashMap, fs, os::unix::fs::PermissionsExt, path::PathBuf, time::{Duration, Instant}};

use serde_json::{json, Value};

use super::companions::{long, short};
use crate::{config::PluginPermissions, plugin::process::{ProcessEvent, ProcessManager, ProcessSpawnOptions}};

/// Text and mode.
const FILES: &[(&str, &str, u32)] = &[
    ("plain", "text\n", 0o644), ("script", "#!/bin/sh\necho from a script\n", 0o755),
    ("lost", "#!/no/such/shell\n", 0o755), ("bare", "echo without a first line\n", 0o755),
];

fn sh(name: &str, script: &str) -> Value {
    json!({"name": name, "allowed": ["/bin/sh"], "command": "/bin/sh", "args": ["-c", script]})
}

fn program(name: &str, command: &str) -> Value {
    json!({"name": name, "allowed": [command], "command": command, "args": []})
}

fn with(mut case: Value, field: &str, value: Value) -> Value {
    case[field] = value;
    case
}

fn cases() -> Vec<Value> {
    vec![
        // Not allowed.
        with(program("no permissions", "/bin/sh"), "allowed", json!(null)),
        with(program("an empty list", "/bin/sh"), "allowed", json!([])),
        with(program("another program", "/bin/sh"), "allowed", json!(["sh", "/bin/ls", "/bin/sh "])),
        with(program("another way to write it", "/bin/../bin/sh"), "allowed", json!(["/bin/sh"])),
        with(sh("a variable that isn't allowed", "exit 0"), "env", json!({"PATH": "/tmp"})),
        with(sh("an empty variable name", "exit 0"), "env", json!({"": "x"})),
        with(sh("input too large", "exit 0"), "stdin", json!("{x*16777217}")),
        // It can't start.
        program("no command", ""),
        program("missing", "/no/such/program"),
        program("missing in PATH", "red-has-no-such-program"),
        program("a folder", "{folder}"),
        program("not executable", "{folder}/plain"),
        program("missing interpreter", "{folder}/lost"),
        program("no first line", "{folder}/bare"),
        program("a script", "{folder}/script"),
        with(program("relative to its folder", "./script"), "cwd", json!("{folder}")),
        with(sh("missing folder", "exit 0"), "cwd", json!("{folder}/gone")),
        with(sh("a file as folder", "exit 0"), "cwd", json!("{folder}/plain")),
        with(sh("an empty folder", "exit 0"), "cwd", json!("")),
        with(sh("a zero byte in an argument", "exit 0"), "args", json!(["-c", "echo a\0b"])),
        program("a zero byte in the command", "/bin/sh\0x"),
        // How it ends.
        sh("ends with an error", "echo out; echo problem >&2; exit 3"),
        sh("kills itself", "echo out; kill -9 $$"),
        sh("ends by itself with SIGTERM", "kill -TERM $$"),
        sh("says nothing", "exit 0"),
        with(sh("killed by the plugin", "echo ready; exec sleep 20"), "kill", json!(true)),
        with(sh("doesn't want to end", "trap '' TERM INT HUP; echo ready; while :; do sleep 0.05; done"), "kill", json!(true)),
        sh("leaves another program behind", "(sleep 0.4; echo late) & echo early"),
        sh("closes its output first", "echo out; exec 1>&- 2>&-; sleep 0.2; exit 4"),
        // What it says.
        sh("lines", r"printf 'one\r\n\ntwo\r\r\nthree\rfour\nno end'"),
        sh("bytes that are no text", r"printf 'a\377b\n\342\202\n'"),
        sh("a zero byte", r"printf 'a\000b\n'"),
        sh("the longest line", "printf '%262143s\\n' '' | tr ' ' x"),
        sh("a line that's too long", "printf '%262144s\\n' '' | tr ' ' x; echo next"),
        sh("a line that's much too long", "printf '%600000s\\n' '' | tr ' ' x; echo next"),
        sh("a line that's too long without an end", "printf '%262145s' '' | tr ' ' x"),
        sh("too long on both", "printf '%262145s\\n' '' | tr ' ' x; printf '%262145s\\n' '' | tr ' ' y >&2; echo next; echo problem >&2"),
        with(sh("raw", r"printf 'one\r\n\ntwo\000\377'; printf problem >&2"), "raw", json!(true)),
        with(sh("raw and silent", "exit 2"), "raw", json!(true)),
        with(sh("the most raw output", "printf '%2097152s' '' | tr ' ' x"), "raw", json!(true)),
        with(sh("too much raw output", "printf '%2097153s' '' | tr ' ' x; echo problem >&2; exit 5"), "raw", json!(true)),
        // What it gets.
        with(sh("input", "cat; exit 1"), "stdin", json!("one\ntwo")),
        with(sh("empty input", "cat; echo end"), "stdin", json!("")),
        sh("no input", "cat; echo end"),
        with(sh("input that it doesn't read", "echo no >&2; exit 1"), "stdin", json!("{x*1000000}")),
        with(sh("input that it closes", "exec 0<&-; echo closed; sleep 0.2"), "stdin", json!("{x*1000000}")),
        with(sh("variables", "echo \"$NO_COLOR|$GIT_PAGER|${RED_SECRET-unset}\""), "env", json!({"NO_COLOR": "1", "GIT_PAGER": "a b"})),
        with(sh("arguments", "for each; do echo \"<$each>\"; done"), "args",
             json!(["-c", "for each; do echo \"<$each>\"; done", "sh", "a b", "", "$HOME", "é*"])),
    ]
}

pub fn answers() -> anyhow::Result<Vec<Value>> {
    let mut all = Vec::new();
    std::env::set_var("RED_SECRET", "secret");
    for mut case in cases() {
        let folder = tempfile::tempdir()?;
        let root = folder.path().canonicalize()?.display().to_string();
        for (name, text, mode) in FILES {
            fs::write(folder.path().join(name), text)?;
            fs::set_permissions(folder.path().join(name), fs::Permissions::from_mode(*mode))?;
        }
        let answer = play(&case, &root)?;
        case["answer"] = serde_json::from_str(&short(answer).to_string().replace(&root, "{folder}"))?;
        all.push(case);
    }
    Ok(all)
}

fn play(case: &Value, root: &str) -> anyhow::Result<Value> {
    let filled = |value: &Value| long(&value.as_str().unwrap().replace("{folder}", root));
    let mut permissions = HashMap::new();
    if let Some(allowed) = case["allowed"].as_array() {
        permissions.insert("test".to_owned(), PluginPermissions { process: allowed.iter().map(filled).collect(), ..Default::default() });
    }
    let mut manager = ProcessManager::new(permissions);
    let options = ProcessSpawnOptions {
        command: filled(&case["command"]),
        args: case["args"].as_array().unwrap().iter().map(filled).collect(),
        cwd: case.get("cwd").map(|path| PathBuf::from(filled(path))),
        stdin: case.get("stdin").map(filled),
        env: case.get("env").and_then(Value::as_object).into_iter().flatten().map(|(key, value)| (key.clone(), filled(value))).collect(),
        raw_output: case["raw"] == json!(true),
    };
    let id = match manager.spawn("test", options) {
        Ok(id) => id,
        Err(error) => return Ok(json!({"refused": error.to_string(), "active": manager.active_process_count("test")})),
    };
    let (mut stdout, mut stderr, mut errors) = (Vec::new(), Vec::new(), Vec::new());
    let end = Instant::now() + Duration::from_secs(10);
    let mut asked = case["kill"] != json!(true);
    loop {
        anyhow::ensure!(Instant::now() < end, "{} never ends", case["name"]);
        for event in manager.poll_events() {
            match event {
                ProcessEvent::Stdout { line, .. } => stdout.push(line),
                ProcessEvent::Stderr { line, .. } => stderr.push(line),
                ProcessEvent::Error { message, .. } => errors.push(message),
                ProcessEvent::Exit { code, .. } => {
                    let again = manager.kill("test", &id).map_err(|error| error.to_string());
                    anyhow::ensure!(again.is_ok(), "a second kill fails");
                    return Ok(json!({"stdout": stdout, "stderr": stderr, "errors": errors, "code": code, "active": manager.active_process_count("test")}));
                }
            }
        }
        if !asked && !stdout.is_empty() {
            asked = true;
            manager.kill("test", &id)?;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}
