//! The sessions, packs and recipes that `recorder.rs` asks red about.
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::{plugin::package::PluginInstallSource, recorder::Random};

pub const VERSIONS: [&str; 24] = ["1.2.3", "v1.2.3", "vv1.2.3", "1.2.4", "1.10.0", "1.9.9", "2.0.0-beta", "2.0.0-beta.2", "2.0.0-beta.10",
    "2.0.0", "2.0.0+build", "1.2", "1", "01.2.3", "1..2", "", "v", "2026.12.02", "2026.12.2", "18446744073709551616", "18446744073709551615.0",
    "+1.2", "spring", "1.2.3 "];

const ZEROS: &str = "0000000000000000000000000000000000000000000000000000000000000000";
/// What each stand-in for an installed server holds.
const INSTALLED: &str = "an installed tool";

fn sha(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

fn integrity() -> String {
    format!("sha512-{}==", "A".repeat(86))
}

// ---- packs ----

fn manifest(id: &str, languages: &str) -> String {
    format!("schema_version = 1\n[plugin]\nid = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\nred_api = \"^0.12.0\"\n{languages}")
}

const SAMPLE: &str = r#"[languages.sample]
extensions = ["sample"]
[languages.sample.lsp]
command = "sample-lsp"
args = ["--stdio"]
root_markers = ["project"]
[languages.sample.formatter]
name = "Sample"
command = "sample-fmt"
args = ["--quiet", "{file}"]
root_markers = ["project"]
"#;

/// Packs from each kind of place, for the hashes.
pub fn packages() -> Vec<(String, PluginInstallSource)> {
    let path = || PluginInstallSource::Path { path: "/packs/one é\"".into() };
    let github = |version: Option<&str>| PluginInstallSource::GitHub { repository: "example/pack".into(), requested_version: version.map(Into::into) };
    let catalog = PluginInstallSource::Catalog { catalog_url: "https://example.com/catalog.json".into(), package: serde_json::from_str("\"one\"").unwrap(),
        version: semver::Version::new(1, 2, 3), resolved_commit: "abc".into(), artifact_url: "https://example.com/one.tar.gz".into(), artifact_sha256: ZEROS.into() };
    let full = r#"[languages.full]
extensions = ["full", "fuller"]
filenames = ["Fullfile"]
comment = "// %s"
indent_width = 3
[languages.full.lsp]
server = "full-server"
command = "full-lsp"
args = ["--one", "zwei", "–"]
root_markers = ["b", "a"]
env = { B = "2", A = "1" }
settings = { z = 1, a = { y = true, b = [1, 2.5, "x"] } }
initialization_options = { later = "x", early = 1.0 }
[languages.full.formatter]
name = "Full"
command = "full-fmt"
env = { ONLY = "one" }
[languages.none]
extensions = ["none"]
"#;
    vec![(manifest("one", SAMPLE), path()), (manifest("one", SAMPLE), github(None)), (manifest("one", full), github(Some("v1"))),
        (manifest("one", full).replace("name = \"one\"", "name = \"one\"\nrepository = \"https://github.com/example/one\"\ndescription = \"text\"\nlicense = \"MIT\""), catalog.clone()),
        (manifest("one", SAMPLE), catalog)]
}

// ---- recipes ----

fn target(version: &str, more: &str) -> String {
    format!("url = \"https://github.com/example/sample/releases/download/v{version}/sample.tar.gz\"\nsha256 = \"{ZEROS}\"\nexecutable = \"bin/server\"\n{more}")
}

/// `NAME.lsp` or `NAME.formatter` from an archive, with a newer release and one that isn't stable.
fn archive(place: &str) -> String {
    let sums = |version| format!("executable_sha256 = \"{}\"\n", sha(version));
    format!("schema_version = 1\n[{place}]\nmethod = \"archive\"\nversion_scheme = \"semver\"\nversion = \"1.2.0\"\ncomponents = [\"runtime\", \"docs\"]\n\
        instructions = \"Get it from the sample page.\"\nupstream = {{ github = \"example/sample\" }}\n[{place}.targets.HOST]\n{}\n\
        [[{place}.releases]]\nversion = \"1.10.0\"\n[{place}.releases.targets.HOST]\n{}\n\
        [[{place}.releases]]\nversion = \"2.0.0-beta\"\n[{place}.releases.targets.HOST]\n{}\n",
        target("1.2.0", &sums("server 1.2.0")), target("1.10.0", &sums("server 1.10.0")), target("2.0.0-beta", ""))
}

fn npm(place: &str, package: &str) -> String {
    format!("schema_version = 1\n[{place}]\nmethod = \"npm\"\nversion_scheme = \"semver\"\nversion = \"3.1.0\"\npackage = \"{package}\"\nintegrity = \"{0}\"\n\
        plugins = [{{ package = \"@example/plugin-x\", version = \"1.0.0\", integrity = \"{0}\" }}]\n[[{place}.releases]]\nversion = \"3.2.0\"\npackage = \"{package}\"\nintegrity = \"{0}\"\n", integrity())
}

const LSP: &str = "languages.sample.lsp";

/// Each recipe above with one thing changed at a time.
pub fn recipes() -> Vec<String> {
    let long = "9".repeat(97);
    let archives = archive(LSP);
    let packages = npm(LSP, "sample-ls");
    let mut all = vec![archives.clone(), packages.clone(), String::new(), "schema_version = 1".into(), "schema_version = 1\n[languages]".into(),
        "schema_version = 1\nlanguages = 1".into(), "schema_version = 1\n[languages]\nsample = 1".into(), "schema_version = 1\n[languages.sample]\nlsp = 1".into(),
        "schema_version = \"1\"\n[languages]".into(), "schema_version = 1.0\n[languages]".into(), "broken = ".into(), "a = 1\na = 2".into(),
        "schema_version = 1\n[languages.other.lsp]\nmethod = \"manual\"".into(), "schema_version = 1\n[languages.sample.lsp]\nmethod = \"manual\"".into(),
        "schema_version = 1\n[languages.sample.lsp]".into(), "schema_version = 1\n[languages.sample.lsp]\nmethod = \"manual\"\nversion = \"1\"\n[[languages.sample.lsp.releases]]\nversion = \"1\"".into(),
        format!("schema_version = 1\n[languages]\n#PADDING({})", 262_144 - 32), format!("schema_version = 1\n[languages]\n#PADDING({})", 262_144 - 31)];
    for (old, new) in [("schema_version = 1", "schema_version = 2"), ("schema_version = 1", "schema_version = 3"), ("schema_version = 1", "schema_version = 0"),
        ("\"archive\"", "\"unsupported\""), ("\"archive\"", "\"npm\""), ("\"archive\"", "\"manual\""), ("\"archive\"", "\"\""), ("\"archive\"", "1"),
        ("\"semver\"", "\"numeric\""), ("\"semver\"", "\"opaque\""), ("\"semver\"", "\"\""), ("\"semver\"", "\"dates\""), ("version = \"1.2.0\"", ""),
        ("version = \"1.2.0\"", "version = \"1.10.0\""), ("version = \"1.2.0\"", "version = \"3.0.0\""), ("version = \"1.2.0\"", "version = \"v1.2.0\""),
        ("version = \"1.2.0\"", "version = \"1.2.0\\u0007\""), ("version = \"1.2.0\"", "version = \"no version\""), ("version = \"1.2.0\"", "extra = 1"),
        ("version = \"1.10.0\"", "version = \"1.10.0-rc.1\""), ("version = \"1.10.0\"", "version = \"latest\""), ("version = \"2.0.0-beta\"", "version = \"2.0.0+build\""),
        ("version = \"2.0.0-beta\"", "version = \"v1.11.0\""), ("[\"runtime\", \"docs\"]", "\"runtime\""), ("[\"runtime\", \"docs\"]", "[1]"),
        ("{ github = \"example/sample\" }", "{ github = \"example/sample\", more = 1 }"), ("{ github = \"example/sample\" }", "{}"), ("{ github = \"example/sample\" }", "\"example\""),
        ("releases]]\nversion = \"1.10.0\"", "releases]]\nversion = \"1.10.0\"\nother = 1"),
        // of the download
        ("https://github.com/example/sample/releases/download/v1.2.0", "http://github.com/example/sample/releases/download/v1.2.0"),
        ("https://github.com/example/sample/releases/download/v1.2.0", "https://github.com/example/sample/raw/v1.2.0"),
        ("download/v1.2.0/sample.tar.gz", "download/v1.2.0/sample.zip"), ("sha256 = \"0000", "sha256 = \"000"), ("sha256 = \"0000", "sha256 = \"zzzz"), ("sha256 = \"0000", "sha256 = \"ABCD"),
        ("\"bin/server\"", "\"/bin/server\""), ("\"bin/server\"", "\"../server\""), ("\"bin/server\"", "\"./server\""), ("\"bin/server\"", "\"bin/./server\""), ("\"bin/server\"", "\"bin//server\""),
        ("\"bin/server\"", "\"bin/..\""), ("\"bin/server\"", "\"bin\\\\server\""), ("\"bin/server\"", "\"c:server\""), ("\"bin/server\"", "\"\""), ("\"bin/server\"", "\"bin/server/\""), ("\"bin/server\"", "\"bin/ser\\tver\""),
        ("\"bin/server\"", "\"bin/server\"\nk1_home = \"share\"\nrequired_paths = [\"lib\", \"lib/x\"]"), ("\"bin/server\"", "\"bin/server\"\nk1_home = \"/share\""),
        ("\"bin/server\"", "\"bin/server\"\nrequired_paths = [\"lib\", \"..\"]"), ("\"bin/server\"", "\"bin/server\"\nother = true"), ("targets.HOST]", "targets.other-host]"),
        ("url = ", "address = ")] {
        assert!(archives.contains(old), "{old}");
        all.push(archives.replacen(old, new, 1));
        if old.starts_with("version = \"1.2") {
            all.push(archives.replacen(old, new, 1).replace("\"semver\"", "\"numeric\""));
        }
    }
    all.push(archives.replace("targets.HOST]", "targets.other-host]"));
    all.push(archives.replacen("1.2.0", &long, 1));
    let integrity = integrity();
    for (old, new) in [("\"sample-ls\"", "\"@example/sample-ls\""), ("\"sample-ls\"", "\"@example\""), ("\"sample-ls\"", "\"@example/a/b\""), ("\"sample-ls\"", "\"Sample\""), ("\"sample-ls\"", "\"\""),
        ("\"sample-ls\"", "\"-sample\""), ("\"sample-ls\"", "\"sample ls\""), ("\"sample-ls\"", "\"0.a_b-c\""), ("\"sample-ls\"", "\"@/x\""), ("\"3.1.0\"", "\"3.1\""), ("\"3.1.0\"", "\"3.1.0-rc\""), ("\"3.1.0\"", "\"3.1.0+x\""),
        ("\"3.1.0\"", "\"v3.1.0\""), ("\"3.2.0\"", "\"3.1.0\""), ("sha512-", "sha256-"), ("sha512-", "sha512-AAAA"), ("sha512-A", "sha512-*"), ("==\"", "\""), ("AA==\"", "AB==\""),
        ("\"@example/plugin-x\"", "\"plugin x\""), ("\"1.0.0\", integrity", "\"1.0\", integrity"), ("\"1.0.0\", integrity", "\"1.0.0\", other = 1, integrity"), ("\"npm\"", "\"archive\"")] {
        assert!(packages.contains(old), "{old}");
        all.push(packages.replacen(old, new, 1));
    }
    all.push(packages.replace(&integrity, "sha512-"));
    for count in [64, 65] {
        let releases: String = (1..=count).map(|n| format!("[[{LSP}.releases]]\nversion = \"{n}\"\n")).collect();
        all.push(format!("schema_version = 1\n[{LSP}]\nmethod = \"manual\"\n{releases}"));
    }
    all
}

// ---- sessions ----

struct Case { name: String, files: Map<String, Value>, env: Map<String, Value>, steps: Vec<Value> }

fn case(name: &str) -> Case {
    Case { name: name.into(), files: Map::new(), env: Map::new(), steps: Vec::new() }
        .file("bin/", Value::Null).file("home/", Value::Null).file("config/", Value::Null).file("asked/", Value::Null).file("answers/", Value::Null)
}

fn program(text: &str) -> Value {
    json!({"text": text, "mode": 0o755})
}

impl Case {
    fn file(mut self, name: &str, content: impl Into<Value>) -> Self {
        let content = content.into();
        self.files.insert(name.into(), if name.ends_with('/') { json!("") } else { content });
        self
    }

    fn env(mut self, name: &str, value: &str) -> Self {
        self.env.insert(name.into(), json!(value));
        self
    }

    fn step(mut self, step: Value) -> Self {
        self.steps.push(step);
        self
    }

    fn pack(self, id: &str, languages: &str, tools: Option<&str>) -> Self {
        self.pack_from(id, languages, tools, json!({"kind": "path", "path": format!("ROOT/packs/{id}")}), true)
    }

    fn pack_from(self, id: &str, languages: &str, tools: Option<&str>, source: Value, enabled: bool) -> Self {
        let record = json!({"schema_version": 1, "id": id, "version": "0.1.0", "enabled": enabled, "source": source, "package_root": format!("ROOT/packs/{id}"), "installed_at_ms": 1});
        let with = self.file(&format!("packs/{id}/red-plugin.toml"), manifest(id, languages)).file(&format!("config/plugins/{id}/.red-install.json"), record.to_string());
        match tools {
            Some(tools) => with.file(&format!("packs/{id}/red-tools.toml"), tools),
            None => with,
        }
    }

    fn sample(self, tools: Option<&str>) -> Self {
        self.pack("sample", SAMPLE, tools)
    }

    /// The stand-ins for Python and rustup. `answers` are shell scripts, one for each time that red starts either.
    fn answers(mut self, answers: &[&str]) -> Self {
        let count = "n=1\nwhile [ -e ROOT/asked/$n ]; do n=$((n + 1)); done\n";
        let run = "if [ -e ROOT/answers/$n ]; then . ROOT/answers/$n; elif [ -e ROOT/answers/any ]; then . ROOT/answers/any; else echo \"no answer $n\" >&2; exit 9; fi\n";
        self = self.file("bin/python3", program(&format!("#!/bin/sh\n{count}request=$(/bin/cat)\nsum=$(printf '%s' \"$3\" | /usr/bin/cksum)\n\
            printf '{{\"flags\":\"%s %s\",\"source\":\"%s\",\"request\":%s}}' \"$1\" \"$2\" \"$sum\" \"$request\" > ROOT/asked/$n\n\
            stage=${{request#*'\"directory\":\"'}}\nstage=${{stage%%'\"'*}}\n[ -d \"$stage\" ] && cd \"$stage\"\n{run}")))
            .file("bin/rustup", program(&format!("#!/bin/sh\n{count}printf '{{\"rustup\":\"%s\",\"home\":\"%s\",\"auto\":\"%s\"}}' \"$*\" \"$RUSTUP_HOME\" \"$RUSTUP_AUTO_INSTALL\" > ROOT/asked/$n\n{run}")));
        for (index, answer) in answers.iter().enumerate() {
            self = self.file(&format!("answers/{}", index + 1), *answer);
        }
        self
    }

    fn look(self, name: &str) -> Self {
        self.step(json!({"do": "look", "as": name}))
    }

    fn look_at(self, name: &str, file: &str) -> Self {
        self.step(json!({"do": "look", "as": name, "file": file, "scoped": true}))
    }

    /// Reviews an action and does it.
    fn change(self, tool: Value, action: Value) -> Self {
        self.review(tool.clone(), action.clone()).step(json!({"do": "change", "tool": tool, "action": action}))
    }

    fn review(self, tool: Value, action: Value) -> Self {
        self.step(json!({"do": "review", "tool": tool, "action": action}))
    }

    fn put(self, name: &str, content: impl Into<Value>) -> Self {
        let content = content.into();
        self.step(json!({"do": "files", "files": {name: content}}))
    }

    fn config(self) -> Self {
        self.step(json!({"do": "config"}))
    }

    fn done(self) -> Value {
        json!({"group": "", "name": self.name, "files": self.files, "env": self.env, "steps": self.steps})
    }
}

fn lsp(name: &str) -> Value {
    json!([name, "sample", "lsp"])
}

fn formatter(name: &str) -> Value {
    json!([name, "sample", "formatter"])
}

fn install(latest: bool) -> Value {
    json!({"kind": "install", "latest": latest})
}

fn locate(path: &str) -> Value {
    json!({"kind": "locate", "path": path})
}

fn kind(kind: &str) -> Value {
    json!({"kind": kind})
}

fn profile(name: &str, optional: &[&str]) -> Value {
    json!({"kind": "profile", "name": name, "optional": optional})
}

/// What the installer does and says when everything goes well.
fn installed(executable: &str, text: &str, more: &str) -> String {
    format!("/bin/mkdir -p bin lib\nprintf '%s' '{text}' > {executable}\n/bin/chmod 755 {executable}\nprintf '%s' '{{\"executable\":\"{executable}\",\"plugins\":{{}},\"sha256\":\"{}\"{more}}}'\n", sha(text))
}

/// The pinned red answers these with an error. A newer one leaves the pack out: see record-damaged-language-packs.
const NEWER: [&str; 2] = ["a pack for a newer red", "a damaged pack"];

/// Those for the pinned red, or those for the newer one.
pub fn all(newer: bool) -> Vec<Value> {
    [("reports", reports()), ("changes", changes()), ("updates", updates()), ("rust", rust()), ("profiles", profiles()), ("invalid", invalid_profiles()), ("random", (0..60).map(random_profiles).collect())]
        .into_iter().flat_map(|(group, cases)| cases.into_iter().map(move |mut case| {
            case["group"] = json!(group);
            // Red has tools for Rust of its own, which would be in each answer.
            for step in case["steps"].as_array_mut().into_iter().flatten().filter(|step| step["do"] == "look" && step.get("group").is_none()) {
                step["leave_out"] = json!(if group == "rust" { "" } else { "builtin-rust" });
            }
            case
        })).filter(|case| newer == NEWER.iter().any(|name| case["name"] == *name)).collect()
}

/// What red finds, without any change.
fn reports() -> Vec<Value> {
    let archives = archive(LSP);
    let mut all = vec![
        case("no packs").step(json!({"do": "look", "as": "a", "group": ""})).config().done(),
        case("nothing installed").sample(None).look("a").look_at("b", "ROOT/work/a.sample").config().done(),
        case("on the path").sample(None).file("bin/sample-lsp", program("x")).file("bin/sample-fmt", program("x")).look("a").step(json!({"do": "hint", "key": "sample:ROOT"})).done(),
        case("beside the path").sample(None).file("home/.local/bin/sample-lsp", program("x")).file("home/.cargo/bin/sample-lsp", program("x")).file("home/go/bin/sample-lsp", json!({"link": "../../.cargo/bin/sample-lsp"}))
            .file("home/.dotnet/tools/sample-lsp", "not a program").look("a").step(json!({"do": "candidates", "tool": lsp("a"), "as": "c"}))
            .step(json!({"do": "hint", "key": "sample:ROOT"})).step(json!({"do": "hint", "key": "sample"})).step(json!({"do": "hint", "key": "other:ROOT"})).step(json!({"do": "hint", "key": "rust:ROOT"}))
            .step(json!({"do": "use", "tool": lsp("a"), "candidates": "c", "index": 1})).look("b").config().step(json!({"do": "use", "tool": lsp("a"), "candidates": "c", "index": 0}))
            .step(json!({"do": "hint", "key": "sample:ROOT"})).done(),
        case("a candidate that changes").sample(None).file("home/.local/bin/sample-lsp", program("x")).look("a").step(json!({"do": "candidates", "tool": lsp("a"), "as": "c"}))
            .put("home/.local/bin/sample-lsp", program("y")).step(json!({"do": "use", "tool": lsp("a"), "candidates": "c", "index": 0})).look("b").done(),
        case("no home").sample(None).env("HOME", "").look("a").done(),
        case("a project without a marker").sample(None).look_at("a", "ROOT/elsewhere/deep/a.sample").step(json!({"do": "look", "as": "b", "file": "ROOT/elsewhere/a.sample"})).done(),
        case("a formatter of the project").sample(None).file("work/project", "").file("work/node_modules/.bin/sample-fmt", program("x")).file("bin/sample-fmt", program("y"))
            .look_at("a", "ROOT/work/deep/a.sample").look("b").step(json!({"do": "formatter", "language": "sample", "file": "ROOT/work/deep/a.sample"})).review(formatter("a"), locate("ROOT/bin/sample-fmt")).done(),
        case("one group").sample(None).pack("other", &SAMPLE.replace("sample", "other"), None).step(json!({"do": "look", "as": "a", "group": "sample"})).step(json!({"do": "look", "as": "b", "group": "other"}))
            .step(json!({"do": "look", "as": "c", "group": "nothing"})).step(json!({"do": "look", "as": "d", "group": "rust"})).step(json!({"do": "look", "as": "e", "group": "builtin-rust"})).step(json!({"do": "look", "as": "f", "group": ""})).done(),
        case("two packs for one language").sample(Some(&archives)).pack("second", SAMPLE, None).file("bin/sample-lsp", program("x")).look("a").config().done(),
        case("a disabled pack").pack_from("sample", SAMPLE, Some(&archives), json!({"kind": "git_hub", "repository": "example/sample", "requested_version": null}), false).file("home/.local/bin/sample-lsp", program("x")).look("a").config().done(),
        case("a pack from GitHub").pack_from("sample", SAMPLE, Some(&archives), json!({"kind": "git_hub", "repository": "example/sample", "requested_version": "v1"}), true).look("a").done(),
        case("a pack for a newer red").pack("sample", SAMPLE, None).file("packs/sample/red-plugin.toml", manifest("sample", SAMPLE).replace("^0.12.0", "^99.0.0")).look("a").done(),
        case("a pack that rust uses").pack("mine", "[languages.rust]\nextensions = [\"rs\"]\n[languages.rust.lsp]\ncommand = \"my-rust\"\n", None).step(json!({"do": "look", "as": "a", "group": ""})).config().done(),
        case("a pack that rust uses without a server").pack("mine", "[languages.rust]\nextensions = [\"rs\"]\n[languages.rust.formatter]\nname = \"R\"\ncommand = \"my-rustfmt\"\n", None).step(json!({"do": "look", "as": "a", "group": ""})).done(),
        case("a server of red").pack("mine", "[languages.sample]\nextensions = [\"sample\"]\n[languages.sample.lsp]\nserver = \"rust\"\n", None).look("a").config().done(),
        case("a named server").pack("sample", &SAMPLE.replace("command = \"sample-lsp\"", "command = \"sample-lsp\"\nserver = \"named\""), Some(&archives)).file("home/.local/bin/sample-lsp", program("x")).look("a")
            .step(json!({"do": "hint", "key": "named:ROOT"})).step(json!({"do": "hint", "key": "sample:ROOT"})).change(lsp("a"), locate("ROOT/home/.local/bin/sample-lsp")).look("b").config().done(),
    ];
    for (name, config) in [("no servers at all", "[lsp]\nenabled = false\n"), ("formatting by servers", "[formatting]\nprovider = \"lsp\"\n"), ("a server of the user", "[lsp.servers.sample]\ncommand = \"custom-server\"\nargs = [\"-x\"]\n"),
        ("a language of the user", "[languages.sample]\nextensions = [\"smp\"]\n[languages.sample.formatter]\nname = \"mine\"\ncommand = \"my-fmt\"\n"),
        ("a pack that's switched off", "disabled_plugins = [\"sample\"]\n"), ("a server with a path", "[lsp.servers.sample]\ncommand = \"custom-server\"\nenv = { PATH = \"ROOT/more\" }\n"),
        ("a broken config", "[lsp.servers.sample\n")] {
        all.push(case(name).sample(Some(&archives)).file("config/config.toml", config).file("more/custom-server", program("x")).file("home/.local/bin/sample-lsp", program("x")).look("a")
            .step(json!({"do": "hint", "key": "sample:ROOT"})).review(lsp("a"), locate("ROOT/home/.local/bin/sample-lsp")).config().done());
    }
    for (name, text) in [("the recommended version", "server 1.2.0"), ("a newer version", "server 1.10.0"), ("another version", "something else")] {
        all.push(case(&format!("on the path in {name}")).sample(Some(&archives)).file("bin/sample-lsp", program(text)).look("a").review(lsp("a"), install(false)).review(lsp("a"), install(true)).done());
    }
    for (name, version) in [("the recommended version", "3.1.0"), ("an older version", "3.0.9"), ("a newer version", "3.3.0"), ("no real version", "three"), ("a wrong name", "")] {
        let package = if version.is_empty() { json!({"name": "someone-else", "version": "3.1.0"}) } else { json!({"name": "sample-ls", "version": version}) };
        all.push(case(&format!("a package of npm in {name}")).sample(Some(&npm(LSP, "sample-ls"))).file("lib/node_modules/sample-ls/package.json", package.to_string())
            .file("lib/node_modules/sample-ls/dist/bin/server.js", program("x")).file("bin/sample-lsp", json!({"link": "../lib/node_modules/sample-ls/dist/bin/server.js"})).look("a").done());
    }
    all.push(case("a package of npm too deep").sample(Some(&npm(LSP, "sample-ls"))).file("lib/sample-ls/package.json", r#"{"name":"sample-ls","version":"3.1.0"}"#)
        .file("lib/sample-ls/1/2/3/4/5/6/server.js", program("x")).file("bin/sample-lsp", json!({"link": "../lib/sample-ls/1/2/3/4/5/6/server.js"})).look("a").done());
    all.push(case("a mirror of npm").sample(Some(&npm(LSP, "sample-ls"))).env("RED_NPM_REGISTRY", "https://mirror.example.com").look("a").done());
    all.push(case("a server without the right to run").pack("sample", &SAMPLE.replace("\"sample-lsp\"", "\"ROOT/tool/server\""), None).file("tool/server", "x").look("a").done());
    all.push(case("a server at a place").pack("sample", &SAMPLE.replace("\"sample-lsp\"", "\"ROOT/tool/server\""), None).file("tool/server", program("x")).look("a").done());
    // All of these are only told, and the language still works.
    let recipes = [("a method red doesn't know", "schema_version = 1\n[languages.sample.lsp]\nmethod = 'unsupported'".to_string()), ("a broken file", "schema_version = ".into()), ("a newer file", "schema_version = 9\n[languages]".into()),
        ("no languages", "schema_version = 1".into()), ("an unknown field", "schema_version = 1\n[languages.sample.lsp]\nmethod = 'manual'\nmore = 1".into()),
        ("only instructions", "schema_version = 1\n[languages.sample.lsp]\nmethod = 'manual'\ninstructions = \"\"\"Ask\\u0007 \\u202e\nfor it.\"\"\"\ncomponents = ['a', 'b']\nversion = '1'\n[languages.sample.formatter]\nmethod = 'manual'".into()),
        ("another computer", archives.replace("targets.HOST]", "targets.other-host]"))];
    for (name, text) in recipes {
        all.push(case(&format!("a recipe with {name}")).sample(Some(&text)).file("bin/sample-lsp", program("x")).look("a").review(lsp("a"), install(false)).done());
    }
    all.push(case("a recipe that's a link").sample(None).file("elsewhere", archives.as_str()).file("packs/sample/red-tools.toml", json!({"link": "../../elsewhere"})).look("a").done());
    all.push(case("a recipe that's a folder").sample(None).file("packs/sample/red-tools.toml/", "").look("a").done());
    all.push(case("choices that can't be read").sample(None).file("config/language-tools.json", "{").look("a").config().done());
    all.push(case("choices with something unknown").sample(None).file("config/language-tools.json", r#"{"more":1}"#).look("a").config().done());
    // Red writes this file over many lines.
    all.push(case("choices that end on the third line").sample(None).file("config/language-tools.json", "{\n  \"choices\": {},\n  ").look("a").done());
    all.push(case("choices with something unknown on the third line").sample(None).file("config/language-tools.json", "{\n  \"choices\": {},\n  \"more\": 1\n}\n").look("a").done());
    all.push(case("empty choices").sample(None).file("config/language-tools.json", "{}").look("a").config().done());
    all.push(case("a damaged pack").sample(None).file("packs/sample/red-plugin.toml", "broken").look("a").done());
    // the parts that a tool needs besides its program
    let k1 = "[languages.k1]\nextensions = [\"k1\"]\n[languages.k1.lsp]\ncommand = \"k1lsp\"\n";
    let k1_tool = |name: &str| json!([name, "k1", "lsp"]);
    all.push(case("K1 with its modules").pack("k1", k1, None).file("k1/bin/k1lsp", program("x")).file("k1/modules/core/", "").file("k1/modules/std/", "").file("bin/k1lsp", json!({"link": "../k1/bin/k1lsp"})).look("a").done());
    all.push(case("K1 without its modules").pack("k1", k1, None).file("bin/k1lsp", program("x")).look("a").change(k1_tool("a"), locate("ROOT/bin/k1lsp")).done());
    all.push(case("K1 with half its modules").pack("k1", k1, None).file("home/.k1/bin/k1lsp", program("x")).file("home/.k1/modules/core/", "").look("a").step(json!({"do": "hint", "key": "k1:ROOT"}))
        .step(json!({"do": "candidates", "tool": k1_tool("a"), "as": "c"})).change(k1_tool("a"), locate("ROOT/home/.k1/bin/k1lsp")).look("b").config().done());
    all.push(case("K1 with a home").pack("k1", k1, None).env("K1_HOME", "ROOT/k1").file("k1/modules/core/", "").file("k1/modules/std/", "").file("k1/one/bin/k1lsp", program("x")).file("k1/k1lsp", program("y")).look("a").step(json!({"do": "hint", "key": "k1:ROOT"}))
        .step(json!({"do": "candidates", "tool": k1_tool("a"), "as": "c"})).step(json!({"do": "use", "tool": k1_tool("a"), "candidates": "c", "index": 0})).look("b").config().done());
    all.push(case("K1 next to its compiler").pack("k1", k1, None).file("share/k1/k1", program("x")).file("share/k1/k1lsp", program("y")).file("share/k1/modules/core/", "").file("share/k1/modules/std/", "").file("bin/k1", json!({"link": "../share/k1/k1"})).look("a").done());
    all.push(case("K1 with a home of its own").pack("k1", &format!("{k1}env = {{ K1_HOME = \"ROOT/nowhere\" }}\n"), None).file("bin/k1lsp", program("x")).look("a").done());
    let prettier = |args: &str| SAMPLE.replace("sample-fmt", "prettier").replace("[\"--quiet\", \"{file}\"]", args);
    for (name, args) in [("one", "[\"--plugin=plugin-x\"]"), ("a scoped one", "[\"--plugin=@example/plugin-x\"]"), ("one at a place", "[\"--plugin=ROOT/plugin.js\"]"), ("one at a wrong place", "[\"--plugin=ROOT/none.js\"]"), ("none", "[]")] {
        all.push(case(&format!("Prettier with a plugin: {name}")).pack("sample", &prettier(args), None).file("bin/prettier", program("x")).file("plugin.js", "x").file("work/project", "").file("node_modules/@example/plugin-x/package.json", "{}")
            .look("a").look_at("b", "ROOT/work/a.sample").done());
    }
    let legacy = json!({"kind": "catalog", "catalog_url": "https://raw.githubusercontent.com/fcoury/red-plugins/main/catalog.json", "package": "python", "version": "0.1.0", "resolved_commit": "a", "artifact_url": "https://example.com/a", "artifact_sha256": ZEROS});
    all.push(case("a pack from the catalog").pack_from("python", &SAMPLE.replace("sample", "python"), None, legacy, true).look("a").done());
    all
}

/// Installing, choosing, going back and dropping.
fn changes() -> Vec<Value> {
    let archives = archive(LSP);
    let old = installed("bin/server", "server 1.2.0", "");
    let new = installed("bin/server", "server 1.10.0", "");
    let mut all = vec![
        case("install, upgrade, go back, forget").sample(Some(&archives)).answers(&[&old, &new, &new]).look("a").change(lsp("a"), install(false)).look("b").config().review(lsp("b"), install(false)).change(lsp("b"), install(true)).look("c")
            .change(lsp("c"), kind("rollback")).look("d").change(lsp("d"), install(true)).look("e").change(lsp("e"), kind("forget")).look("f").change(lsp("f"), kind("rollback")).change(lsp("f"), kind("forget"))
            .change(lsp("f"), install(true)).config().done(),
        case("install for all and for a project").sample(Some(&archives)).answers(&[&old, &new]).file("work/project", "").look_at("p", "ROOT/work/a.sample").look("a").change(lsp("a"), install(false)).look_at("q", "ROOT/work/a.sample")
            .change(lsp("p"), install(true)).look_at("q", "ROOT/work/a.sample").config().step(json!({"do": "look", "as": "r", "file": "ROOT/work/a.sample"})).change(lsp("q"), kind("forget")).look_at("s", "ROOT/work/a.sample").config().done(),
        case("install below the folder for data").sample(Some(&archives)).env("XDG_DATA_HOME", "ROOT/data").answers(&[&old]).look("a").change(lsp("a"), install(false)).look("b").done(),
        case("a folder for data that isn't absolute").sample(Some(&archives)).env("XDG_DATA_HOME", "data").answers(&[&old]).look("a").review(lsp("a"), install(false)).done(),
        case("repair").sample(Some(&archives)).answers(&[&old, &old]).look("a").change(lsp("a"), install(false)).put("bin/x", "").look("b").put("altered", "").done(),
        case("a formatter with plugins").pack("sample", &SAMPLE.replace("sample-fmt", "prettier").replace("[\"--quiet\", \"{file}\"]", "[\"--plugin=@example/plugin-x\", \"--plugin=other\", \"x\"]"), Some(&npm("languages.sample.formatter", "prettier")))
            .answers(&[&format!("/bin/mkdir -p node_modules/.bin\nprintf p > node_modules/.bin/prettier\n/bin/chmod 700 node_modules/.bin/prettier\nprintf q > plugin.js\nprintf '%s' '{{\"executable\":\"node_modules/.bin/prettier\",\"plugins\":{{\"@example/plugin-x\":\"plugin.js\"}},\"sha256\":\"{}\",\"hashes\":{{\"plugin.js\":\"{}\"}}}}'\n", sha("p"), sha("q"))])
            .file("work/project", "").look("a").change(formatter("a"), install(false)).look("b").look_at("c", "ROOT/work/a.sample").config().step(json!({"do": "formatter", "language": "sample", "file": "ROOT/work/a.sample"})).step(json!({"do": "formatter", "language": "sample"}))
            .step(json!({"do": "formatter", "language": "none"})).done(),
        case("locate and go back in a project").sample(None).file("one", program("1")).file("two", program("2")).file("three", "no program").file("work/project", "").look_at("a", "ROOT/work/a.sample")
            .change(lsp("a"), locate("ROOT/one")).change(lsp("a"), locate("ROOT/two")).look_at("b", "ROOT/work/a.sample").change(lsp("b"), locate("ROOT/two")).look_at("c", "ROOT/work/a.sample").change(lsp("c"), kind("rollback"))
            .look_at("d", "ROOT/work/a.sample").change(lsp("d"), locate("ROOT/three")).change(lsp("d"), locate("ROOT/none")).change(formatter("a"), locate("ROOT/one")).config()
            .step(json!({"do": "formatter", "language": "sample", "file": "ROOT/work/a.sample"})).step(json!({"do": "formatter", "language": "sample", "file": "ROOT/a.sample"})).done(),
        case("a chosen server changes").sample(None).file("one", program("1")).file("two", program("2")).look("a").change(lsp("a"), locate("ROOT/one")).look("b").change(lsp("b"), locate("ROOT/two")).put("two", program("other")).look("c").config()
            .change(lsp("c"), kind("rollback")).put("one", json!({"text": "1", "mode": 0o644})).look("d").config().change(lsp("d"), kind("rollback")).change(lsp("d"), kind("forget")).look("e").done(),
        case("the previous server is gone").sample(None).file("one", program("1")).file("two", program("2")).look("a").change(lsp("a"), locate("ROOT/one")).look("b").change(lsp("b"), locate("ROOT/two")).look("c").put("one", Value::Null).look("d")
            .change(lsp("c"), kind("rollback")).change(lsp("d"), kind("rollback")).done(),
        case("the config changes after the review").sample(None).file("one", program("1")).look("a").put("config/config.toml", "theme = \"x\"\n").change(lsp("a"), locate("ROOT/one")).done(),
        case("the recipe changes after the review").sample(Some(&archives)).answers(&[&old]).look("a").put("packs/sample/red-tools.toml", archives.replace("1.10.0", "1.11.0")).change(lsp("a"), install(false)).done(),
        case("the pack changes after the review").sample(None).file("one", program("1")).look("a").put("packs/sample/red-plugin.toml", manifest("sample", &SAMPLE.replace("--stdio", "--pipe"))).change(lsp("a"), locate("ROOT/one")).look("b").change(lsp("b"), locate("ROOT/one"))
            .put("packs/sample/red-plugin.toml", manifest("sample", SAMPLE)).look("c").config().done(),
        case("the pack is gone after the review").sample(None).file("one", program("1")).look("a").put("config/plugins/sample", Value::Null).change(lsp("a"), locate("ROOT/one")).done(),
        case("the pack loses its language").sample(None).file("one", program("1")).look("a").put("packs/sample/red-plugin.toml", manifest("sample", &SAMPLE.replace(".sample", ".other"))).change(lsp("a"), locate("ROOT/one")).done(),
        case("a recipe that breaks after the choice").sample(None).file("one", program("1")).look("a").change(lsp("a"), locate("ROOT/one")).look("b").put("packs/sample/red-tools.toml", "schema_version = 1\n[languages.sample.lsp]\nmethod = 'unsupported'").change(lsp("b"), kind("forget")).look("c").done(),
        case("no Python").sample(Some(&archives)).look("a").change(lsp("a"), install(false)).done(),
        case("only the other Python").sample(Some(&archives)).answers(&[&old]).file("bin/python", program("#!/bin/sh\nexec ROOT/bin/python3 \"$@\"\n")).look("a").change(lsp("a"), install(false)).done(),
        case("Python is no program").sample(Some(&archives)).file("bin/python3", program("nothing to run")).look("a").done(),
        case("profiles for a tool without any").sample(None).look("a").change(lsp("a"), profile("off", &[])).done(),
        case("saved choices that can't be read").sample(None).file("one", program("1")).file("two", program("2")).look("a").put("config/language-tools.json", "{").change(lsp("a"), locate("ROOT/one")).done(),
        case("a choice made elsewhere").sample(None).file("one", program("1")).file("two", program("2")).look("a").look("b").change(lsp("a"), locate("ROOT/one")).change(formatter("b"), locate("ROOT/two")).change(lsp("b"), locate("ROOT/two")).change(lsp("b"), kind("forget")).done(),
    ];
    // An installed file changes, disappears, or loses its right to run.
    for (name, step) in [("changes", "printf x >> bin/server"), ("disappears", "/bin/rm bin/server"), ("can't run", "/bin/chmod 644 bin/server"), ("loses a file", "/bin/rm lib/needed"), ("gets other parts", "printf x > lib/tracked")] {
        let text = archives.replacen("executable = \"bin/server\"", "executable = \"bin/server\"\nrequired_paths = [\"lib/needed\"]", 1);
        let first = format!("printf %s \"$stage\" > ROOT/stage\n/bin/mkdir -p lib\nprintf n > lib/needed\nprintf t > lib/tracked\n{}", installed("bin/server", "server 1.2.0", &format!(",\"hashes\":{{\"lib/tracked\":\"{}\"}}", sha("t"))));
        // The second answer belongs to the update check, which only does the damage here.
        let damage = format!("cd \"$(/bin/cat ROOT/stage)\"\n{step}\nprintf '{{\"version\":\"1.2.0\"}}'\n");
        all.push(case(&format!("an installed server {name}")).sample(Some(&text)).answers(&[&first, &damage, &first]).look("a").change(lsp("a"), install(false)).look("b").step(json!({"do": "update", "tool": lsp("b")})).look("c").config().change(lsp("c"), install(false)).look("d").done());
    }
    // What the installer says.
    for (name, answer) in [("fails", "printf 'ValueError: \\033[31mno\\nway \\n' >&2; exit 1".to_string()), ("fails quietly", "exit 3".into()), ("dies", "kill -9 $$".into()), ("says nothing", "".into()), ("says something else", "printf 'hello'".into()),
        ("says too much", format!("{old}\nprintf ' more'")), ("names no program", "printf '{\"plugins\":{},\"sha256\":\"x\"}'".into()), ("names a missing program", "printf '{\"executable\":\"bin/server\",\"plugins\":{},\"sha256\":\"x\"}'".into()),
        ("names a program outside", "printf '{\"executable\":\"../server\",\"plugins\":{},\"sha256\":\"x\"}'".into()), ("links outside", "/bin/ln -s /bin/sh server; printf '{\"executable\":\"server\",\"plugins\":{},\"sha256\":\"x\"}'".into()),
        ("has no hash", old.replace("\"sha256\"", "\"sum\"")), ("has a wrong hash", old.replace(&sha("server 1.2.0"), ZEROS)), ("has no plugins", old.replace("\"plugins\":{},", "")), ("has wrong plugins", old.replace("\"plugins\":{}", "\"plugins\":[1]")),
        ("has a missing plugin", old.replace("\"plugins\":{}", "\"plugins\":{\"x\":\"none.js\"}")), ("has wrong hashes", installed("bin/server", "server 1.2.0", ",\"hashes\":{\"bin/server\":1}")), ("hashes a missing file", installed("bin/server", "server 1.2.0", ",\"hashes\":{\"none\":\"x\"}")),
        ("has no hashes", installed("bin/server", "server 1.2.0", ",\"hashes\":null")), ("has a K1 home", installed("bin/server", "server 1.2.0", ",\"k1_home\":\"lib\"")), ("has a wrong K1 home", installed("bin/server", "server 1.2.0", ",\"k1_home\":\"/lib\""))] {
        all.push(case(&format!("the installer {name}")).sample(Some(&archives)).answers(&[&answer]).look("a").step(json!({"do": "change", "tool": lsp("a"), "action": install(false)})).look("b").config().done());
    }
    let needed = archives.replacen("executable = \"bin/server\"", "executable = \"bin/server\"\nrequired_paths = [\"share/x\"]", 1);
    all.push(case("a required file is missing").sample(Some(&needed)).answers(&[&old]).look("a").step(json!({"do": "change", "tool": lsp("a"), "action": install(false)})).done());
    // The same artifact again, for another project.
    all.push(case("one artifact for two projects").sample(Some(&archives)).answers(&[&old]).file("one/project", "").file("two/project", "").look_at("a", "ROOT/one/a.sample").look_at("b", "ROOT/two/a.sample").change(lsp("a"), install(false)).change(lsp("b"), install(false)).config().done());
    all
}

/// Checks for newer versions.
fn updates() -> Vec<Value> {
    let archives = archive(LSP);
    let check = |tool: Value| json!({"do": "update", "tool": tool});
    let mut all = vec![
        case("nothing to check").sample(None).look("a").step(check(lsp("a"))).done(),
        case("a newer release").sample(Some(&archives)).answers(&["printf '{\"version\":\"v1.12.0\"}'", "printf '{\"version\":\"v1.10.0\"}'"]).look("a").step(check(lsp("a"))).look("b").step(check(lsp("b"))).look("c").done(),
        case("a newer package").sample(Some(&npm(LSP, "sample-ls"))).answers(&["printf '{\"version\":\"3.2.0\"}'"]).look("a").step(check(lsp("a"))).look("b").done(),
        case("the choices can't be read").sample(Some(&archives)).answers(&["printf '{\"version\":\"1\"}'"]).look("a").put("config/language-tools.json", "{").step(check(lsp("a"))).done(),
    ];
    for (name, answer) in [("no version", "printf '{}'"), ("a number", "printf '{\"version\":1}'"), ("an error", "echo no network >&2; exit 1"), ("something else", "printf no")] {
        all.push(case(&format!("a check that answers with {name}")).sample(Some(&archives)).answers(&[answer]).look("a").step(check(lsp("a"))).done());
    }
    all
}

/// The profiles for Rust that are part of red.
fn rust() -> Vec<Value> {
    let rust = |name: &str| json!([name, "rust", "lsp"]);
    let toolchain = "home/.rustup/toolchains/stable-HOST";
    let with = |name: &str| case(name).file("home/.rustup/settings.toml", "default_toolchain = \"stable-HOST\"\n").file(&format!("{toolchain}/bin/rustc"), program("x")).file("work/Cargo.toml", "[package]\nname = \"a\"\nversion = \"0.1.0\"\n").file("work/src/lib.rs", "");
    let analyzer = format!("{toolchain}/bin/rust-analyzer");
    let source = format!("{toolchain}/lib/rustlib/src/rust/library/core/src/lib.rs");
    let glancer = installed("rust-glancer", INSTALLED, "");
    let add = |path: &str| format!("/bin/mkdir -p \"$(/usr/bin/dirname ROOT/{path})\"\nprintf x > ROOT/{path}\n/bin/chmod 755 ROOT/{path}\n");
    let mut all = vec![
        case("Rust without a toolchain").look("a").review(rust("a"), profile("analyzer", &[])).review(rust("a"), profile("glancer", &[])).review(rust("a"), profile("none", &[])).review(rust("a"), install(false)).change(rust("a"), profile("off", &[])).look("b").config()
            .change(rust("b"), kind("rollback")).change(rust("b"), kind("forget")).look("c").done(),
        with("Rust with rust-analyzer").file(&analyzer, program("x")).file("bin/rust-analyzer", program("proxy")).look("a").change(rust("a"), profile("analyzer", &[])).look("b").config().done(),
        with("Rust with only the proxy").file("bin/rust-analyzer", program("proxy")).look("a").review(rust("a"), profile("analyzer", &[])).done(),
        with("Rust installs rust-analyzer").answers(&[&add(&analyzer)]).look("a").change(rust("a"), profile("analyzer", &[])).look("b").config().done(),
        with("Rust fails to install rust-analyzer").answers(&["printf 'error: \\033no such component\\n' >&2; exit 1"]).look("a").change(rust("a"), profile("analyzer", &[])).look("b").done(),
        with("rustup says yes and does nothing").answers(&["exit 0"]).look("a").change(rust("a"), profile("analyzer", &[])).done(),
        with("Rust with Glancer").answers(&[&add(&source), &glancer, "echo not today >&2; exit 1"]).look("a").change(rust("a"), profile("glancer", &[])).look("b").config().change(rust("b"), profile("analyzer", &[])).change(rust("b"), profile("off", &[])).look("c").config()
            .change(rust("c"), kind("rollback")).look("d").change(rust("d"), kind("rollback")).look("e").config().change(rust("e"), kind("forget")).look("f").config().done(),
        with("Glancer can't be installed after its source").answers(&[&add(&source), "echo nothing there >&2; exit 1"]).look("a").change(rust("a"), profile("glancer", &[])).look("b").done(),
        with("Glancer beside the path").file(&source, "x").file("home/.cargo/bin/rust-glancer", program("x")).look("a").change(rust("a"), locate("ROOT/home/.cargo/bin/rust-glancer")).look("b").config().done(),
        with("rust-analyzer beside the path").file("home/.cargo/bin/rust-analyzer", program("x")).look("a").step(json!({"do": "candidates", "tool": rust("a"), "as": "c"})).step(json!({"do": "use", "tool": rust("a"), "candidates": "c", "index": 0})).look("b").config().change(rust("b"), profile("analyzer", &[]))
            .put("home/.cargo/bin/rust-analyzer", program("y")).look("c").config().change(rust("c"), profile("analyzer", &[])).done(),
        with("Rust in a project").file(&analyzer, program("x")).look_at("a", "ROOT/work/src/lib.rs").change(rust("a"), profile("off", &[])).look_at("b", "ROOT/work/src/lib.rs").look("c").step(json!({"do": "look", "as": "d", "file": "ROOT/work/src/lib.rs"})).config().done(),
        with("Rust in a workspace").file("work/Cargo.toml", "[workspace]\nmembers = [\"member\"]\n").file("work/member/Cargo.toml", "[package]\nname = \"m\"\nversion = \"0.1.0\"\n").file("work/member/src/lib.rs", "").look_at("a", "ROOT/work/member/src/lib.rs").change(rust("a"), profile("off", &[])).config().done(),
        with("the toolchain changes after the review").answers(&["exit 0"]).look("a").put("home/.rustup/settings.toml", "default_toolchain = \"beta-HOST\"\n").change(rust("a"), profile("analyzer", &[])).done(),
        with("the config changes after the review of Rust").look("a").put("config/config.toml", "theme = \"x\"\n").change(rust("a"), profile("off", &[])).done(),
        with("a profile chosen elsewhere").look("a").look("b").change(rust("a"), profile("off", &[])).change(rust("b"), profile("off", &[])).done(),
        with("a saved profile that doesn't fit").file("config/language-tools.json", r#"{"groups":{"builtin-rust":{"active":{"name":"glancer","binding":"old","optional":[],"files":{},"latest":false},"previous":null}}}"#).look("a").config().change(rust("a"), profile("off", &[])).done(),
        with("a saved profile that doesn't exist").file("config/language-tools.json", r#"{"groups":{"builtin-rust":{"active":{"name":"gone","binding":"old","optional":[],"files":{},"latest":false},"previous":null,"notices":["Skipped optional x.","Rustup installed y.\u0007"]}}}"#).look("a").config().done(),
    ];
    for (name, config) in [("another server for Rust", "[lsp.servers.rust]\ncommand = \"my-analyzer\"\n"), ("Glancer from the config", "[lsp.servers.rust]\ncommand = \"/opt/x/rust-glancer\"\nargs = [\"lsp\"]\n[lsp.servers.rust.initialization_options.diagnostics]\nonSave = true\n"),
        ("Glancer from the config, by name", "[lsp.servers.rust]\ncommand = \"rust-glancer\"\nargs = [\"lsp\"]\n"), ("rust-analyzer from the config", "[lsp.servers.rust]\ncommand = \"rust-analyzer\"\nargs = [\"-v\"]\n"), ("no servers", "[lsp]\nenabled = false\n")] {
        all.push(with(&format!("Rust with {name}")).file("config/config.toml", config).answers(&[&add(&source)]).look("a").review(rust("a"), profile("analyzer", &[])).change(rust("a"), profile("glancer", &[])).review(rust("a"), locate("ROOT/work/Cargo.toml")).look("b").config().done());
    }
    all
}

const PROFILES: &str = r#"schema_version = 2
[languages.sample]
default_profile = "ordinary"
[languages.sample.profiles.ordinary]
primary = "default"
[languages.sample.profiles.alt]
primary = "other"
companions = ["lint", "types"]
formatter = "style"
[tools.default]
command = "sample-lsp"
args = ["--stdio"]
[tools.other]
command = "other-lsp"
args = ["serve"]
requires = ["runtime"]
optional = ["extra"]
[tools.lint]
command = "lint-lsp"
requires = ["runtime"]
[tools.types]
command = "types-lsp"
method = "archive"
version = "1.0.0"
version_scheme = "semver"
[tools.types.targets.HOST]
url = "https://github.com/example/types/releases/download/v1.0.0/types.tar.gz"
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
executable = "bin/server"
[[tools.types.releases]]
version = "1.1.0"
[tools.types.releases.targets.HOST]
url = "https://github.com/example/types/releases/download/v1.1.0/types.tar.gz"
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
executable = "bin/server"
[tools.runtime]
command = "sample-runtime"
instructions = "Get the runtime from its page."
[tools.extra]
command = "extra-tool"
[tools.style]
command = "style-fmt"
args = ["-"]
"#;

/// Packs with more than one server, and tools that need others.
fn profiles() -> Vec<Value> {
    let types = installed("bin/server", INSTALLED, "");
    let everything = |name: &str| ["other-lsp", "lint-lsp", "sample-runtime", "extra-tool", "style-fmt"].iter()
        .fold(case(name).sample(Some(PROFILES)).file("work/project", ""), |case, tool| case.file(&format!("bin/{tool}"), program(tool)));
    let update = |optional: &[&str], latest: bool| json!({"kind": "profile", "name": "alt", "optional": optional, "update": true, "latest": latest});
    let mut all = vec![
        case("profiles without any tool").sample(Some(PROFILES)).look("a").review(lsp("a"), profile("ordinary", &[])).review(lsp("a"), profile("alt", &[])).review(lsp("a"), profile("off", &[])).review(lsp("a"), profile("alt", &["none"])).review(lsp("a"), locate("ROOT/x")).done(),
        everything("a profile with everything").answers(&[&types, &types]).look("a").change(lsp("a"), profile("alt", &["lint", "types", "extra"])).look("b").config().change(lsp("b"), update(&["types"], true)).look("c").config().change(lsp("c"), kind("rollback")).look("d").config().change(lsp("d"), kind("forget")).look("e").done(),
        everything("a profile for a project").look_at("a", "ROOT/work/a.sample").change(lsp("a"), profile("alt", &["lint"])).look_at("b", "ROOT/work/a.sample").look("c").config().step(json!({"do": "formatter", "language": "sample", "file": "ROOT/work/a.sample"})).change(lsp("b"), profile("off", &[])).config().done(),
        everything("a profile without its server").put("bin/other-lsp", Value::Null).look("a").change(lsp("a"), profile("alt", &[])).change(lsp("a"), profile("ordinary", &[])).done(),
        everything("a profile without what it needs").put("bin/sample-runtime", Value::Null).look("a").change(lsp("a"), profile("alt", &["lint"])).done(),
        everything("an optional tool is missing").put("bin/lint-lsp", Value::Null).put("bin/extra-tool", Value::Null).look("a").change(lsp("a"), profile("alt", &["lint", "extra"])).look("b").config().done(),
        everything("an optional tool can't be installed").answers(&["echo no luck >&2; exit 1", &types, "echo no luck >&2; exit 1"]).look("a").change(lsp("a"), profile("alt", &["types", "lint"])).look("b").config()
            .change(lsp("b"), profile("alt", &["types"])).look("c").change(lsp("c"), update(&["types"], true)).look("d").config().done(),
        everything("a server at another place").file("mine", program("m")).look("a").change(lsp("a"), locate("ROOT/mine")).look("b").config().change(lsp("b"), profile("alt", &[])).change(lsp("b"), profile("ordinary", &[])).put("mine", program("n")).look("c").config().change(lsp("c"), profile("ordinary", &[])).change(lsp("c"), update(&[], false)).done(),
        everything("a server of the user next to profiles").file("config/config.toml", "[lsp.servers.sample]\ncommand = \"other-lsp\"\nargs = [\"serve\"]\n").look("a").review(lsp("a"), profile("alt", &["lint"])).change(lsp("a"), profile("alt", &[])).look("b").config().done(),
        everything("the profile changes after the review").look("a").put("packs/sample/red-tools.toml", PROFILES.replace("[\"serve\"]", "[\"run\"]")).change(lsp("a"), profile("alt", &[])).done(),
        everything("the profile changes after the choice").look("a").change(lsp("a"), profile("alt", &["lint"])).put("packs/sample/red-tools.toml", PROFILES.replace("[\"serve\"]", "[\"run\"]")).look("b").config().change(lsp("b"), kind("rollback")).change(lsp("b"), profile("alt", &[])).look("c").done(),
        everything("only a version changes after the choice").answers(&[&types]).look("a").change(lsp("a"), profile("alt", &["types"])).put("packs/sample/red-tools.toml", PROFILES.replace("1.0.0", "1.0.5")).look("b").config().done(),
        everything("the profile is gone").look("a").change(lsp("a"), profile("alt", &[])).put("packs/sample/red-tools.toml", PROFILES.replace("profiles.alt", "profiles.neu")).look("b").config().done(),
        everything("a choice from before the profiles").put("packs/sample/red-tools.toml", "schema_version = 1\n[languages]").file("mine", program("m")).look("a").change(lsp("a"), locate("ROOT/mine")).put("packs/sample/red-tools.toml", PROFILES).look("b").config().change(lsp("b"), profile("alt", &[])).look("c").config().done(),
        everything("the way back is damaged").answers(&[&types, &types]).look("a").change(lsp("a"), profile("alt", &["types"])).look("b").change(lsp("b"), profile("ordinary", &[])).change(lsp("b"), profile("off", &[])).put("config/language-tools", Value::Null).look("c").change(lsp("c"), kind("rollback")).done(),
        everything("a profile with settings").pack("sample", &SAMPLE.replace("root_markers = [\"project\"]\n[languages.sample.formatter]", "root_markers = [\"project\"]\nenv = { PATH = \"ROOT/bin\" }\nsettings = { a = 1 }\ninitialization_options = { b = 2 }\n[languages.sample.formatter]"), Some(PROFILES)).file("mine", program("m"))
            .look("a").change(lsp("a"), profile("alt", &["lint"])).config().look("b").change(lsp("b"), locate("ROOT/mine")).config().done(),
    ];
    // Two tools with the same program, from different places.
    let twice = PROFILES.replace("command = \"extra-tool\"", "command = \"lint-lsp\"\nmethod = \"npm\"\npackage = \"x\"\nversion = \"1.0.0\"\nintegrity = \"INTEGRITY\"").replace("INTEGRITY", &integrity());
    all.push(everything("two tools with one program").put("packs/sample/red-tools.toml", twice).look("a").review(lsp("a"), profile("alt", &["lint", "extra"])).review(lsp("a"), profile("alt", &["extra"])).review(lsp("a"), profile("alt", &["lint"])).done());
    all
}

/// Files with profiles that red refuses as a whole.
fn invalid_profiles() -> Vec<Value> {
    let many = |count: usize| (0..count).map(|n| format!("[tools.t{n}]\ncommand = \"t{n}\"\n")).collect::<String>();
    let chain = |count: usize| (0..count).map(|n| format!("[tools.t{n}]\ncommand = \"t{n}\"\nrequires = [\"t{}\"]\n", n + 1)).collect::<String>();
    let mut texts: Vec<(String, String)> = [("the default is missing", "default_profile = \"ordinary\"", ""), ("the default is unknown", "default_profile = \"ordinary\"", "default_profile = \"none\""), ("the default is a number", "default_profile = \"ordinary\"", "default_profile = 1"),
        ("a profile named off", "profiles.alt]", "profiles.off]"), ("a profile with a wrong name", "profiles.alt]", "profiles.\"a b\"]"), ("a profile without a server", "primary = \"other\"", ""), ("a profile with an empty server", "primary = \"other\"", "primary = \"\""),
        ("a profile with an unknown field", "primary = \"other\"", "primary = \"other\"\nmore = 1"), ("companions as a text", "[\"lint\", \"types\"]", "\"lint\""), ("a tool that's a number", "[tools.default]", "[tools]\nnumber = 1\n[tools.default]"),
        ("an unknown server", "primary = \"other\"", "primary = \"none\""), ("an unknown companion", "[\"lint\", \"types\"]", "[\"none\"]"), ("an unknown requirement", "requires = [\"runtime\"]", "requires = [\"none\"]"), ("an unknown extra", "[\"extra\"]", "[\"none\"]"),
        ("a circle", "instructions = \"Get the runtime from its page.\"", "requires = [\"other\"]"), ("a server that needs itself", "requires = [\"runtime\"]", "requires = [\"other\"]"), ("a companion twice", "[\"lint\", \"types\"]", "[\"lint\", \"lint\"]"), ("a server as its own companion", "[\"lint\", \"types\"]", "[\"other\"]"),
        ("a server as its formatter", "formatter = \"style\"", "formatter = \"other\""), ("another default server", "command = \"sample-lsp\"", "command = \"different\""), ("other default arguments", "args = [\"--stdio\"]", "args = []"), ("a tool without a program", "command = \"extra-tool\"", ""),
        ("a tool with a wrong name", "[tools.extra]", "[tools.\"ex tra\"]"), ("a tool with a wrong recipe", "method = \"archive\"", "method = \"unsupported\""), ("a tool with an unknown field", "command = \"extra-tool\"", "command = \"extra-tool\"\nmore = 1"), ("arguments that are numbers", "args = [\"-\"]", "args = [1]"),
        ("a component of rustup", "command = \"extra-tool\"", "method = \"rustup-component\"\ncomponent = \"rust-src\"\nscope = \"project-toolchain\""), ("a component without its scope", "command = \"extra-tool\"", "method = \"rustup-component\"\ncomponent = \"rust-src\""),
        ("a component with a program", "command = \"extra-tool\"", "command = \"extra-tool\"\nmethod = \"rustup-component\"\ncomponent = \"rust-src\"\nscope = \"project-toolchain\""), ("an unknown component", "command = \"extra-tool\"", "method = \"rustup-component\"\ncomponent = \"clippy\"\nscope = \"project-toolchain\""),
        ("a component without rustup", "command = \"extra-tool\"", "command = \"extra-tool\"\ncomponent = \"rust-src\""), ("rust-analyzer with other arguments", "command = \"extra-tool\"", "command = \"rust-analyzer\"\nargs = [\"-x\"]\nmethod = \"rustup-component\"\ncomponent = \"rust-analyzer\"\nscope = \"project-toolchain\""),
        ("a component as formatter", "command = \"style-fmt\"\nargs = [\"-\"]", "command = \"rust-analyzer\"\nmethod = \"rustup-component\"\ncomponent = \"rust-analyzer\"\nscope = \"project-toolchain\""), ("a component as server", "command = \"lint-lsp\"\nrequires = [\"runtime\"]", "method = \"rustup-component\"\ncomponent = \"rust-src\"\nscope = \"project-toolchain\""),
        ("the wrong language", "languages.sample", "languages.other"), ("a scope without a component", "command = \"extra-tool\"", "command = \"extra-tool\"\nscope = \"x\""), ("a tool nobody uses", "[tools.extra]", "[tools.nobody]\ncommand = \"x\"\n[tools.extra]")]
        .into_iter().map(|(name, old, new)| {
            assert!(PROFILES.contains(old), "{old}");
            (name.to_string(), PROFILES.replace(old, new))
        }).collect();
    texts.push(("no tools".into(), PROFILES.split("[tools.default]").next().unwrap().into()));
    texts.push(("too many tools".into(), format!("{PROFILES}{}", many(122))));
    texts.push(("just enough tools".into(), format!("{PROFILES}{}", many(121))));
    texts.push(("too many requirements".into(), format!("{}{}[tools.t62]\ncommand = \"last\"\n", PROFILES.replace("[\"extra\"]", "[\"t0\"]"), chain(62))));
    for count in [32, 33] {
        texts.push((format!("{count} profiles"), format!("{PROFILES}{}", (2..count).map(|n| format!("[languages.sample.profiles.p{n}]\nprimary = \"other\"\n")).collect::<String>())));
    }
    texts.into_iter().map(|(name, text)| case(&format!("profiles: {name}")).sample(Some(&text)).file("bin/sample-lsp", program("x")).look("a").config().done()).collect()
}

/// Tools `a` to `f` that need each other at random, one of which can't be installed, and three choices in a row.
fn random_profiles(seed: u64) -> Value {
    let random = &mut Random(seed + 1);
    let names = ["a", "b", "c", "d", "e", "f"];
    let list = |random: &mut Random, from: usize, chance: usize| -> Vec<&str> { names.iter().skip(from).filter(|_| random.below(100) < chance).copied().collect() };
    let mut text = String::from("schema_version = 2\n[languages.sample]\ndefault_profile = \"one\"\n");
    let mut profiles = vec!["off"];
    for (index, name) in ["one", "two", "three"].into_iter().enumerate() {
        let primary = if index == 0 { "a" } else { names[random.below(6)] };
        let mut companions = list(random, 0, 35);
        companions.retain(|other| *other != primary);
        let style = names[random.below(6)];
        text += &format!("[languages.sample.profiles.{name}]\nprimary = \"{primary}\"\ncompanions = {companions:?}\n");
        if random.below(3) == 0 && style != primary && !companions.contains(&style) {
            text += &format!("formatter = \"{style}\"\n");
        }
        profiles.push(name);
    }
    let mut session = case(&format!("random tools {seed}"));
    for (index, name) in names.iter().enumerate() {
        let command = if index == 0 { "sample-lsp".to_string() } else { format!("tool-{name}") };
        // Later tools never need earlier ones, so there's no circle.
        text += &format!("[tools.{name}]\ncommand = \"{command}\"\nargs = {}\nrequires = {:?}\noptional = {:?}\n", if index == 0 { "[\"--stdio\"]" } else { "[]" }, list(random, index + 1, 25), list(random, index + 1, 25));
        match random.below(4) {
            0 => session = session.file(&format!("bin/{command}"), program(name)),
            1 => text += &format!("instructions = \"Ask for {name}.\"\n"),
            _ => {
                text += "method = \"archive\"\nversion = \"1.2.0\"\nversion_scheme = \"semver\"\n";
                text += &format!("[tools.{name}.targets.HOST]\n{}[[tools.{name}.releases]]\nversion = \"1.3.0\"\n[tools.{name}.releases.targets.HOST]\n{}", target("1.2.0", ""), target("1.3.0", ""));
                if random.below(3) == 0 {
                    session = session.file(&format!("bin/{command}"), program(name));
                }
            }
        }
    }
    let broken = names[random.below(6)];
    let any = format!("case \"$request\" in *'\"command\":\"tool-{broken}\"'*) echo \"{broken} is broken\" >&2; exit 1;; esac\n{}", installed("bin/server", INSTALLED, ""));
    session = session.sample(Some(&text)).answers(&[]).file("answers/any", any);
    for round in ["1", "2", "3"] {
        let optional = list(random, 0, 40);
        let optional: Vec<_> = optional.into_iter().filter(|name| random.below(8) == 0 || text.split("companions = ").skip(1).any(|part| part.lines().next().unwrap_or("").contains(&format!("\"{name}\""))) ).collect();
        let action = if random.below(7) == 0 { kind("rollback") } else {
            json!({"kind": "profile", "name": profiles[random.below(4)], "optional": optional, "update": random.below(3) == 0, "latest": random.below(3) == 0})
        };
        session = session.look(round).change(lsp(round), action);
    }
    session.look("end").config().done()
}
