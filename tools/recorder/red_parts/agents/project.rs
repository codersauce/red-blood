//! How agents list, search, read and compare the files of a project, asked in folders made for it.
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
    sync::{atomic::AtomicBool, Arc},
};

use anyhow::ensure;
use serde_json::{json, Value};
use tokio::sync::Mutex;

use super::super::Random;
use crate::{
    agent_tools::{dispatch::ToolContext, EditorToolCall, EditorToolRequest, ToolHost},
    inline_context::{InlineContextCall, InlineContextSnapshot, VisibleText},
};

/// The editor's side: tells what it was asked, at revision 5.
struct Editor;

#[async_trait::async_trait]
impl ToolHost for Editor {
    async fn read_file(&mut self, _: &str, path: &str, start: usize, count: usize) -> anyhow::Result<Value> {
        Ok(json!({"revision": 5, "asked": ["read_file", path, start, count]}))
    }
    async fn write_file(&mut self, _: &str, path: &str, revision: u64, content: String) -> anyhow::Result<Value> {
        Ok(json!({"revision": 5, "asked": ["write_file", path, revision, content]}))
    }
    async fn editor_tool(&mut self, request: EditorToolRequest) -> anyhow::Result<Value> {
        ensure!(!matches!(request.call, EditorToolCall::ReadFile { .. }), "unexpected");
        Ok(json!({"revision": 5, "asked": ["editor"]}))
    }
}

fn answer(result: anyhow::Result<Value>, root: &Path) -> Value {
    let value = result.unwrap_or_else(|error| json!({"refused": error.to_string()}));
    let shown = value.to_string().replace(root.to_str().unwrap(), "ROOT").replace(root.parent().unwrap().to_str().unwrap(), "ABOVE");
    serde_json::from_str(&shown).unwrap()
}

async fn pane(root: &Path, sensitive: bool, tool: &str, arguments: Value) -> Value {
    let context = ToolContext {
        session_id: "s", turn: None, cancelled: Arc::new(AtomicBool::new(false)), cwd: root.into(), allow_sensitive_paths: sensitive,
    };
    answer(context.call(&Mutex::new(Editor), tool, arguments).await, root)
}

/// `[tool, arguments, answer]` for the tools that `EditorToolCall::parse` doesn't read.
pub async fn pane_calls() -> Vec<Value> {
    let numbers = [
        json!(null), json!(true), json!(-1), json!(0), json!(1), json!(5), json!(6), json!(1000), json!(1001), json!(1.5), json!(u64::MAX),
        json!("é\"1"), json!([1, "a"]), json!({"b": 1, "a": 2}),
    ];
    let mut calls = vec![
        ("read_file", json!({})), ("read_file", json!({"path": 1})), ("read_file", json!([])), ("read_file", json!({"path": "a"})),
        ("write_file", json!({})), ("write_file", json!({"path": "a", "content": "x"})), ("write_file", json!({"path": "a", "expected_revision": 3})),
        ("search_files", json!({})), ("search_files", json!({"query": ""})), ("search_files", json!({"query": "q".repeat(1025)})),
        ("open_file", json!({"path": "a"})), ("lsp_status", json!({})), ("run", json!({})), ("get_editor_state", json!({"x": 1})),
    ];
    for number in numbers {
        for name in ["start_line", "line_count", "expected_revision"] {
            calls.push(("read_file", json!({"path": "a", name: number})));
        }
        calls.push(("write_file", json!({"path": "a", "content": "x", "expected_revision": number})));
        calls.push(("list_files", json!({"limit": number})));
        calls.push(("list_files", json!({"offset": number})));
    }
    let root = Folder::new("calls");
    let mut rows = Vec::new();
    for (tool, arguments) in calls {
        rows.push(json!([tool, arguments, pane(&root.0, false, tool, arguments.clone()).await]));
    }
    rows
}

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::current_dir().unwrap().canonicalize().unwrap().join(format!("project-{name}"));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

/// `[path, text]`, `[path, text, times]`, `[path, null, target of a link]` or `[path]` for a file with bytes that aren't text.
fn write_files(root: &Path, files: &[Value]) {
    for file in files {
        let path = root.join(file[0].as_str().unwrap());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let _ = std::fs::remove_file(&path);
        match (&file[1], &file[2]) {
            (Value::String(text), times) => std::fs::write(path, text.repeat(times.as_u64().unwrap_or(1) as usize)).unwrap(),
            (_, Value::String(target)) => std::os::unix::fs::symlink(target, path).unwrap(),
            _ => std::fs::write(path, b"needle \xff\xfe\n").unwrap(),
        }
    }
}

fn git(root: &Path, arguments: &[&str]) {
    let output = Command::new("git").arg("-C").arg(root).args(arguments)
        .env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_DATE", "2026-01-02T03:04:05Z").env("GIT_COMMITTER_DATE", "2026-01-02T03:04:05Z")
        .output().unwrap();
    assert!(output.status.success(), "{arguments:?}: {}", String::from_utf8_lossy(&output.stderr));
}

/// What's committed (null without a repository), the files, the folder the agent works in, open buffers as
/// `[path, text or null, revision, unsaved]`, whether it may see secrets, and the requests.
struct Project {
    committed: Value,
    files: Vec<Value>,
    root: &'static str,
    open: Vec<Value>,
    sensitive: bool,
    requests: Vec<(&'static str, Value)>,
}

async fn play(number: usize, project: Project) -> Value {
    let folder = Folder::new(&number.to_string());
    if let Some(committed) = project.committed.as_array() {
        git(&folder.0, &["init", "-q", "-b", "main"]);
        if !committed.is_empty() {
            write_files(&folder.0, committed);
            git(&folder.0, &["add", "-A", "-f"]);
            git(&folder.0, &["-c", "user.name=Red Test", "-c", "user.email=red@example.invalid", "commit", "-qm", "first"]);
        }
    }
    write_files(&folder.0, &project.files);
    let root = if project.root.is_empty() { folder.0.clone() } else { folder.0.join(project.root) };
    let mut played = Vec::new();
    for (tool, arguments) in &project.requests {
        let inline = match InlineContextCall::parse(tool, arguments.clone()) {
            Err(error) => json!({"refused": error.to_string()}),
            Ok(call) => {
                let visible = project.open.iter().map(|open| (open[0].as_str().unwrap().to_string(), open[1].as_str().map(|text| VisibleText {
                    content: text.into(), revision: open[2].as_u64().unwrap(), dirty: open[3].as_bool().unwrap(),
                }))).collect::<BTreeMap<_, _>>();
                let snapshot = InlineContextSnapshot { root: root.clone(), visible, allow_sensitive_paths: project.sensitive };
                answer(snapshot.execute(call).await, &folder.0)
            }
        };
        let paned = if matches!(*tool, "list_files" | "search_files") { pane(&root, project.sensitive, tool, arguments.clone()).await } else { Value::Null };
        played.push(json!([tool, arguments, inline, paned]));
    }
    json!([project.committed, project.files, project.root, project.open, project.sensitive, played])
}

fn list() -> (&'static str, Value) { ("list_files", json!({})) }
fn search(query: &str) -> (&'static str, Value) { ("search_files", json!({"query": query})) }
fn read(path: &str) -> (&'static str, Value) { ("read_file", json!({"path": path})) }
fn page(path: &str, start: u64, count: u64) -> (&'static str, Value) { ("read_file", json!({"path": path, "start_line": start, "line_count": count})) }
fn diff(path: &str) -> (&'static str, Value) { ("read_git_diff", json!({"path": path})) }

fn chosen() -> Vec<Project> {
    let secrets = || vec![
        json!(["safe.c", "needle\n"]), json!([".gitignore", "ignored.c\n"]), json!(["ignored.c", "needle\n"]), json!([".env", "needle\n"]),
        json!(["credential.txt", "needle\n"]), json!(["private.pem", "needle\n"]), json!(["secrets/value.c", "needle\n"]),
        json!([".git/config", "needle\n"]), json!([".hg/store", "needle\n"]), json!(["nested/.jj/x", "needle\n"]), json!([".hidden/a", "needle\n"]),
        json!(["binary.c", "needle\0data"]), json!(["bytes.c"]), json!(["large.c", "x", 512 * 1024 + 1]), json!(["edge.c", "x", 512 * 1024]),
        json!(["link.c", null, "safe.c"]), json!(["folder-link", null, "nested"]), json!(["nested/deep.c", "a needle here\r\nneedle\rneedle"]),
    ];
    let paths = [
        "safe.c", "./safe.c", "nested/../safe.c", "../outside.c", "", ".", "nested", "ignored.c", ".env", "credential.txt", "private.pem",
        "secrets/value.c", ".git/config", ".GIT/config", ".hg/store", "nested/.jj/x", ".hidden/a", "binary.c", "bytes.c", "large.c", "edge.c",
        "link.c", "folder-link/deep.c", "nested/deep.c", "missing.c", "/etc/passwd", "safe.c/x",
    ];
    let looking = || [list(), search("needle"), search("nothing"), search("")].into_iter().chain(paths.iter().map(|path| read(path))).collect::<Vec<_>>();
    let mut projects = vec![
        Project { committed: Value::Null, files: secrets(), root: "", open: vec![], sensitive: false, requests: looking() },
        Project { committed: Value::Null, files: secrets(), root: "", open: vec![], sensitive: true, requests: looking() },
        // The ignore files count in a repository.
        Project {
            committed: json!([]), files: secrets().into_iter().filter(|file| file[0] != ".git/config").collect(), root: "", open: vec![],
            sensitive: false, requests: looking(),
        },
        Project {
            committed: Value::Null, files: secrets(), root: "", sensitive: false, requests: looking(),
            open: vec![
                json!(["safe.c", "unsaved needle\nsecond\n", 7, true]), json!(["new/file.c", "needle", 1, true]), json!(["binary.c", null, 2, false]),
                json!([".env", "needle", 3, false]), json!(["large.c", "small\0", 4, false]), json!(["ignored.c", "needle", 5, false]),
            ],
        },
        Project { committed: Value::Null, files: vec![json!(["real/a.c", "a\n"]), json!(["alias", null, "real"])], root: "alias", open: vec![], sensitive: false, requests: vec![list(), search("a"), read("a.c")] },
        Project { committed: Value::Null, files: vec![json!(["a.c", "a\n"])], root: "a.c", open: vec![], sensitive: false, requests: vec![list(), read("a.c")] },
        Project { committed: Value::Null, files: vec![json!(["a.c", "a\n"])], root: "missing", open: vec![], sensitive: false, requests: vec![list(), read("a.c")] },
        Project {
            committed: Value::Null, root: "", open: vec![], sensitive: false,
            files: vec![
                json!(["many.c", "line of text\n", 250]), json!(["long.c", "é", 33_000]), json!(["wide.c", "0123456789abcdef0123456789abcdé\n", 1100]),
                json!(["empty.c", ""]), json!(["open.c", "one\ntwo"]), json!(["snippets.c", "find é".repeat(80) + "\n", 150]),
            ],
            requests: vec![
                read("many.c"), page("many.c", 201, 200), page("many.c", 250, 1), page("many.c", 251, 1), page("many.c", 900, 5), page("many.c", 0, 1),
                page("many.c", 1, 201), page("long.c", 1, 1), page("long.c", 2, 1), read("wide.c"), read("empty.c"), read("open.c"), page("open.c", 2, 1),
                search("line"), search("find"), search("é"), search("abcdé"),
            ],
        },
        // More files than an inline request gets. Which ones it sees depends on the folder's order, so it only looks at what's open.
        Project {
            committed: Value::Null, root: "", sensitive: false, open: vec![json!(["zz/open.c", "needle", 1, true])],
            files: (0..1100).map(|number| json!([format!("f{number:04}"), "x"])).collect(), requests: vec![search("needle")],
        },
        // Ignore rules at several depths.
        Project {
            committed: json!([]), root: "", sensitive: false, open: vec![],
            files: vec![
                json!([".gitignore", "*.tmp\n!kept.tmp\n/build/\n"]), json!(["ignored.tmp", "x"]), json!(["kept.tmp", "x"]), json!(["build/a", "x"]),
                json!(["nested/build/a", "x"]), json!(["nested/.ignore", "ignored.rs\n!back.tmp\n"]), json!(["nested/ignored.rs", "x"]),
                json!(["nested/back.tmp", "x"]), json!(["nested/visible.rs", "x"]), json!([".git/info/exclude", "excluded\n"]), json!(["excluded", "x"]),
                json!(["Credentials/value.rs", "x"]), json!(["a-b", "x"]), json!(["a/b", "x"]), json!(["a.b", "x"]),
            ],
            requests: vec![list(), search("x"), read("nested/back.tmp"), read("nested/ignored.rs"), read("excluded"), read("nested/build/a"), read("build/a")],
        },
        // Git's own ignore files count from a repository on, also when it's below the folder.
        Project {
            committed: Value::Null, root: "", sensitive: false, open: vec![],
            files: vec![
                json!([".gitignore", "a.c\n"]), json!([".ignore", "b.c\n"]), json!(["a.c", "x"]), json!(["b.c", "x"]), json!(["everywhere.txt", "x"]),
                json!(["in/.git/HEAD", "ref: refs/heads/main\n"]), json!(["in/.git/info/exclude", "excluded\n"]), json!(["in/.gitignore", "c.c\n"]),
                json!(["in/a.c", "x"]), json!(["in/b.c", "x"]), json!(["in/c.c", "x"]), json!(["in/excluded", "x"]), json!(["in/everywhere.txt", "x"]),
                json!(["in/deep/c.c", "x"]), json!(["in/deep/.git", "gitdir: nowhere\n"]), json!(["in/deep/d.c", "x"]), json!(["out/c.c", "x"]),
            ],
            requests: vec![list(), search("x"), read("a.c"), read("in/a.c"), read("in/c.c"), read("everywhere.txt"), read("in/everywhere.txt")],
        },
    ];
    projects.extend(compared());
    projects
}

/// Folders where an inline request asks what changed since the last commit.
fn compared() -> Vec<Project> {
    let committed = json!([
        ["src/main.c", "one\ntwo\nthree\n"], ["src/gone.c", "gone\n"], ["src/binary.c", "a\0b"], ["src/bytes.c"], ["src/large.c", "x\n", 262_145],
        ["src/crlf.c", "a\r\nb\r\n"], ["src/same.c", "same"], ["src/big.c", "a line of text\n", 3000], ["src/é.c", "x\n"],
    ]);
    let files = vec![
        json!(["src/main.c", "one\nTWO\nthree"]), json!(["src/new.c", "new\n"]), json!(["src/binary.c", "text\n"]), json!(["src/bytes.c", "text\n"]),
        json!(["src/large.c", "x\n"]), json!(["src/crlf.c", "a\nb\r\nc"]), json!(["src/big.c", "b line of text\n", 3000]), json!(["src/é.c", "y\n"]),
    ];
    let names = ["main.c", "gone.c", "new.c", "binary.c", "bytes.c", "large.c", "crlf.c", "same.c", "big.c", "é.c", "missing.c", ".env"];
    let below = names.iter().map(|name| diff(name)).collect();
    let above = names.iter().map(|name| diff(&format!("src/{name}"))).collect();
    let open = vec![json!(["main.c", "unsaved\n", 9, true])];
    vec![
        Project { committed: committed.clone(), files: files.clone(), root: "src", open, sensitive: false, requests: below },
        Project { committed, files, root: "", open: vec![], sensitive: false, requests: above },
        Project { committed: json!([]), files: vec![json!(["a.c", "a\n"])], root: "", open: vec![], sensitive: false, requests: vec![diff("a.c")] },
        Project { committed: Value::Null, files: vec![json!(["a.c", "a\n"])], root: "", open: vec![], sensitive: false, requests: vec![diff("a.c")] },
    ]
}

fn generated(random: &mut Random) -> Project {
    let folders = ["", "", "src/", "src/deep/", ".config/", "target/", "secret-plans/"];
    let names = ["a.rs", "b.txt", ".env.local", "key.pem", ".hidden", "é.md", "main.RS", "note~", "id_rsa", "everywhere.txt"];
    let rules = ["*.rs\n", "!a.rs\n", "/b.txt\n", "target\n", "src/\n", "src/*\n!src/deep/\n", "# x\n\n.hidden\n", "**/deep/*.txt\n", "[ab].*\n", "é.md\n"];
    let texts = ["one\ntwo\n", "needle\n", "two needle\r\nneedles", "", "\n\nneedle\u{2028}x\n"];
    let path = |random: &mut Random| format!("{}{}", folders[random.below(folders.len())], names[random.below(names.len())]);
    let mut files = (0..3 + random.below(12)).map(|_| json!([path(random), texts[random.below(texts.len())]])).collect::<Vec<_>>();
    for name in [".gitignore", ".ignore"] {
        for folder in ["", "src/", "src/deep/"] {
            if random.below(3) == 0 {
                let text = (0..1 + random.below(3)).map(|_| rules[random.below(rules.len())]).collect::<String>();
                files.push(json!([format!("{folder}{name}"), text]));
            }
        }
    }
    let open = (0..random.below(4)).map(|number| json!([path(random), texts[random.below(texts.len())], number, random.below(2) == 0])).collect();
    let mut requests = vec![list(), search("needle"), search("two")];
    requests.extend((0..4).map(|_| read(&path(random))));
    Project {
        committed: if random.below(2) == 0 { json!([]) } else { Value::Null },
        files, root: ["", "", "", "src"][random.below(4)], open, sensitive: random.below(3) == 0, requests,
    }
}

pub async fn projects() -> Vec<Value> {
    let random = &mut Random(9);
    // Git's ignore file for all repositories. The home folder belongs to the recorder.
    let global = Path::new(&std::env::var("XDG_CONFIG_HOME").unwrap()).join("git");
    std::fs::create_dir_all(&global).unwrap();
    std::fs::write(global.join("ignore"), "everywhere.txt\n").unwrap();
    let mut rows = Vec::new();
    for project in chosen().into_iter().chain((0..80).map(|_| generated(random))) {
        rows.push(play(rows.len(), project).await);
    }
    rows
}
