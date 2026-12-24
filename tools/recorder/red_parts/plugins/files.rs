//! File operations of plugins, each in a fresh folder with the same files, and what the folder looks like afterwards.
//!
//! Nothing gets moved to the trash here, because that would be the user's own. Red works in the current folder,
//! so nothing else may run at the same time.
use std::{fs, os::unix::fs::{symlink, PermissionsExt}, path::Path};

use serde_json::{json, Value};

use crate::plugin::filesystem::apply_file_operation;

/// Paths of files that are open in the editor, below the folder that all of this happens in.
const OPEN: &[&str] = &["work/a.txt", "work/dir/one.txt", "work/dir/sub/two.txt", "work/link.txt", "work/linked/one.txt", "outside/secret.txt", "work/gone.txt"];

pub fn answers() -> anyhow::Result<Vec<Value>> {
    let before = std::env::current_dir()?;
    let random_name = regex::Regex::new("/[.]tmp[A-Za-z0-9]{6}")?;
    let mut all = Vec::new();
    for operation in operations() {
        let folder = tempfile::tempdir()?;
        let root = folder.path().canonicalize()?;
        build(&root)?;
        std::env::set_current_dir(root.join("work"))?;
        let open: Vec<String> = OPEN.iter().map(|path| root.join(path).display().to_string()).collect();
        let outcome = apply_file_operation(&operation, open.iter().map(String::as_str));
        let mut payload = outcome.payload;
        for time in ["modified_ms", "created_ms"] {
            if payload.get(time).is_some_and(Value::is_u64) {
                payload[time] = json!("a time");
            }
        }
        let renames: Vec<_> = outcome.renames.iter().map(|(from, to)| json!([from, to])).collect();
        let answer = json!({"operation": operation, "payload": payload, "renames": renames, "removals": outcome.removals, "after": listed(&root, &root)?});
        // A copy starts under a random name.
        let hidden = random_name.replace_all(&answer.to_string(), "/.tmp{random}").replace(&root.display().to_string(), "{root}");
        all.push(serde_json::from_str(&hidden)?);
        fs::set_permissions(root.join("work/locked"), fs::Permissions::from_mode(0o755)).or_else(|error| {
            if error.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(error) }
        })?;
    }
    std::env::set_current_dir(before)?;
    Ok(all)
}

fn build(root: &Path) -> anyhow::Result<()> {
    for folder in ["work/dir/sub", "work/empty", "work/locked", "outside"] {
        fs::create_dir_all(root.join(folder))?;
    }
    for (path, text) in [("a.txt", "a"), ("b é.txt", "b"), ("dir/one.txt", "one"), ("dir/sub/two.txt", "two"), ("run.sh", "#!/bin/sh\n"), ("../outside/secret.txt", "s"), ("locked/in.txt", "l")] {
        fs::write(root.join("work").join(path), text)?;
    }
    fs::hard_link(root.join("work/a.txt"), root.join("work/hard.txt"))?;
    for (target, link) in [("a.txt", "link.txt"), ("dir", "linked"), ("../outside", "out"), ("nowhere", "broken"), (".", "self"), ("../../dir", "dir/sub/up")] {
        symlink(target, root.join("work").join(link))?;
    }
    fs::set_permissions(root.join("work/run.sh"), fs::Permissions::from_mode(0o750))?;
    fs::set_permissions(root.join("work/locked"), fs::Permissions::from_mode(0o555))?;
    Ok(())
}

/// Every entry in order: its path, then its text, its link's target or its mode.
fn listed(root: &Path, folder: &Path) -> anyhow::Result<Vec<Value>> {
    let mut entries: Vec<_> = fs::read_dir(folder)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    let mut all = Vec::new();
    for entry in entries {
        let path = entry.path();
        let name = path.strip_prefix(root)?.display().to_string();
        let kind = fs::symlink_metadata(&path)?;
        let mode = format!("{:o}", kind.permissions().mode() & 0o777);
        if kind.file_type().is_symlink() {
            all.push(json!([name, "link", fs::read_link(&path)?]));
        } else if kind.is_dir() {
            all.push(json!([name, "folder", mode]));
            all.extend(listed(root, &path)?);
        } else {
            all.push(json!([name, "file", mode, fs::read_to_string(&path)?]));
        }
    }
    Ok(all)
}

fn operations() -> Vec<Value> {
    let paths = [
        "a.txt", "b é.txt", "new.txt", "new/deep/er.txt", "new/", "new\\", "dir", "dir/", "dir/one.txt", "dir/new.txt", "empty", "empty/x", "./a.txt", "./dir/./one.txt",
        "../outside/x", "dir/../a.txt", "/tmp/x", "", " ", ".", "./", "link.txt", "link.txt/x", "linked", "linked/one.txt", "linked/new.txt", "linked/sub", "out",
        "out/secret.txt", "out/new.txt", "broken", "broken/x", "self", "self/a.txt", "self/dir", "self/self", "a.txt/x", "locked/new.txt", "locked/in.txt", "gone.txt",
        "gone/x", "hard.txt", "A.TXT", "DIR", "dir/sub/up", "dir/sub/up/one.txt", "run.sh", " spaced ", "c:\\x",
    ];
    let mut all = vec![json!(null), json!({}), json!("text"), json!({"kind": null}), json!({"kind": 1}), json!({"kind": " "}), json!({"kind": "explode"})];
    for path in paths {
        for kind in ["create", "create_file", "create_directory", "stat"] {
            all.push(json!({"kind": kind, "path": path}));
        }
        all.push(json!({"kind": "delete", "paths": [path]}));
        for (kind, there) in [("rename", "moved/to.txt"), ("copy", "copied/to"), ("move", "empty/x")] {
            all.push(json!({"kind": kind, "source": path, "destination": there}));
        }
        for (kind, from) in [("rename", "a.txt"), ("move", "dir"), ("copy", "dir"), ("rename", "link.txt"), ("copy", "linked")] {
            all.push(json!({"kind": kind, "source": from, "destination": path}));
        }
    }
    for pattern in [
        "{a,b}.txt", "n{1,2}/{x,y}", "n{1..3}", "n{01..10}", "n{3..1}", "n{1..10..3}", "n{10..1..-4}", "n{1..3..0}", "n{1..3..-1}", "n{a..e}", "n{a..e..2}", "n{e..a}", "n{1..300}",
        "n{1..256}", "n{1..257}", "{1..20}{1..20}", "n{", "n}", "n{a", "n{a}}", "n{{a,b},c}", "n{a,{b,c}d}", "n{}", "n{,x}", "n{a..}", "n{..a}", "n{1.2}", "n{1...3}", "n{ab..cd}", "n{-3..2}",
        "n{+1..+3}", "n{1..x}", "n{é..ê}", "n{x,x}", "n{a,A}", "{a,b}/", "n{1..2}{a,b}/x{,y}", "n{a,b/}", "{,}", "n{9223372036854775806..9223372036854775807}", "n{1..3..x}", "n{0x1..3}", "n{ 1..3}",
        "n{\u{d7fe}..\u{e001}}", "n{1..2..1..1}", "x{a}y", "x{a.b}y",
    ] {
        for kind in ["create", "create_file", "create_directory"] {
            all.push(json!({"kind": kind, "path": pattern}));
        }
    }
    for targets in [
        json!(null), json!([]), json!("a.txt"), json!([1]), json!(["a.txt", 1]), json!(["a.txt", "a.txt"]), json!(["a.txt", "hard.txt"]), json!(["dir", "dir/one.txt"]), json!(["dir/one.txt", "dir"]),
        json!(["linked", "linked/one.txt"]), json!(["linked/one.txt", "dir/one.txt"]), json!(["linked/one.txt", "dir"]), json!(["link.txt", "a.txt"]), json!(["dir", "a.txt", "empty"]),
        json!(["a.txt", "gone.txt"]), json!(["a.txt", "locked/in.txt", "run.sh"]), json!(["a.txt", "../outside"]), json!(["."]), json!([""]), json!(["self/dir", "dir/sub"]),
    ] {
        all.push(json!({"kind": "delete", "paths": targets}));
        all.push(json!({"kind": "restore", "paths": targets}));
    }
    // Only ones that fail before anything gets moved.
    for targets in [json!([]), json!(["gone.txt"]), json!(["."]), json!(["/tmp"]), json!([null])] {
        all.push(json!({"kind": "trash", "paths": targets}));
    }
    for kind in ["rename", "move", "copy"] {
        for (from, to) in [("dir", "dir/sub/x"), ("dir", "linked/x"), ("linked", "linked/x"), ("linked", "dir/x"), ("a.txt", "a.txt"), ("a.txt", "A.txt"), ("dir/sub", "dir/x"), ("out", "x"), ("broken", "x")] {
            all.push(json!({"kind": kind, "source": from, "destination": to}));
        }
        all.push(json!({"kind": kind, "source": "a.txt"}));
        all.push(json!({"kind": kind, "destination": "a.txt"}));
        all.push(json!({"kind": kind, "source": 1, "destination": "x"}));
    }
    all
}
