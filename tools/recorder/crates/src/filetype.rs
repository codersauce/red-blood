//! What red's file type detection finds, for the cases of its own tests and for random files. The setups come from
//! red/filetype/fixtures/setups.json, which our test reads too.

use crate::Random;
use red_filetype::{Associations, Callback, Detector, Environment, FileFacts, Input, Options, Preference};
use serde_json::{json, Map, Value as Json};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Instant;

const SETUPS: &str = "red/filetype/fixtures/setups.json";
const CASES: [&str; 2] = [
    ".rust/red-plain/crates/red-filetype/tests/upstream.jsonl",
    ".rust/red-plain/docs/filetype-detection/probes.jsonl",
];

/// Known since red 77c52609, which corrects two mistakes of Neovim: a new file from RPM, and XHTML without an extension.
const CORRECTED: [(&str, &str); 6] = [
    ("/etc/app.toml.rpmnew", ""),
    ("/etc/app.toml.rpmsave", ""),
    ("/etc/a.json.rpmnew.orig", ""),
    ("page", "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\">\n"),
    ("page", "<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.01//EN\">\n"),
    ("page", "<!DOCTYPE html PUBLIC \"-//W3C//DTD  XHTML\t1.1//EN\">\n"),
];

/// The files around the document, as a case describes them. `hare` is the depth at which a Hare module is found.
#[derive(Clone, Copy, Default)]
struct Facts {
    exists: bool,
    executable: bool,
    autoconf: bool,
    udev: bool,
    hare: Option<usize>,
}

impl FileFacts for Facts {
    fn exists(&self, _: &str) -> bool {
        self.exists
    }
    fn executable(&self, _: &str) -> bool {
        self.executable
    }
    fn autoconf(&self, _: &str) -> bool {
        self.autoconf
    }
    fn udev_directory(&self, _: &str) -> bool {
        self.udev
    }
    fn hare_module(&self, _: &str, depth: usize) -> bool {
        self.hare.is_some_and(|found| found <= depth)
    }
}

impl Facts {
    fn show(self) -> Json {
        let mut shown = Map::new();
        for (name, holds) in [("exists", self.exists), ("executable", self.executable), ("autoconf", self.autoconf), ("udev", self.udev)] {
            if holds {
                shown.insert(name.into(), json!(true));
            }
        }
        if let Some(depth) = self.hare {
            shown.insert("hare".into(), json!(depth));
        }
        Json::Object(shown)
    }
}

struct Setup {
    options: Options,
    detector: Detector,
    languages: HashMap<String, String>,
}

struct Case<'a> {
    path: &'a str,
    text: &'a str,
    input: &'a str,
    setup: &'a str,
    preferences: BTreeMap<String, Preference>,
    term: &'a str,
    facts: Facts,
}

pub fn record() {
    let setups = read_setups();
    let known = read_cases();
    let mut paths = Vec::new();
    let mut texts = Vec::new();
    for case in &known {
        let path = place(case["path"].as_str().unwrap_or_default());
        let text = case["text"].as_str().unwrap_or_default().to_string();
        let test = case["test"].as_str().unwrap_or_default();
        let facts = Facts {
            exists: test == "Test_pacmanlog",
            autoconf: case["autoconf"] == true,
            hare: case["hare_depth"].as_u64().map(|depth| depth as usize),
            ..Default::default()
        };
        let preferences: BTreeMap<String, Preference> = match &case["globals"] {
            Json::Null => BTreeMap::new(),
            globals => serde_json::from_value(globals.clone()).unwrap(),
        };
        let term = case["env"]["TERM"].as_str().unwrap_or_default();
        let setup = if test == "Test_help_file" { "no modelines" } else { "plain" };
        let inputs: &[&str] = if text.is_empty() { &["local"] } else { &["local", "name", "prefix", "complete", "foreground", "background"] };
        for input in inputs {
            show(&setups, Case { path: &path, text: &text, input, setup, preferences: preferences.clone(), term, facts });
        }
        paths.push(path);
        if !text.is_empty() {
            texts.push(text);
        }
    }
    record_random(&setups, &paths, &texts);
    for (path, text) in CORRECTED {
        let facts = Facts::default();
        show(&setups, Case { path, text, input: "local", setup: "plain", preferences: BTreeMap::new(), term: "", facts });
    }
}

fn record_random(setups: &BTreeMap<String, Setup>, paths: &[String], texts: &[String]) {
    let mut random = Random(5);
    let names: Vec<&str> = setups.keys().map(String::as_str).collect();
    let lines: Vec<&str> = texts.iter().flat_map(|text| text.split('\n')).filter(|line| line.len() < 200).collect();
    let folders = ["", "", "/", "one/", "~/", "/etc/", "a/templates/", "C:\\project\\", "/example/home/.config/", "/example/xdg/git/", "/example/gnupg/", "conf.d/"];
    let endings = ["", "", "", "", "~", ".bak", ".orig~~", ".in", ".gz", ".conf", ".xyz", ".rb2", ".zig2", ".RS", ".ts", ".tsx"];
    let own = ["item.rs", "item.html", "a", "ab", "config", "Makefile", "SConstruct", "Justfile", "build.xml", "special.file", "noext", ".bak", "~~~", "a..", "é.世界"];
    let extra = [
        "#!/usr/bin/env -u MODE sh", "#!/usr/bin/env -S deno run", "#!/usr/bin/snake", "#!/usr/bin/python3.12", "#!mypython", "#!/bin/bash", "#!/bin/zsh -f",
        "#!C:\\tools\\perl.exe", "# local", "<% marker", "\u{feff}#!/bin/ksh", ":", "", "", "# comment", "exec wish \"$0\"", "exec tclsh \"$0\" \\",
        "// vim: set ft=lua:", "# vim: syn=python:ft=rust", "vim:noml", "vi:ft=../x", "\tvim<900: se ft=sh :", "语 vim:ft=conf", "word\r", "A[CMSUT]_",
    ];
    let long_line = format!("{}<?xml vim:ft=sh", "語".repeat(3000));
    for i in 0..4000 {
        let name = match random.below(3) {
            0 => own[random.below(own.len())].to_string(),
            _ => paths[random.below(paths.len())].clone(),
        };
        let name = if name.starts_with('/') { name } else { format!("{}{name}", random.pick(&folders)) };
        let path = format!("{name}{}", random.pick(&endings));
        let count = [0, 1, 3, 8, 30, 130][random.below(6)];
        let mut text: Vec<&str> = (0..count).map(|_| if random.below(3) == 0 { extra[random.below(extra.len())] } else { lines[random.below(lines.len())] }).collect();
        if i % 200 == 7 {
            text.insert(random.below(text.len() + 1), &long_line);
        }
        let mut text = text.join(if random.below(8) == 0 { "\r\n" } else { "\n" });
        if random.below(2) == 0 {
            text.push('\n');
        }
        let facts = Facts {
            exists: random.below(3) == 0,
            executable: random.below(3) == 0,
            autoconf: random.below(3) == 0,
            udev: random.below(3) == 0,
            hare: [None, Some(0), Some(3), Some(32)][random.below(4)],
        };
        let input = random.pick(&["local", "local", "name", "prefix", "complete", "foreground", "background"]);
        let setup = names[random.below(names.len())];
        show(setups, Case { path: &path, text: &text, input, setup, preferences: BTreeMap::new(), term: random.pick(&["", "", "amiga"]), facts });
    }
}

fn show(setups: &BTreeMap<String, Setup>, case: Case) {
    let setup = &setups[case.setup];
    let mut detector = setup.detector.clone();
    if !case.preferences.is_empty() {
        let options = Options { preferences: case.preferences.clone(), ..setup.options.clone() };
        detector = Detector::with_callbacks(&options, compile).unwrap();
    }
    detector.environment = environment(case.term);
    let facts = case.facts;
    let input = match case.input {
        "name" => Input::Name,
        "prefix" => Input::Prefix,
        "complete" => Input::Complete,
        "foreground" => Input::Foreground,
        "background" => Input::Background,
        _ => Input::Local(&facts),
    };
    let found = detector.resolve_with_aliases(Some(case.path), case.text.into(), input, |id| setup.languages.get(id).map(String::as_str));
    let mut line = Map::new();
    let mut add = |name: &str, value: Json, usual: Json| {
        if value != usual {
            line.insert(name.into(), value);
        }
    };
    add("path", json!(case.path), json!(null));
    add("text", json!(case.text), json!(""));
    add("input", json!(case.input), json!("local"));
    add("setup", json!(case.setup), json!("plain"));
    add("preferences", serde_json::to_value(&case.preferences).unwrap(), json!({}));
    add("term", json!(case.term), json!(""));
    add("facts", if case.input == "local" { facts.show() } else { json!({}) }, json!({}));
    add("filetype", json!(found.filetype), json!(null));
    add("origin", json!(found.origin), json!("unknown"));
    add("dialect", json!(found.dialect), json!("none"));
    add("syntax", json!(found.syntax), json!(null));
    add("fallback", json!(found.fallback), json!(false));
    add("pending", json!(found.pending), json!(false));
    println!("{}", Json::Object(line));
}

/// The interpreter in a file's first line, and its name without a version.
pub fn record_interpreters() {
    let mut random = Random(9);
    let pieces = [
        "#!", "#!", "/usr/bin/", "/bin/", "env", "env ", " ", " ", "\t", "-S", "-i", "-iS ", "-u ", "--unset", "--unset=A ", "-C ", "--chdir=/x ", "-- ", "--split-string=",
        "--split-string ", "--ignore-environment ", "A=1 ", "sh", "bash", "python3.12", "python3", "perl5x", "C:", "\\", "/", "node", "é", "-", ".", "\"", "\r", "\u{b}",
    ];
    for i in 0..3000 {
        let count = 1 + random.below(8);
        let mut line = random.text(&pieces, count);
        if i % 4 != 0 {
            line = format!("#!/usr/bin/{line}");
        }
        let program = red_filetype::interpreter(&line);
        println!("{}", json!([line, program, program.and_then(red_filetype::versionless)]));
    }
}

pub fn show_speed() {
    let detector = Detector::default();
    let long = "fn main() { println!(\"hello\"); }\n".repeat(3000);
    let unknown = "some words, and nothing that says what they are\n".repeat(3000);
    for (what, path, text) in [
        ("a known extension", "/example/src/main.rs", long.as_str()),
        ("an extension that depends on the text", "/example/src/main.h", &long),
        ("an unknown name", "/example/src/notes", &unknown),
    ] {
        let rope = ropey::Rope::from_str(text);
        detector.resolve(Some(path), rope.slice(..), Input::Foreground);
        let turns = 2000;
        let began = Instant::now();
        for _ in 0..turns {
            std::hint::black_box(detector.resolve(Some(path), rope.slice(..), Input::Foreground));
        }
        println!("{what}: {:?}", began.elapsed() / turns);
    }
    let began = Instant::now();
    let fresh = Detector::default();
    println!("a new detector: {:?}", began.elapsed());
    drop(fresh);
}

/// Callbacks are Lua in red. These stand in for them.
fn compile(source: &str) -> Result<Callback, String> {
    match source {
        "yes" => Ok(Arc::new(|input| Some(input.filetype.to_string()))),
        "no" => Ok(Arc::new(|_| None)),
        "last capture" => Ok(Arc::new(|input| input.captures.last().map(|text| text.to_string()))),
        "first word" => Ok(Arc::new(|input| input.prefix.split_ascii_whitespace().next().map(str::to_string))),
        other => Err(format!("unknown callback {other}")),
    }
}

fn read_setups() -> BTreeMap<String, Setup> {
    let file: Map<String, Json> = serde_json::from_str(&std::fs::read_to_string(SETUPS).unwrap()).unwrap();
    file.into_iter().map(|(name, setup)| {
        let options: Options = match &setup["options"] {
            Json::Null => Options::default(),
            options => serde_json::from_value(options.clone()).unwrap(),
        };
        let mut detector = Detector::with_callbacks(&options, compile).unwrap();
        detector.extended_env = setup["extended_env"] == true;
        fill(&mut detector.names, &setup["names"]);
        fill(&mut detector.extensions, &setup["extensions"]);
        fill(&mut detector.interpreters, &setup["interpreters"]);
        let languages = serde_json::from_value(setup["languages"].clone()).unwrap_or_default();
        (name, Setup { options, detector, languages })
    }).collect()
}

fn fill(selectors: &mut Associations, setup: &Json) {
    for (language, keys) in setup["replace"].as_object().into_iter().flatten() {
        selectors.replace(language, keys.as_array().unwrap().iter().map(|key| key.as_str().unwrap().to_string()));
    }
    for (key, language) in setup["default"].as_object().into_iter().flatten() {
        selectors.add_default(key, language.as_str().unwrap());
    }
}

fn read_cases() -> Vec<Json> {
    CASES.iter().flat_map(|file| {
        let text = std::fs::read_to_string(file).unwrap();
        text.lines().map(|line| serde_json::from_str(line).unwrap()).collect::<Vec<Json>>()
    }).collect()
}

fn environment(term: &str) -> Environment {
    Environment {
        cwd: "/example".into(),
        home: Some("/example/home".into()),
        xdg_config_home: Some("/example/xdg".into()),
        gnupg_home: Some("/example/gnupg".into()),
        term: term.into(),
        shell: "sh".into(),
    }
}

fn place(path: &str) -> String {
    path.replace("${HOME}", "/example/home").replace("${XDG_CONFIG_HOME}", "/example/xdg").replace("${GNUPGHOME}", "/example/gnupg")
}
