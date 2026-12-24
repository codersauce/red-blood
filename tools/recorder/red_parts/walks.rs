//! Writes down which files red's code exploring finds in a folder, for `red/syntax/fixtures`. Part of `tools/recorder`, not of red.
//! Every source file in a tree defines `f`, so the places of `f` are the files that were read.
use std::path::Path;

use serde_json::{json, Value};

use super::lines;
use crate::explore::*;
use crate::highlighter::LanguageRegistry;

/// A file with this text. In the text, `{root}` stands for the folder of the tree.
fn file(path: &str, text: &str) -> Value {
    json!({"path": path, "text": text})
}

fn source(path: &str) -> Value {
    file(path, "fn f(){}\n")
}

/// Bytes that aren't UTF-8.
fn raw(path: &str, bytes: &[u8]) -> Value {
    json!({"path": path, "bytes": bytes})
}

/// A text, then a comment that fills the file up to this size.
fn padded(path: &str, text: &str, size: usize) -> Value {
    json!({"path": path, "text": text, "size": size})
}

fn link(path: &str, target: &str) -> Value {
    json!({"path": path, "link": target})
}

fn folder(path: &str) -> Value {
    json!({"path": path})
}

fn deep(depth: usize) -> Value {
    source(&format!("{}a.rs", "d/".repeat(depth)))
}

fn trees() -> Vec<(&'static str, &'static str, Vec<Value>)> {
    let two = || vec![source("a.rs"), source("b.rs")];
    let with = |more: Vec<Value>| [two(), more].concat();
    vec![
        ("hidden and excluded names", "", with(vec![
            source(".h.rs"), source(".h/a.rs"), source("target/a.rs"), source("vendor/a.rs"), source("dist/a.rs"),
            source("node_modules/a.rs"), source("x/target/a.rs"), source("targets/a.rs"),
        ])),
        (".gitignore without a repository", "", with(vec![file(".gitignore", "a.rs\n")])),
        (".gitignore in a repository", "", with(vec![folder(".git"), file(".gitignore", "a.rs\n")])),
        (".ignore needs no repository", "", with(vec![file(".ignore", "a.rs\n")])),
        (".ignore wins over .gitignore", "", with(vec![folder(".git"), file(".gitignore", "*.rs\n"), file(".ignore", "!a.rs\n")])),
        ("a hidden file that is let in", "", with(vec![source(".h.rs"), file(".ignore", "!.h.rs\n")])),
        (".rgignore", "", with(vec![file(".rgignore", "a.rs\n")])),
        ("rules of a folder above", "in", vec![
            file(".ignore", "a.rs\n"), file(".gitignore", "b.rs\n"), folder(".git"), source("in/a.rs"), source("in/b.rs"), source("in/c.rs"),
        ]),
        ("rules of a folder above, without a repository", "in", vec![
            file(".ignore", "a.rs\n"), file(".gitignore", "b.rs\n"), source("in/a.rs"), source("in/b.rs"),
        ]),
        ("a repository inside a repository", "", with(vec![
            folder(".git"), file(".gitignore", "a.rs\n"), folder("in/.git"), source("in/a.rs"), source("in/b.rs"),
        ])),
        ("a Jujutsu repository inside a repository", "", with(vec![
            folder(".git"), file(".gitignore", "a.rs\n"), folder("in/.jj"), source("in/a.rs"), source("in/b.rs"),
        ])),
        ("a Jujutsu repository alone", "", with(vec![folder(".jj"), file(".gitignore", "a.rs\n")])),
        ("info/exclude", "", with(vec![file(".git/info/exclude", "a.rs\n")])),
        ("a worktree with an absolute path", "tree", vec![
            file("main/.git/info/exclude", "a.rs\n"), file("main/.git/worktrees/tree/commondir", "../..\n"),
            file("tree/.git", "gitdir: {root}/main/.git/worktrees/tree\n"), source("tree/a.rs"), source("tree/b.rs"),
        ]),
        ("a worktree with a relative path", "tree", vec![
            file("main/.git/info/exclude", "a.rs\n"), file("main/.git/worktrees/tree/commondir", "../..\n"),
            file("tree/.git", "gitdir: ../main/.git/worktrees/tree\n"), source("tree/a.rs"), source("tree/b.rs"),
        ]),
        ("a submodule without a common folder", "", with(vec![
            file("m/info/exclude", "a.rs\n"), file(".git", "gitdir: {root}/m\n"), file(".gitignore", "b.rs\n"),
        ])),
        ("an ignore file over 4 MiB", "", with(vec![padded(".ignore", "a.rs\n", 4 * 1024 * 1024 + 1)])),
        ("a rule that isn't UTF-8", "", with(vec![raw(".ignore", b"[a\xff].rs\nb.rs\n")])),
        ("a rule that isn't a pattern", "", with(vec![file(".ignore", "a[.rs\nb.rs\n")])),
        ("a byte order mark and Windows line ends", "", with(vec![file(".ignore", "\u{feff}a.rs\r\nb.rs\r\n")])),
        ("links inside", "", with(vec![link("c.rs", "a.rs"), source("real/a.rs"), link("linked", "real")])),
        ("a link to a file as the start", "b.rs", vec![source("a.rs"), link("b.rs", "a.rs")]),
        ("a link to a folder as the start", "linked", vec![source("real/a.rs"), link("linked", "real")]),
        ("a file as the start", "a.rs", two()),
        ("sixteen folders deep", "", vec![deep(14), deep(15), deep(16)]),
    ]
}

fn build(root: &Path, entry: &Value) -> anyhow::Result<()> {
    let path = root.join(entry["path"].as_str().expect("a path"));
    std::fs::create_dir_all(path.parent().expect("a folder"))?;
    if let Some(target) = entry["link"].as_str() {
        std::os::unix::fs::symlink(target, path)?;
    } else if let Some(bytes) = entry["bytes"].as_array() {
        std::fs::write(path, bytes.iter().map(|byte| byte.as_u64().expect("a byte") as u8).collect::<Vec<_>>())?;
    } else if let Some(text) = entry["text"].as_str() {
        let mut text = text.replace("{root}", &root.to_string_lossy());
        if let Some(size) = entry["size"].as_u64() {
            text.push_str(&"#".repeat(size as usize - text.len()));
        }
        std::fs::write(path, text)?;
    } else {
        std::fs::create_dir_all(path)?;
    }
    Ok(())
}

pub fn run(fixtures: &Path) -> anyhow::Result<()> {
    let registry = LanguageRegistry::bundled();
    let work = std::env::current_dir()?.canonicalize()?.join("walks");
    let mut rows = Vec::new();
    for (index, (name, start, tree)) in trees().into_iter().enumerate() {
        let root = work.join(index.to_string());
        std::fs::create_dir_all(&root)?;
        for entry in &tree {
            build(&root, entry)?;
        }
        let mut found = Index::default();
        let stats = found.scan_workspace(&root.join(start), &registry);
        let mut files: Vec<_> = found.definitions("f").map(|at| at.file.replace(&format!("{}/", root.display()), "")).collect();
        files.sort();
        rows.push(json!({"name": name, "start": start, "tree": tree, "files": files, "count": stats.files, "message": stats.message}));
    }
    std::fs::write(fixtures.join("walks.jsonl"), lines(rows))?;
    Ok(())
}
