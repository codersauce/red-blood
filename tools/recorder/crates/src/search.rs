//! Workspace search in red's crates/red-workspace-search. The folders come from trees.json, which our test reads too.

use red_workspace_search::{Outcome, Query, Visibility, WorkspaceSearch};
use serde_json::{json, Value as Json};
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

const TREES: &str = "red/search/fixtures/trees.json";

/// Everything is written below here, and removed again.
fn workplace() -> PathBuf {
    let place = std::env::current_dir().unwrap().join(format!(".rust/search-{}", std::process::id()));
    fs::create_dir_all(&place).unwrap();
    place.canonicalize().unwrap()
}

pub fn record() {
    let trees: Json = serde_json::from_str(&fs::read_to_string(TREES).unwrap()).unwrap();
    let place = workplace();
    let home = place.join("home");
    std::env::set_var("HOME", &home);
    std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
    for tree in trees["trees"].as_array().unwrap() {
        // Rust's `ignore` overlooks an `excludesFile` with a space in its path, a bug that the port doesn't copy.
        // So Rust gets the same file under a name without one.
        let files = tree.get("home").unwrap_or(&trees["home"]).to_string().replace("my ignore", "my-ignore");
        write_tree(&home, &serde_json::from_str(&files).unwrap());
        let folder = place.join("tree");
        write_tree(&folder, &tree["files"]);
        let root = folder.join(tree["root"].as_str().unwrap_or(""));
        for query in tree["queries"].as_array().unwrap() {
            let (pattern, flags) = (query[0].as_str().unwrap(), query[1].as_str().unwrap());
            let answer = answer(&root, pattern, flags).to_string().replace(place.to_str().unwrap(), "PLACE");
            println!(r#"{{"tree":{},"pattern":{},"flags":{},{}"#, tree["name"], query[0], query[1], &answer[1..]);
        }
        open_again(&folder, &tree["files"]);
        fs::remove_dir_all(folder).unwrap();
        fs::remove_dir_all(&home).unwrap();
    }
    fs::remove_dir_all(place).unwrap();
}

/// Contents are a text, or an object that says how to make them. See the README.
fn write_tree(folder: &Path, files: &Json) {
    fs::create_dir_all(folder).unwrap();
    for (name, content) in files.as_object().unwrap() {
        let path = folder.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        if let Some(text) = content.as_str() {
            fs::write(path, text).unwrap();
        } else if let Some(target) = content["link"].as_str() {
            symlink(target, path).unwrap();
        } else if let Some(hex) = content["hex"].as_str() {
            let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
            fs::write(path, bytes).unwrap();
        } else if let Some(repeat) = content["repeat"].as_array() {
            let text = repeat[0].as_str().unwrap().repeat(repeat[1].as_u64().unwrap() as usize);
            fs::write(path, text + content["end"].as_str().unwrap()).unwrap();
        } else if let Some(text) = content["closed"].as_str() {
            fs::write(&path, text).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0)).unwrap();
        } else {
            fs::create_dir_all(&path).unwrap();
            if content["closed_folder"] == true {
                fs::set_permissions(path, fs::Permissions::from_mode(0)).unwrap();
            }
        }
    }
}

fn open_again(folder: &Path, files: &Json) {
    for (name, content) in files.as_object().unwrap() {
        if content["closed_folder"] == true {
            fs::set_permissions(folder.join(name), fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
}

/// Asks before the index is there and after, and expects the same.
fn answer(root: &Path, pattern: &str, flags: &str) -> Json {
    let has = |flag| flags.split(' ').any(|word| word == flag);
    let visibility = Visibility { hidden: has("hidden"), ignored: has("ignored"), follow: has("follow") };
    let query = Query { pattern: pattern.to_string(), regex: has("regex"), visibility };
    let mut engine = WorkspaceSearch::default();
    let cancel = AtomicBool::new(false);
    let mut first: Option<Json> = None;
    for _ in 0..2000 {
        let (shown, is_ready) = match engine.search(root, &query, &cancel) {
            Ok(outcome) => (json!({"matches": rows(&outcome), "truncated": outcome.truncated, "error": outcome.error}), outcome.index_ready),
            Err(error) => (json!({"refused": error.to_string()}), true),
        };
        assert_eq!(first.get_or_insert_with(|| shown.clone()), &shown, "{root:?} {pattern:?} {flags}");
        if is_ready || pattern.is_empty() {
            return shown;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("no index for {root:?}")
}

/// `[path, line, detail, spans, spans in the detail]`, sorted, because several threads search.
fn rows(outcome: &Outcome) -> Vec<Json> {
    let mut rows: Vec<_> = outcome.matches.iter().collect();
    rows.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    rows.iter().map(|row| json!([row.path.to_str().unwrap(), row.line, row.detail, row.spans, row.detail_matches])).collect()
}

/// What the search says about patterns that it can't use. The list of the project search shows this text.
pub fn record_refusals() {
    let empty = workplace();
    for pattern in [
        "(", ")", "a(b", "(a))", "((", "(?:a", "(?i", "(?z)a", "(?", "(?<n", "(?<1>a)", "(?<n>a)(?<n>b)", "[", "[a", "a[b-", "[z-a]",
        "[[:foo:]]", "[]", "*", "a**", "+a", "?", "a|*", "(*)", "a{", "a{2", "a{2,1}", "a{,", "{2}", "a{99999999999}", "\\", "a\\", "\\q",
        "\\8", "\\1", "\\xg", "\\x{110000}", "\\x{}", "\\u12", "\\p{Foo}", "\\pX", "\\p{", "(?=a)", "(?!a)", "(?<=a)", "(?<!a)b", "a\n", "\\n",
        "a\nb(", "[\\n]", "\0", "\\x00", "a\\x00b", "größe(", "日本[", "é\\q", "a{1000}{1000}{1000}",
    ] {
        let query = Query { pattern: pattern.into(), regex: true, visibility: Visibility::default() };
        let refused = WorkspaceSearch::default().search(&empty, &query, &AtomicBool::new(false)).err().map(|e| e.to_string());
        println!("{}", json!({"pattern": pattern, "refused": refused}));
    }
    fs::remove_dir_all(empty).unwrap();
}

/// Times searches in red's own source, or in the folder given: the first one, and the median of nine more once the
/// index is there. `()` changes nothing about a pattern, except that Rust red doesn't use its index then.
pub fn show_speed() {
    let root = PathBuf::from(std::env::args().nth(2).unwrap_or(".rust/red-plain".into())).canonicalize().unwrap();
    for (pattern, regex) in [
        ("scroll_offset", false), ("scroll_offset()", true), ("workspace", false), ("workspace()", true),
        ("nowhere to be found", false), ("nowhere to be found()", true), ("self", false),
        (r"fn \w+_line\(", true), (r"\w+\s+\w+ing", true),
    ] {
        let query = Query { pattern: pattern.into(), regex, visibility: Visibility::default() };
        let mut engine = WorkspaceSearch::default();
        let mut time = || {
            let start = Instant::now();
            let outcome = engine.search(&root, &query, &AtomicBool::new(false)).unwrap();
            (start.elapsed(), outcome.matches.len(), outcome.index_ready)
        };
        let (first, rows, _) = time();
        std::thread::sleep(Duration::from_millis(1500));
        let mut later: Vec<_> = (0..9).map(|_| time()).collect();
        later.sort();
        println!("{pattern:23} {rows:4} rows, first {first:9.1?}, later {:9.1?}, index {}", later[4].0, later[4].2);
    }
}
