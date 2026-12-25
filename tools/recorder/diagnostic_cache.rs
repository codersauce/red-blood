//! Writes down what red keeps of reported problems for its next start, for `red/editor/fixtures/diagnostic_cache.jsonl`. Part of
//! `tools/recorder`, not of red. `setup` puts it at `src/editor/recorder/diagnostic_cache.rs`.
use std::path::Path;

use serde_json::{json, Value};

use super::super::{diagnostic_cache::DiagnosticCache, diagnostics::DiagnosticReportKind, diagnostics::DiagnosticReports};
use crate::{buffer::Buffer, lsp::config::LspConfig};

const FOLDER: &str = "/private/tmp/red/diagnostic_cache";
const CONFIG: &str = r#"
[servers.one]
command = "one"
root_markers = ["Zz.toml", "zz-folder", "deep/er.toml"]
documents = [{ language_id = "zz", file_extensions = ["zz"] }]
[servers.two]
command = "two"
args = ["--b", "--a"]
root_markers = ["Zz.toml"]
documents = [{ language_id = "yy", file_extensions = ["zz", "yy"] }]
env = { B = "2", A = "1" }
initialization_options = { z = 1, a = { c = [1, 2.5, "é"], b = true } }
settings = { z = 1, a = 2 }
"#;
const ONE: &str = "one:{folder}/w";
const TWO: &str = "two:{folder}/w";

struct Scene {
    config: String,
    cache: DiagnosticCache,
    reports: DiagnosticReports,
    open: Vec<(String, String)>,
    steps: Vec<Value>,
}

impl Scene {
    /// Every scene has a project `w` with two files.
    fn new() -> Self {
        let _ = std::fs::remove_dir_all(FOLDER);
        let mut scene = Self {
            config: CONFIG.into(), cache: DiagnosticCache::new(Path::new(FOLDER).join("cache")),
            reports: DiagnosticReports::default(), open: Vec::new(), steps: Vec::new(),
        };
        scene.write("w/Zz.toml", "name = 1\n").write("w/a.zz", "x é\n").write("w/b.zz", "other\r\nlines");
        scene.start(&["w/a.zz"]);
        scene
    }

    fn write(&mut self, file: &str, text: &str) -> &mut Self {
        let path = Path::new(FOLDER).join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
        self.steps.push(json!({"write": file, "text": text}));
        self
    }

    fn delete(&mut self, file: &str) -> &mut Self {
        std::fs::remove_file(Path::new(FOLDER).join(file)).unwrap();
        self.steps.push(json!({"delete": file}));
        self
    }

    /// red starts with these files, as they are on the disk.
    fn start(&mut self, files: &[&str]) -> &mut Self {
        self.cache = DiagnosticCache::new(Path::new(FOLDER).join("cache"));
        self.reports = DiagnosticReports::default();
        self.open.clear();
        self.steps.push(json!({"start": true}));
        self.opens(files)
    }

    fn opens(&mut self, files: &[&str]) -> &mut Self {
        for file in files {
            let text = std::fs::read_to_string(Path::new(FOLDER).join(file)).unwrap();
            self.open.push((file.to_string(), text));
            self.restore(json!({"open": file}));
        }
        self
    }

    /// The user types, or a session brings back what wasn't saved.
    fn types(&mut self, file: &str, text: &str) -> &mut Self {
        for known in &mut self.open {
            if known.0 == file {
                known.1 = text.into();
            }
        }
        self.steps.push(json!({"type": file, "text": text}));
        self
    }

    fn restore(&mut self, mut step: Value) {
        let mut found: Vec<_> = self.cache.load(&self.lsp(), &self.buffers()).into_iter().map(|each| {
            let all = self.reports.restore(each.uri.clone(), each.producer.clone(), each.push, each.pull);
            json!({"uri": each.uri, "producer": each.producer, "shown": all.iter().map(|one| &one.message).collect::<Vec<_>>()})
        }).collect();
        found.sort_by_key(|each| (each["uri"].to_string(), each["producer"].to_string()));
        step["restored"] = json!(found);
        self.steps.push(step);
    }

    fn report(&mut self, producer: &str, file: &str, pulled: bool, messages: &[&str]) -> &mut Self {
        let items: Vec<Value> = messages.iter().map(|text| problem(text)).collect();
        let decoded: Vec<_> = items.iter().map(|item| serde_json::from_value(item.clone()).unwrap()).collect();
        let kind = if pulled { DiagnosticReportKind::Pull } else { DiagnosticReportKind::Push };
        let shown = self.reports.update(&filled(&format!("file://{{folder}}/{file}")), &filled(producer), kind, &decoded);
        let shown: Vec<_> = shown.iter().map(|one| &one.message).collect();
        self.steps.push(json!({"report": file, "producer": producer, "pulled": pulled, "items": items, "shown": shown}));
        self
    }

    /// All cache files as they are after a save. Their names depend on the folder, and the time is always another one.
    fn save(&mut self) -> &mut Self {
        self.cache.mark_dirty();
        let (config, buffers) = (self.lsp(), self.buffers());
        let failed = self.cache.flush(&config, &buffers, &self.reports, true).err().map(|error| error.to_string());
        let mut files: Vec<Value> = self.cached().iter().map(|path| {
            let mut file: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            assert!(file["captured_at_ms"].as_u64().unwrap() > 1_700_000_000_000);
            file["captured_at_ms"] = json!(0);
            for document in file["documents"].as_array_mut().unwrap() {
                // The port's settings of a server have another form, so their hash differs.
                document["server_config_sha256"] = json!([]);
            }
            json!({"name": path.file_name().unwrap().to_str(), "contents": file})
        }).collect();
        files.sort_by_key(|file| file["contents"]["workspace_root"].to_string());
        self.steps.push(json!({"save": true, "files": files, "failed": failed}));
        self
    }

    /// Somebody changes a field of every cache file, or all of it.
    fn damage(&mut self, field: &str, value: Value) -> &mut Self {
        for path in self.cached() {
            let mut file: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            if field.is_empty() { file = value.clone() } else { file[field] = value.clone() }
            std::fs::write(path, file.to_string()).unwrap();
        }
        self.steps.push(json!({"damage": field, "value": value}));
        self
    }

    fn configure(&mut self, from: &str, to: &str) -> &mut Self {
        assert!(self.config.contains(from));
        self.config = self.config.replace(from, to);
        self.steps.push(json!({"config": self.config}));
        self
    }

    fn cached(&self) -> Vec<std::path::PathBuf> {
        let Ok(entries) = std::fs::read_dir(Path::new(FOLDER).join("cache")) else { return Vec::new() };
        entries.map(|entry| entry.unwrap().path()).collect()
    }

    fn lsp(&self) -> LspConfig {
        toml::from_str(&self.config).unwrap()
    }

    fn buffers(&self) -> Vec<Buffer> {
        self.open.iter().map(|(file, text)| Buffer::new(Some(format!("{FOLDER}/{file}")), text.clone())).collect()
    }
}

fn filled(text: &str) -> String {
    text.replace("{folder}", FOLDER)
}

fn problem(message: &str) -> Value {
    let mut item = json!({"range": {"start": {"line": 0, "character": 1}, "end": {"line": 0, "character": 2}}, "message": message});
    if message.len() % 2 == 0 {
        let more = json!({"severity": 2, "code": 7, "source": "checker", "data": {"b": 1, "a": [null]}, "tags": [1],
            "relatedInformation": [{"location": {"uri": "file:///x", "range": item["range"]}, "message": "here"}]});
        for (key, value) in more.as_object().unwrap() {
            item[key] = value.clone();
        }
    }
    item
}

pub fn run(file: &Path) -> anyhow::Result<()> {
    let mut lines = String::new();
    for (name, mut scene) in scenes() {
        let steps = std::mem::take(&mut scene.steps);
        let line = json!({"name": name, "folder": FOLDER, "config": CONFIG, "steps": steps}).to_string();
        lines += &line.replace(FOLDER, "{folder}").replacen("\"folder\":\"{folder}\"", &format!("\"folder\":\"{FOLDER}\""), 1);
        lines += "\n";
    }
    std::fs::write(file, lines)?;
    let _ = std::fs::remove_dir_all(FOLDER);
    Ok(())
}

fn scenes() -> Vec<(&'static str, Scene)> {
    let scene = |change: &dyn Fn(&mut Scene)| {
        let mut scene = Scene::new();
        change(&mut scene);
        scene
    };
    // Something to restore: both kinds of reports for the open file.
    let saved = |change: &dyn Fn(&mut Scene)| {
        scene(&|it| {
            it.report(ONE, "w/a.zz", false, &["pushed"]).report(ONE, "w/a.zz", true, &["asked for", "pushed"]).save();
            change(it);
        })
    };
    vec![
        ("both_kinds_come_back", saved(&|it| { it.start(&["w/a.zz"]); })),
        ("nothing_to_keep", scene(&|it| { it.save().start(&["w/a.zz"]); })),
        ("another_text", saved(&|it| { it.write("w/a.zz", "y\n").start(&["w/a.zz"]); })),
        ("unsaved_text", scene(&|it| {
            it.types("w/a.zz", "typed\n").report(ONE, "w/a.zz", false, &["about typed text"]).save().start(&["w/a.zz"]);
        })),
        ("another_command", saved(&|it| { it.configure("command = \"one\"", "command = \"one\"\nargs = [\"-v\"]").start(&["w/a.zz"]); })),
        ("another_manifest", saved(&|it| { it.write("w/Zz.toml", "name = 2\n").start(&["w/a.zz"]); })),
        ("a_new_manifest", saved(&|it| { it.write("w/Cargo.toml", "[package]\n").start(&["w/a.zz"]); })),
        ("a_new_folder_that_marks_projects", saved(&|it| { it.write("w/zz-folder/x", "").start(&["w/a.zz"]); })),
        ("a_marker_further_down", saved(&|it| { it.write("w/deep/er.toml", "").start(&["w/a.zz"]); })),
        ("a_manifest_without_text", scene(&|it| {
            it.write("w/go.mod", "").write("w/zz-folder/x", "").start(&["w/a.zz"]).report(ONE, "w/a.zz", false, &["one"]).save().start(&["w/a.zz"]);
        })),
        ("fresh_reports_replace_both_kinds", saved(&|it| {
            it.start(&["w/a.zz"]).report(ONE, "w/a.zz", false, &["fresh"]).report(ONE, "w/a.zz", true, &["native"]).save().start(&["w/a.zz"]);
        })),
        ("a_fresh_empty_report", saved(&|it| { it.start(&["w/a.zz"]).report(ONE, "w/a.zz", true, &[]).save().start(&["w/a.zz"]); })),
        ("files_that_are_not_open", scene(&|it| {
            it.report(ONE, "w/b.zz", false, &["elsewhere"]).save().start(&["w/a.zz"]).start(&["w/b.zz"]).write("w/b.zz", "").start(&["w/a.zz"]);
        })),
        ("a_file_that_is_gone", scene(&|it| {
            it.report(ONE, "w/b.zz", false, &["elsewhere"]).report(ONE, "w/c.zz", false, &["never there"]).save().delete("w/b.zz").start(&["w/a.zz"]);
        })),
        ("a_project_that_opens_later", saved(&|it| {
            it.write("v/Zz.toml", "").write("v/c.zz", "z\n").start(&["v/c.zz"]).opens(&["w/a.zz", "w/b.zz"]);
        })),
        ("two_projects", scene(&|it| {
            it.write("v/Zz.toml", "").write("v/c.zz", "z\n").opens(&["v/c.zz"]).report(ONE, "w/a.zz", false, &["w"])
                .report("one:{folder}/v", "v/c.zz", false, &["vv"]).report(ONE, "v/c.zz", false, &["wrong server"]).save().start(&["v/c.zz"]).opens(&["w/a.zz"]);
        })),
        ("two_servers", scene(&|it| {
            it.write("w/c.yy", "c\n").report(TWO, "w/a.zz", false, &["from two"]).report(ONE, "w/a.zz", false, &["from one"]).report(TWO, "w/c.yy", true, &["only two"])
                .save().start(&["w/a.zz"]).report(TWO, "w/a.zz", false, &["new"]);
        })),
        ("a_file_outside_of_every_project", scene(&|it| {
            it.write("c.zz", "c\n").report(ONE, "c.zz", false, &["outside"]).report(ONE, "w/a.txt", false, &["no server"]).save().start(&["w/a.zz"]);
        })),
        ("a_day_later", saved(&|it| { it.damage("captured_at_ms", json!(0)).start(&["w/a.zz"]); })),
        ("from_the_future", saved(&|it| { it.damage("captured_at_ms", json!(99_999_999_999_999u64)).start(&["w/a.zz"]); })),
        ("another_version", saved(&|it| { it.damage("version", json!(2)).start(&["w/a.zz"]); })),
        ("another_root", saved(&|it| { it.damage("workspace_root", json!("/elsewhere")).start(&["w/a.zz"]); })),
        ("another_hash", saved(&|it| { it.damage("workspace_sha256", json!(vec![0; 32])).start(&["w/a.zz"]); })),
        ("a_short_hash", saved(&|it| { it.damage("workspace_sha256", json!([1, 2])).start(&["w/a.zz"]); })),
        ("not_a_cache", saved(&|it| { it.damage("", json!([1])).start(&["w/a.zz"]).report(ONE, "w/a.zz", false, &["again"]).save(); })),
        ("no_documents", saved(&|it| { it.damage("documents", json!([])).start(&["w/a.zz"]); })),
        ("more_than_red_knows", saved(&|it| { it.damage("extra", json!({"a": 1})).start(&["w/a.zz"]); })),
        ("servers_switched_off", saved(&|it| { it.configure("\n[servers.one]", "enabled = false\n[servers.one]").start(&["w/a.zz"]).save(); })),
    ]
}
