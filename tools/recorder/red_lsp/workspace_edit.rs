//! Lets red apply edits of several files, also with a failure at each step. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/lsp/workspace_edit/recorder.rs`.
//!
//! A case names its files, the edit, the open buffers, and what somebody else changes right before a step. In all texts,
//! ROOT stands for the folder, and AROUND for the one it's in.
use std::os::unix::fs::{symlink, PermissionsExt};

use serde_json::{json, Map, Value};

use super::*;
use crate::recorder::Random;

pub fn run() -> anyhow::Result<Vec<Value>> {
    let mut all = cases();
    all.extend(random_cases());
    all.into_iter().map(|case| {
        // Red walks through hash maps, so an answer that depends on their order would differ now and then.
        let answers = (0..4).map(|_| answer(&case)).collect::<anyhow::Result<Vec<_>>>()?;
        anyhow::ensure!(answers.iter().all(|other| *other == answers[0]), "red isn't sure about {case}");
        Ok(json!({"case": case, "answer": answers[0]}))
    }).collect()
}

fn answer(case: &Value) -> anyhow::Result<Value> {
    let folder = tempfile::tempdir()?;
    let base = folder.path().canonicalize()?;
    let root = base.join("root");
    fs::create_dir(&root)?;
    fs::create_dir(base.join("outside"))?;
    fs::write(base.join("outside/file"), "outside")?;
    for (name, content) in case["files"].as_object().into_iter().flatten() {
        put(&root, name, content)?;
    }
    let real = root.to_string_lossy().into_owned();
    let case: Value = serde_json::from_str(&case.to_string().replace("ROOT", &real))?;
    // The folder around it has a random name, which shows up in messages about places outside.
    let around = base.to_string_lossy().into_owned();
    let hide = |text: String| text.replace(&real, "ROOT").replace(&around, "AROUND");

    let operations = super::super::workspace_edit_operations(&case["edit"])?;
    let open = case["open"].as_array().into_iter().flatten().enumerate().map(|(index, open)| OpenWorkspaceDocument {
        index,
        uri: open["uri"].as_str().unwrap_or_default().to_string(),
        contents: open["text"].as_str().unwrap_or_default().to_string(),
        revision: open["revision"].as_u64().unwrap_or(0),
        version: open["version"].as_i64(),
        dirty: open["dirty"] == true,
    }).collect();
    let expected: Vec<(String, u64)> = serde_json::from_value(case.get("expected").cloned().unwrap_or(json!([])))?;
    let workspace = match case["root"].as_str() {
        Some("none") => None,
        Some(other) => Some(root.join(other)),
        None => Some(root.clone()),
    };
    let result = match prepare_workspace_edit(&operations, &expected, open, workspace.as_deref()) {
        Err(error) => json!({"refused": error.to_string()}),
        Ok(prepared) => {
            let applied = apply_workspace_resource_operations_with_hook(&prepared, |step| {
                for change in case["meanwhile"].as_array().into_iter().flatten().filter(|change| change["step"] == step) {
                    for (name, content) in change["files"].as_object().into_iter().flatten() {
                        put(&root, name, content).expect("a change by somebody else");
                    }
                }
                if case["fail_at"] == step { Err(protocol_error("the test stops here".to_string())) } else { Ok(()) }
            });
            json!({"documents": prepared.documents.iter().map(told).collect::<Vec<_>>(), "operations": prepared.resource_operations,
                "error": applied.err().map(|error| error.to_string())})
        }
    };
    let result: Value = serde_json::from_str(&hide(result.to_string()))?;
    anyhow::ensure!(fs::read_to_string(base.join("outside/file"))? == "outside", "red changed a file outside");
    Ok(json!({"result": result, "after": files(&root, "")?}))
}

/// A text, `{"bytes": …}`, `{"text": …, "mode": …}`, `{"link": …}`, `"folder"` for a name that ends with `/`, or null to remove it.
fn put(root: &Path, name: &str, content: &Value) -> anyhow::Result<()> {
    let path = root.join(name.trim_end_matches('/'));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if content.is_null() {
        fs::remove_file(&path)?;
        return Ok(());
    }
    if name.ends_with('/') {
        fs::create_dir_all(&path)?;
        return Ok(());
    }
    if let Some(target) = content["link"].as_str() {
        symlink(target, &path)?;
        return Ok(());
    }
    let bytes = match (&content["bytes"], &content["size"]) {
        (Value::Array(bytes), _) => bytes.iter().filter_map(Value::as_u64).map(|byte| byte as u8).collect(),
        (_, Value::Number(size)) => vec![b'x'; size.as_u64().unwrap_or(0) as usize],
        _ => content.as_str().or(content["text"].as_str()).unwrap_or_default().as_bytes().to_vec(),
    };
    fs::write(&path, bytes)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(content["mode"].as_u64().unwrap_or(0o644) as u32))?;
    Ok(())
}

/// Everything below the folder: `[mode, text]`, `[mode, size]` for something long, a link's target, or null for a folder.
fn files(root: &Path, below: &str) -> anyhow::Result<Value> {
    let mut all = Map::new();
    let mut names: Vec<_> = fs::read_dir(root.join(below))?.collect::<Result<_, _>>()?;
    names.sort_by_key(fs::DirEntry::file_name);
    for entry in names {
        let name = format!("{below}{}", entry.file_name().to_string_lossy());
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            all.insert(name, json!({"link": fs::read_link(entry.path())?}));
        } else if kind.is_dir() {
            all.insert(format!("{name}/"), Value::Null);
            let Value::Object(more) = files(root, &format!("{name}/"))? else { unreachable!() };
            all.extend(more);
        } else {
            let mode = entry.metadata()?.permissions().mode() & 0o777;
            let bytes = fs::read(entry.path())?;
            let content = text(&String::from_utf8_lossy(&bytes));
            all.insert(name, json!([mode, content]));
        }
    }
    Ok(Value::Object(all))
}

fn told(document: &PreparedWorkspaceDocument) -> Value {
    let batches: Vec<Vec<Value>> = document.edit_batches.iter().map(|batch| {
        batch.iter().map(|edit| json!([edit.start, edit.end, edit.new_text])).collect()
    }).collect();
    json!({"index": document.index, "original_uri": document.original_uri, "uri": document.uri, "before": text(&document.original_contents),
        "after": text(&document.contents), "text_changed": document.text_changed, "batches": batches})
}

fn uri(name: &str) -> String {
    format!("file://ROOT/{name}")
}

fn insert(name: &str, version: Value, text: &str) -> Value {
    json!({"textDocument": {"uri": uri(name), "version": version}, "edits": [
        {"range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 0}}, "newText": text}]})
}

fn create(name: &str, options: Value) -> Value {
    json!({"kind": "create", "uri": uri(name), "options": options})
}

fn rename(old: &str, new: &str, options: Value) -> Value {
    json!({"kind": "rename", "oldUri": uri(old), "newUri": uri(new), "options": options})
}

fn delete(name: &str, options: Value) -> Value {
    json!({"kind": "delete", "uri": uri(name), "options": options})
}

fn case(files: Value, changes: Vec<Value>, more: Value) -> Value {
    let mut case = json!({"files": files, "edit": {"documentChanges": changes}});
    for (key, value) in more.as_object().into_iter().flatten() {
        case[key] = value.clone();
    }
    case
}

fn cases() -> Vec<Value> {
    let none = || json!({});
    let two = || json!({"a": "one\ntwo\n", "b": {"text": "bee", "mode": 0o755}, "dir/c": "sea"});
    let open = |name: &str, text: &str, version: Value| json!({"uri": uri(name), "text": text, "revision": 3, "version": version, "dirty": false});
    let mut all = vec![
        case(two(), vec![], none()),
        // texts
        case(two(), vec![insert("a", json!(null), "x")], none()),
        case(two(), vec![insert("a", json!(null), "")], none()),
        case(two(), vec![insert("a", json!(null), "x"), insert("b", json!(null), "y"), insert("a", json!(null), "z\n")], none()),
        case(two(), vec![insert("a", json!(2), "x")], none()),
        case(two(), vec![insert("missing", json!(null), "x")], none()),
        case(two(), vec![insert("dir", json!(null), "x")], none()),
        case(two(), vec![insert("dir/../a", json!(null), "x"), insert("./b", json!(null), "y")], none()),
        case(two(), vec![insert("../outside/file", json!(null), "x")], none()),
        case(two(), vec![insert("dir/../../outside/file", json!(null), "x")], none()),
        case(json!({"bad": {"bytes": [97, 255, 98]}}), vec![insert("bad", json!(null), "x")], none()),
        case(json!({"bad": {"bytes": [97, 255, 98]}}), vec![rename("bad", "good", none())], none()),
        case(json!({"é 世": "a"}), vec![insert("%C3%A9%20%E4%B8%96", json!(null), "x")], none()),
        case(two(), vec![insert("a", json!(null), "x")], json!({"root": "none"})),
        case(two(), vec![insert("a", json!(null), "x")], json!({"root": "dir"})),
        case(two(), vec![insert("a", json!(null), "x")], json!({"root": "a"})),
        case(two(), vec![insert("a", json!(null), "x")], json!({"root": "nowhere"})),
        case(json!({"real/a": "a", "link": {"link": "real"}}), vec![insert("link/a", json!(null), "x")], json!({"root": "link"})),
        case(json!({"real/a": "a", "link": {"link": "real"}}), vec![insert("link/a", json!(null), "x")], none()),
        case(json!({"real": "a", "link": {"link": "real"}}), vec![insert("link", json!(null), "x")], none()),
        case(json!({"link": {"link": "../outside/file"}}), vec![insert("link", json!(null), "x")], none()),
        case(json!({"link": {"link": "gone"}}), vec![create("link", json!({"overwrite": true}))], none()),
        // open buffers
        case(two(), vec![insert("a", json!(null), "x")], json!({"open": [open("a", "changed\n", json!(4))]})),
        case(two(), vec![insert("a", json!(4), "x")], json!({"open": [open("a", "changed\n", json!(4))]})),
        case(two(), vec![insert("a", json!(5), "x")], json!({"open": [open("a", "changed\n", json!(4))]})),
        case(two(), vec![insert("a", json!(5), "x")], json!({"open": [open("a", "changed\n", json!(null))]})),
        case(two(), vec![insert("a", json!(4), "x")], json!({"open": [open("a", "changed\n", json!(4))], "expected": [[uri("a"), 3]]})),
        case(two(), vec![insert("a", json!(4), "x")], json!({"open": [open("a", "changed\n", json!(4))], "expected": [[uri("a"), 2]]})),
        case(two(), vec![insert("a", json!(4), "x")], json!({"open": [open("a", "changed\n", json!(4))], "expected": [[uri("b"), 2]]})),
        case(two(), vec![insert("a", json!(4), "x")], json!({"open": [open("a", "changed\n", json!(4)), open("dir/../a", "other", json!(1))]})),
        case(two(), vec![insert("a", json!(null), "x")], json!({"open": [open("a", "a", json!(4)), open("b", "b", json!(4))], "root": "none"})),
        case(two(), vec![insert("a", json!(null), "x"), rename("a", "new", none()), insert("new", json!(null), "y")], json!({"open": [open("a", "open", json!(4))]})),
        case(two(), vec![rename("a", "new", none()), rename("new", "newer", none())], json!({"open": [open("a", "open", json!(4))]})),
        case(two(), vec![rename("b", "a", json!({"overwrite": true}))], json!({"open": [open("a", "open", json!(4))]})),
        case(two(), vec![create("a", json!({"overwrite": true}))], json!({"open": [open("a", "open", json!(4))]})),
        case(two(), vec![delete("a", none())], json!({"open": [open("a", "open", json!(4))]})),
        case(two(), vec![delete("a", none())], json!({"open": [{"uri": uri("a"), "text": "t", "revision": 1, "dirty": true}]})),
        case(none(), vec![insert("unsaved", json!(null), "x")], json!({"open": [open("unsaved", "open", json!(4))]})),
        case(none(), vec![rename("unsaved", "new", none())], json!({"open": [open("unsaved", "open", json!(4))]})),
        // new files
        case(two(), vec![create("new", none()), insert("new", json!(null), "text")], none()),
        case(two(), vec![create("new", none()), create("new", none())], none()),
        case(two(), vec![create("a", none())], none()), case(two(), vec![create("a", json!({"overwrite": true}))], none()),
        case(two(), vec![create("a", json!({"ignoreIfExists": true}))], none()),
        case(two(), vec![create("a", json!({"overwrite": true, "ignoreIfExists": true}))], none()),
        case(two(), vec![create("b", json!({"overwrite": true}))], none()),
        case(two(), vec![create("no/such/folder", none())], none()), case(two(), vec![create("dir", json!({"overwrite": true}))], none()),
        case(two(), vec![create("a/child", none())], none()), case(two(), vec![create("", none())], none()),
        case(two(), vec![create(".git/config", none())], none()), case(json!({".git/config": "x"}), vec![create(".git/new", none())], none()),
        case(two(), vec![create(".env", none())], none()), case(two(), vec![create(".env.local", none())], none()),
        case(two(), vec![create("dir/.ssh", none())], none()), case(two(), vec![create("dir/.GIT", none())], none()),
        case(two(), vec![create("a%00b", none())], none()), case(two(), vec![create("dir/", none())], none()),
        // renames
        case(two(), vec![rename("a", "new", none())], none()), case(two(), vec![rename("a", "b", none())], none()),
        case(two(), vec![rename("a", "b", json!({"overwrite": true}))], none()), case(two(), vec![rename("a", "b", json!({"ignoreIfExists": true}))], none()),
        case(two(), vec![rename("a", "a", none())], none()), case(two(), vec![rename("gone", "new", none())], none()),
        case(two(), vec![rename("dir", "new", none())], none()), case(two(), vec![rename("a", "dir", json!({"overwrite": true}))], none()),
        case(two(), vec![rename("a", "no/such", none())], none()), case(two(), vec![rename("a", "../outside/new", none())], none()),
        case(two(), vec![rename("a", "t", none()), rename("b", "a", none()), rename("t", "b", none())], none()),
        case(two(), vec![rename("a", "new", none()), insert("a", json!(null), "x")], none()),
        case(two(), vec![rename("a", "new", none()), create("a", none()), insert("a", json!(null), "x")], none()),
        case(two(), vec![create("n", none()), rename("n", "m", none())], none()),
        case(two(), vec![create("n", none()), insert("n", json!(null), "t"), rename("n", "m", none()), insert("m", json!(null), "u")], none()),
        case(two(), vec![rename("a", "A", none())], none()),
        // removals
        case(two(), vec![delete("a", none())], none()), case(two(), vec![delete("gone", none())], none()),
        case(two(), vec![delete("gone", json!({"ignoreIfNotExists": true}))], none()), case(two(), vec![delete("dir", none())], none()),
        case(two(), vec![delete("dir", json!({"recursive": true}))], none()), case(two(), vec![delete("a", none()), delete("a", none())], none()),
        case(two(), vec![delete("a", none()), create("a", none()), insert("a", json!(null), "new")], none()),
        case(two(), vec![insert("a", json!(null), "x"), delete("a", none())], none()),
        case(two(), vec![delete("a", none()), insert("a", json!(null), "x")], none()),
        // limits
        case(two(), (0..1025).map(|number| create(&format!("n{number}"), none())).collect(), none()),
        case(json!({"big": {"size": 16 * 1024 * 1024}}), vec![insert("big", json!(null), "")], none()),
        case(json!({"big": {"size": 16 * 1024 * 1024 + 1}}), vec![rename("big", "b", none())], none()),
        case(json!({"p": {"size": 11_000_000}, "q": {"size": 11_000_000}, "r": {"size": 11_000_000}}),
            vec![insert("p", json!(null), "x"), insert("q", json!(null), "x"), insert("r", json!(null), "x")], none()),
    ];
    // Each step fails, or finds that somebody else was faster.
    let steps = || vec![create("new", none()), create("b", json!({"overwrite": true})), rename("a", "moved", none()), rename("dir/c", "b", json!({"overwrite": true})), delete("moved", none())];
    all.push(case(two(), steps(), none()));
    for step in 0..5 {
        all.push(case(two(), steps(), json!({"fail_at": step})));
        for (name, content) in [("a", json!("changed")), ("a", json!(null)), ("b", json!("changed")), ("dir/c", json!("changed")), ("moved", json!("new here")), ("new", json!("new here")), ("d", json!("unrelated"))] {
            let gone = content.is_null() && step > 2;
            if !gone {
                let mut files = Map::new();
                files.insert(name.to_string(), content);
                all.push(case(two(), steps(), json!({"meanwhile": [{"step": step, "files": files}]})));
                all.push(case(two(), steps(), json!({"meanwhile": [{"step": step, "files": files}], "fail_at": step})));
            }
        }
    }
    all
}

/// Some steps on a few names. Half of the cases fail at one of them, and then all files have to be as before.
fn random_cases() -> Vec<Value> {
    let mut random = Random(13);
    let names = ["a", "b", "dir/c", "dir/d", "e"];
    (0..500).map(|_| {
        let mut files = json!({"dir/": "folder"});
        for name in names {
            if random.below(3) > 0 {
                files[name] = json!({"text": format!("{name}\n世 1\n"), "mode": ([0o644, 0o600, 0o755][random.below(3)])});
            }
        }
        let changes = (0..1 + random.below(5)).map(|_| {
            let name = names[random.below(5)];
            let options = json!({"overwrite": random.below(2) == 0, "ignoreIfExists": random.below(3) == 0, "ignoreIfNotExists": random.below(2) == 0});
            match random.below(5) {
                0 => create(name, options),
                1 | 2 => rename(name, names[random.below(5)], options),
                3 => delete(name, options),
                _ => insert(name, json!(null), ["x", "世\n", ""][random.below(3)]),
            }
        }).collect();
        let more = if random.below(2) == 0 { json!({}) } else { json!({"fail_at": random.below(3)}) };
        case(files, changes, more)
    }).collect()
}

/// A text, or the size of a long one.
fn text(contents: &str) -> Value {
    if contents.len() > 1000 { json!(contents.len()) } else { json!(contents) }
}
