//! Calls to the helper program of a package, above all the ones that go wrong, and what the plugin hears.
//!
//! Every case has a package of its own whose helper is a shell script. A run of more than 1000 equal characters is
//! written as `{x*1000}`, in scripts, parameters and answers.
use std::{fs, os::unix::fs::PermissionsExt, time::Duration};

use serde_json::{json, Value};

use crate::plugin::{companion::CompanionManager, package::{PluginId, PluginPackageManager}};

const MANIFEST: &str = "schema_version = 1\n[plugin]\nid = \"test\"\nname = \"Test companion\"\nversion = \"0.1.0\"\nred_api = \"^0.19.0\"\n";

/// A package needs something of its own.
const LANGUAGE: &str = "[languages.test]\nextensions = [\"test\"]\n[languages.test.grammar]\nbuiltin = \"rust\"\n";

/// Name, what's special about the package, the helper (None if it's gone), its mode, and the calls: how long to wait
/// before it, the method, the parameters and the time limit in milliseconds.
type Call = (u64, &'static str, Value, Option<u64>);

fn case(name: &str, helper: Option<&str>, calls: Vec<Call>) -> Value {
    special(name, "installed", helper, 0o755, calls)
}

fn special(name: &str, package: &str, helper: Option<&str>, mode: u32, calls: Vec<Call>) -> Value {
    let calls: Vec<Value> = calls.into_iter()
        .map(|(wait, method, params, timeout)| json!({"wait": wait, "method": method, "params": params, "timeout": timeout})).collect();
    json!({"name": name, "package": package, "helper": helper, "mode": mode, "calls": calls})
}

fn one() -> Vec<Call> {
    vec![(0, "ask", json!(null), None)]
}

fn two() -> Vec<Call> {
    vec![(0, "ask", json!(null), None), (300, "again", json!({"a": [1, "b"]}), None)]
}

fn cases() -> Vec<Value> {
    let sh = |script: &str| format!("#!/bin/sh\n{script}\n");
    let case_of = |name: &str, script: &str, calls: Vec<Call>| case(name, Some(&sh(script)), calls);
    let mut all = vec![
        // The program can't start.
        case("missing helper", None, one()),
        special("not executable", "installed", Some(&sh("exit 0")), 0o644, one()),
        case("missing interpreter", Some("#!/no/such/shell\n"), one()),
        // The shell runs it then.
        case("no first line", Some("read -r request; echo '{\"id\":1,\"result\":\"sh\"}'\n"), one()),
        special("disabled", "disabled", Some(&sh("exit 0")), 0o755, one()),
        special("not installed", "none", None, 0o755, one()),
        special("no companion", "no companion", Some(&sh("exit 0")), 0o755, one()),
        special("escapes its package", "link outside", None, 0o755, one()),
        special("a folder", "folder", None, 0o755, one()),
        // It ends without an answer. It reads the request first, because red could also fail to write it. The short sleep lets red read the text on stderr first.
        case_of("ends at once", "read -r request; exit 3", one()),
        case_of("ends with a reason", "read -r request; echo '  no license found ' >&2; echo second >&2; sleep 0.3; exit 1", one()),
        case_of("ends with a long reason", "read -r request; printf '%20000s' '' | tr ' ' e >&2; echo last >&2; sleep 0.3; exit 1", one()),
        case_of("ends with bytes that are no text", r"read -r request; printf 'a\377b\n' >&2; sleep 0.3", one()),
        case_of("killed", "read -r request; kill -9 $$", one()),
        case_of("ends after a report", r#"read -r request; echo '{"id":1,"progress":"half"}'"#, one()),
        case_of("ends in the middle", r#"read -r request; printf '{"id":1,"resu'"#, one()),
        // It answers something else.
        case_of("no JSON", "read -r request; echo hello", one()),
        case_of("empty line", "read -r request; echo; echo '{\"id\":1,\"result\":1}'", one()),
        case_of("a list", "read -r request; echo '[1]'", one()),
        case_of("another id", r#"read -r request; echo '{"id":7,"result":1}'"#, one()),
        case_of("no id", r#"read -r request; echo '{"result":1}'"#, one()),
        case_of("text as id", r#"read -r request; echo '{"id":"1","result":1}'"#, one()),
        case_of("negative id", r#"read -r request; echo '{"id":-1,"result":1}'"#, one()),
        case_of("another id in a report", r#"read -r request; echo '{"id":2,"progress":1}'"#, one()),
        case_of("error without a message", r#"read -r request; echo '{"id":1,"error":{"code":"x"}}'"#, one()),
        case_of("error as text", r#"read -r request; echo '{"id":1,"error":"broken"}'"#, one()),
        case_of("two answers in a line", r#"read -r request; echo '{"id":1,"result":1}{"id":1,"result":2}'"#, one()),
        case_of("bytes that are no text", r#"read -r request; printf '{"id":1,"result":"\377"}\n'"#, one()),
        case_of("the same field twice", r#"read -r request; echo '{"id":1,"result":1,"result":2}'"#, one()),
        case_of("too long", r#"read -r request; printf '{"id":1,"result":"%8388600s"}\n' '' | tr ' ' x"#, one()),
        // Errors of its own, after which it goes on.
        case_of("its own errors", r#"read -r request; echo '{"id":1,"error":{"message":"unavailable"}}'
            read -r request; echo '{"id":2,"error":{"code":"no_such_method","message":"what?"},"result":5}'"#, two()),
        case_of("nothing in the answer", r#"read -r request; echo '{"id":1}'; read -r request; echo '{"id":2,"result":null,"error":null,"progress":null}'"#, two()),
        case_of("unknown fields", r#"read -r request; echo '{"id":1,"jsonrpc":"2.0","result":{"b":1,"a":[2.5,1e3]},"more":[]}'"#, one()),
        case_of("reports", r#"read -r request; for i in 1 2 3; do echo "{\"id\":1,\"progress\":{\"step\":$i},\"result\":9}"; done; echo '{"id":1,"result":"done"}'"#, one()),
        case_of("Windows line ends", "read -r request; printf '{\"id\":1,\"result\":1}\\r\\n'; read -r request; printf '{\"id\":2,\"result\":2}\\r\\n'", two()),
        case_of("no line end", r#"read -r request; printf '{"id":1,"result":4}'"#, two()),
        case_of("what it gets", r#"read -r request; printf '%s\n' "$request" | sed 's/["\\]/\\&/g; s/.*/{"id":1,"result":"&"}/'"#,
                vec![(0, "ask \"me\" ä", json!({"b": 1, "a": [null, "é\n", 1.5]}), None)]),
        case_of("its surroundings", r#"read -r request; echo "{\"id\":1,\"result\":[\"$RED_PLUGIN_ID\",\"$RED_PLUGIN_PROTOCOL\",\"$RED_PLUGIN_DATA_DIR\",\"$PWD\",\"$#\"]}""#, one()),
        // Between two calls.
        case_of("ends after its answer", r#"read -r request; echo '{"id":1,"result":1}'"#, two()),
        case_of("speaks unasked", r#"read -r request; echo '{"id":1,"result":1}'; echo '{"id":2,"result":"early"}'; read -r request; echo '{"id":2,"result":"late"}'"#, two()),
        case_of("closes its output", r#"read -r request; echo '{"id":1,"result":1}'; exec 1>&-; read -r request; sleep 3"#, two()),
        case_of("says a lot unasked", r#"read -r request; for i in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20; do echo '{"id":1,"result":1}'; done; sleep 3"#, two()),
        case_of("closes its input", r#"read -r request; echo '{"id":1,"result":1}'; exec 0<&-; sleep 3"#, two()),
        case_of("starts again after an error", r#"read -r request; echo nonsense"#, two()),
        // Too slow.
        case_of("never answers", "read -r request; sleep 5", vec![(0, "ask", json!(null), Some(200)), (0, "again", json!(null), Some(200))]),
        case_of("only reports", r#"read -r request; echo '{"id":1,"progress":1}'; sleep 5"#, vec![(0, "ask", json!(null), Some(300))]),
        case_of("never reads", "sleep 5", vec![(0, "ask", json!("{x*1000000}"), Some(300))]),
        case_of("no time at all", "read -r request; sleep 5", vec![(0, "ask", json!(null), Some(0))]),
        // Refused before anything starts.
        case_of("empty method", "exit 0", vec![(0, "", json!(null), None), (0, " \t", json!(null), None)]),
        case_of("request too long", "exit 0", vec![(0, "ask", json!("{x*8388608}"), None)]),
        case_of("cancel", r#"read -r request; echo '{"id":1,"result":1}'; read -r request; echo '{"id":2,"result":2}'"#,
                vec![(0, "ask", json!(null), None), (0, "$cancel", json!(null), None), (0, "again", json!(null), None)]),
    ];
    for owner in ["", "Test", "a:b"] {
        let mut wrong = case("wrong owner", Some(&sh("exit 0")), one());
        wrong["owner"] = json!(owner);
        all.push(wrong);
    }
    all
}

/// `{x*1000}` stands for a run of characters, so the recording stays small.
pub(super) fn long(text: &str) -> String {
    let runs = regex::Regex::new(r"\{(.)\*(\d+)\}").unwrap();
    runs.replace_all(text, |found: &regex::Captures| found[1].repeat(found[2].parse().unwrap())).into_owned()
}

pub(super) fn short(value: Value) -> Value {
    match value {
        Value::String(text) => {
            let mut told = String::new();
            let mut left = text.as_str();
            while let Some(first) = left.chars().next() {
                let run = left.chars().take_while(|each| *each == first).count();
                let bytes = run * first.len_utf8();
                if run > 1000 { told += &format!("{{{first}*{run}}}") } else { told += &left[..bytes] }
                left = &left[bytes..];
            }
            json!(told)
        }
        Value::Array(items) => items.into_iter().map(short).collect(),
        Value::Object(fields) => fields.into_iter().map(|(name, item)| (name, short(item))).collect::<serde_json::Map<_, _>>().into(),
        other => other,
    }
}

pub async fn answers() -> anyhow::Result<Vec<Value>> {
    let mut all = Vec::new();
    for mut case in cases() {
        let folder = tempfile::tempdir()?;
        let config = folder.path().canonicalize()?;
        build(&config, &case).await?;
        let manager = std::sync::Arc::new(CompanionManager::new(&config));
        let owner = case["owner"].as_str().unwrap_or("test").to_owned();
        let mut answers = Vec::new();
        for call in case["calls"].as_array().unwrap() {
            tokio::time::sleep(Duration::from_millis(call["wait"].as_u64().unwrap())).await;
            let params = match &call["params"] {
                Value::String(text) => json!(long(text)),
                other => other.clone(),
            };
            let timeout = call["timeout"].as_u64().map(Duration::from_millis);
            // As the editor tells it to the plugin (PluginRequest::CompanionCall in src/editor.rs).
            let payload = match manager.call(&owner, call["method"].as_str().unwrap().to_owned(), params, timeout).await {
                Ok(response) => json!({"ok": true, "result": response.result, "progress": response.progress}),
                Err(error) => json!({"ok": false, "error": error.to_string()}),
            };
            let told = short(payload).to_string().replace(&config.display().to_string(), "{config}");
            answers.push(serde_json::from_str::<Value>(&told)?);
        }
        manager.shutdown().await;
        case["answers"] = json!(answers);
        case["data"] = json!(config.join("plugin-data/test").is_dir());
        all.push(case);
    }
    Ok(all)
}

async fn build(config: &std::path::Path, case: &Value) -> anyhow::Result<()> {
    let package = case["package"].as_str().unwrap();
    if package == "none" {
        return Ok(());
    }
    let source = config.join("source");
    fs::create_dir(&source)?;
    let companion = if package == "no companion" { LANGUAGE } else { "[companion]\ncommand = \"helper\"\n" };
    fs::write(source.join("red-plugin.toml"), format!("{MANIFEST}{companion}"))?;
    fs::write(source.join("helper"), "#!/bin/sh\n")?;
    let packages = PluginPackageManager::new(config);
    let installed = packages.install_path(&source).await?;
    let helper = installed.package_root.join("helper");
    fs::remove_file(&helper)?;
    if let Some(script) = case["helper"].as_str() {
        fs::write(&helper, script)?;
        fs::set_permissions(&helper, fs::Permissions::from_mode(case["mode"].as_u64().unwrap() as u32))?;
    }
    match package {
        "folder" => fs::create_dir(&helper)?,
        "link outside" => {
            fs::write(config.join("outside"), "")?;
            std::os::unix::fs::symlink(config.join("outside"), &helper)?;
        }
        "disabled" => packages.set_enabled(&PluginId::parse("test")?, false)?,
        _ => {}
    }
    Ok(())
}
