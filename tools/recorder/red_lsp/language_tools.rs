//! Lets red look at, install, choose and drop language tools in a folder of its own, and writes down each report, each
//! refusal and the saved choices. Part of `tools/recorder`, not of red. `copy-lsp` puts it at
//! `src/language_tools/profiles/selection/recorder.rs`, where it sees all private parts except those of `store`.
//!
//! Nothing gets downloaded. Red hands that to Python, and `python3` is a script here, like `rustup` and all tools.
//!
//! In all texts, ROOT stands for the folder, HOST for the kind of computer, such as aarch64-apple-darwin, and CWD for
//! the current folder. Hashes that depend on ROOT or HOST get names: see `Names`.
use std::{fs, os::unix::fs::{symlink, PermissionsExt}};

use serde_json::Value;

use super::*;
use crate::{config::LoadedConfig, language_tools as tools, plugin::package::PluginPackageManager};

mod cases;

const VARIABLES: [&str; 9] = ["HOME", "PATH", "XDG_DATA_HOME", "K1_HOME", "RED_NPM_REGISTRY", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN",
    "USERPROFILE", "CARGO_HOME"];
/// The time of each check for updates.
const CHECKED_AT: u64 = 1_700_000_000;

/// All sessions. Red reads its environment, so nothing else may run meanwhile.
pub fn sessions(newer: bool) -> Result<Vec<Value>> {
    let before: Vec<_> = VARIABLES.iter().map(|name| (name, std::env::var_os(name))).collect();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let (all, wrong): (Vec<_>, Vec<_>) = cases::all(newer).into_iter().map(|case| {
        let first = runtime.block_on(play(&case)).with_context(|| format!("{}", case["name"]))?;
        // Red walks through hash maps, and the folder's name goes into hashes.
        ensure!(first == runtime.block_on(play(&case))?, "red isn't sure about {}", case["name"]);
        Ok(first)
    }).partition(Result::is_ok);
    for (name, value) in before {
        match value {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }
    let wrong: Vec<_> = wrong.into_iter().filter_map(Result::err).map(|error| format!("{error:#}")).collect();
    ensure!(wrong.is_empty(), "{}", wrong.join("\n"));
    all.into_iter().collect()
}

/// Names for what's different on each computer or in each folder.
#[derive(Default)]
struct Names {
    root: String,
    /// The hash of a package, language and role, which is the key of a saved choice: KEY[package language role].
    keys: BTreeMap<String, String>,
    /// ARTIFACT1, ARTIFACT2 and so on, in the order in which they get installed. The same for folders: install-1.
    artifacts: Vec<String>,
    stages: Vec<String>,
}

impl Names {
    fn learn_keys(&mut self, config: &Path) {
        for (installed, manifest) in PluginPackageManager::new(config).inventory().unwrap_or_default() {
            let package = ActivePackage { root: installed.package_root, source: installed.source, manifest };
            for id in package.manifest.languages.keys() {
                for role in ["lsp", "formatter"] {
                    self.keys.insert(store::key(&package, id, role), format!("KEY[{} {id} {role}]", package.manifest.plugin.id));
                }
            }
        }
    }

    fn learn_artifacts(&mut self, value: &Value) {
        match value {
            Value::Object(fields) => for (name, value) in fields {
                match value.as_str() {
                    Some(id) if name == "artifact" && !self.artifacts.iter().any(|known| known == id) => self.artifacts.push(id.into()),
                    _ => self.learn_artifacts(value),
                }
            },
            Value::Array(items) => items.iter().for_each(|item| self.learn_artifacts(item)),
            _ => {}
        }
    }

    fn hide(&mut self, value: Value) -> Value {
        self.learn_artifacts(&value);
        let mut text = value.to_string().replace(&self.root, "ROOT")
            .replace(&std::env::current_dir().expect("a current folder").to_string_lossy().into_owned(), "CWD")
            .replace(crate::grammar::host_target(), "HOST");
        for (hash, name) in glancer() {
            text = text.replace(&hash, name);
        }
        for (key, name) in &self.keys {
            text = text.replace(key, name);
        }
        for (index, artifact) in self.artifacts.iter().enumerate() {
            text = text.replace(artifact, &format!("ARTIFACT{}", index + 1));
        }
        for part in text.clone().split("install-").skip(1) {
            let stage: String = part.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            if stage.len() == 6 && !self.stages.contains(&stage) {
                self.stages.push(stage);
            }
        }
        for (index, stage) in self.stages.iter().enumerate() {
            text = text.replace(&format!("install-{stage}"), &format!("install-{}", index + 1));
        }
        serde_json::from_str(&text).expect("still JSON")
    }
}

/// Rust Glancer is part of red, with an archive for each kind of computer.
fn glancer() -> [(String, &'static str); 2] {
    let meta: toml::Value = toml::from_str(RUST).expect("red's own profiles");
    let target = &meta["tools"]["rust-glancer"]["targets"][crate::grammar::host_target()];
    [("sha256", "GLANCER"), ("executable_sha256", "GLANCER-PROGRAM")].map(|(field, name)| (target[field].as_str().expect("a hash").into(), name))
}

async fn play(case: &Value) -> Result<Value> {
    let folder = tempfile::tempdir()?;
    let root = folder.path().canonicalize()?;
    let mut names = Names { root: root.to_string_lossy().into_owned(), ..Default::default() };
    let real: Value = serde_json::from_str(&case.to_string().replace("ROOT", &names.root).replace("HOST", crate::grammar::host_target()))?;
    put_all(&root, &real["files"])?;
    for name in VARIABLES {
        std::env::remove_var(name);
    }
    std::env::set_var("HOME", root.join("home"));
    std::env::set_var("PATH", root.join("bin"));
    for (name, value) in real["env"].as_object().into_iter().flatten() {
        std::env::set_var(name, value.as_str().context("a variable")?);
    }
    let config = root.join("config");
    let mut kept = Kept::default();
    let mut answers = Vec::new();
    for step in real["steps"].as_array().context("steps")? {
        names.learn_keys(&config);
        let mut answer = act(&root, &config, &mut kept, step).await?;
        if ["change", "update", "use"].contains(&step["do"].as_str().unwrap_or("")) {
            answer["store"] = saved(&config)?;
        }
        answers.push(names.hide(answer));
    }
    let mut result = case.clone();
    result["answers"] = json!(answers);
    let mut left = names.hide(json!({"requests": requests(&root)?, "tools": tree(&root)?}));
    left["tools"].as_array_mut().context("a list")?.sort_by_key(Value::to_string);
    result["after"] = left;
    Ok(result)
}

/// What earlier steps found, by name.
#[derive(Default)]
struct Kept {
    tools: BTreeMap<String, Vec<Tool>>,
    candidates: BTreeMap<String, Vec<tools::Candidate>>,
}

impl Kept {
    /// `[NAME, LANGUAGE, ROLE]` is a tool of the report that `look` kept as NAME.
    fn tool(&mut self, step: &Value) -> Result<&mut Tool> {
        let [name, language, role] = serde_json::from_value::<[String; 3]>(step["tool"].clone())?;
        self.tools.get_mut(&name).context("a report")?.iter_mut().find(|tool| tool.language == language && tool.role == role)
            .with_context(|| format!("no tool {}", step["tool"]))
    }
}

async fn act(root: &Path, dir: &Path, kept: &mut Kept, step: &Value) -> Result<Value> {
    let file = step["file"].as_str().map(PathBuf::from);
    // The other steps don't read the config.
    let reads = ["look", "hint", "formatter", "config"].contains(&step["do"].as_str().unwrap_or(""));
    let loaded = match configuration(if reads { dir } else { root }) {
        Ok(loaded) => loaded,
        Err(error) => return Ok(refused(&error)),
    };
    Ok(match step["do"].as_str().context("a step")? {
        "files" => {
            put_all(root, &step["files"])?;
            Value::Null
        }
        "look" => {
            let group = step["group"].as_str().unwrap_or("");
            match tools::reports(dir, &loaded.config, file.as_deref(), step["scoped"] == true, group) {
                Err(error) => refused(&error),
                Ok(found) => {
                    let shown = found.iter().filter(|tool| step["leave_out"] != tool.package);
                    let answer = json!({"tools": shown.map(told).collect::<Vec<_>>()});
                    kept.tools.insert(step["as"].as_str().unwrap_or("").into(), found);
                    answer
                }
            }
        }
        "review" => {
            let tool = kept.tool(step)?;
            let action = action(&step["action"])?;
            let mut answer = json!({"summary": tool.change_summary(&action)});
            if !tool.profiles.is_empty() {
                if let Err(error) = tool.profile_review(&action) {
                    answer["refused"] = json!(format!("{error:#}"));
                }
            }
            if let Change::Locate(path) = &action {
                answer["directly"] = json!(tool.can_enable_directly(path));
            }
            answer
        }
        "change" => outcome(tools::change(kept.tool(step)?, action(&step["action"])?).await),
        "update" => {
            let tool = kept.tool(step)?;
            let answer = outcome(tools::check_updates(tool).await);
            if let Some(time) = tool.upstream_checked_at {
                let path = dir.join("language-tools.json");
                fs::write(&path, fs::read_to_string(&path)?.replace(&time.to_string(), &CHECKED_AT.to_string()))?;
                tool.upstream_checked_at = Some(CHECKED_AT);
            }
            let mut answer = answer;
            answer["tool"] = told(tool);
            answer
        }
        "candidates" => {
            let found = kept.tool(step)?.setup_candidates();
            let answer = json!(found.iter().map(|one| json!({"path": one.path, "version": one.version})).collect::<Vec<_>>());
            kept.candidates.insert(step["as"].as_str().unwrap_or("").into(), found);
            answer
        }
        "use" => {
            let candidate = kept.candidates[step["candidates"].as_str().unwrap_or("")][step["index"].as_u64().unwrap_or(0) as usize].clone();
            outcome(kept.tool(step)?.use_candidate(&candidate).await)
        }
        "hint" => {
            json!(tools::setup_hint(&loaded.config, step["key"].as_str().context("a key")?))
        }
        "formatter" => {
            json!(tools::effective_formatter(&loaded.config, step["language"].as_str().context("a language")?, file.as_deref()))
        }
        "config" => routes(&loaded),
        other => anyhow::bail!("unknown step {other}"),
    })
}

fn configuration(dir: &Path) -> Result<LoadedConfig> {
    let mut loaded = Config::load_user_file(&dir.join("config.toml"), &[])?;
    crate::language::finalize_language_configuration(&mut loaded, dir)?;
    Ok(loaded)
}

/// serde leaves out nulls in the options, because TOML has none. The server still gets them.
fn told_server<'a>((name, server): (&'a String, &crate::lsp::config::LanguageServerConfig)) -> (&'a String, Value) {
    let mut told = json!(server);
    if let Some(options) = &server.initialization_options {
        told["initialization_options"] = options.clone();
    }
    (name, told)
}

/// The servers and formatters that differ from those of an empty config.
fn routes(loaded: &LoadedConfig) -> Value {
    let plain = tempfile::tempdir().ok().and_then(|dir| configuration(dir.path()).ok()).expect("red's own config");
    let config = &loaded.config;
    let servers: BTreeMap<_, _> = config.lsp.servers.iter()
        .filter(|(name, server)| plain.config.lsp.servers.get(*name) != Some(server)).map(told_server).collect();
    let formatters: BTreeMap<_, _> = config.languages.iter().filter_map(|(id, language)| Some((id, language.formatter.as_ref()?))).collect();
    json!({"servers": servers, "project_servers": config.lsp.project_servers.iter().map(told_server).collect::<BTreeMap<_, _>>(),
        "profile_servers": config.lsp.profile_servers.iter().collect::<BTreeMap<_, _>>(), "formatters": formatters,
        "chosen_formatters": config.package_tools.formatters, "explicit": config.package_tools.explicit.iter().collect::<BTreeSet<_>>()})
}

fn told(tool: &Tool) -> Value {
    json!({"report": tool, "summary": tool.summary(), "offers": [tool.offer(false), tool.offer(true)], "warnings": tool.warnings,
        "source": tool.check_source(), "arguments": tool.context.args,
        "profiles": tool.profiles.iter().map(|profile| json!([profile.summary(), profile.binding])).collect::<Vec<_>>()})
}

fn outcome(result: Result<()>) -> Value {
    result.map_or_else(|error| refused(&error), |()| json!({}))
}

fn refused(error: &anyhow::Error) -> Value {
    json!({"error": format!("{error:#}")})
}

fn action(told: &Value) -> Result<Change> {
    Ok(match told["kind"].as_str().context("an action")? {
        "install" => Change::Install { latest: told["latest"] == true },
        "profile" => Change::Profile {
            name: told["name"].as_str().context("a profile")?.into(),
            optional: serde_json::from_value(told.get("optional").cloned().unwrap_or(json!([])))?,
            update: told["update"] == true,
            latest: told["latest"] == true,
        },
        "locate" => Change::Locate(told["path"].as_str().context("a path")?.into()),
        "forget" => Change::Forget,
        "rollback" => Change::Rollback,
        other => anyhow::bail!("unknown action {other}"),
    })
}

fn saved(dir: &Path) -> Result<Value> {
    match fs::read_to_string(dir.join("language-tools.json")) {
        // A step of the case can put something else there.
        Ok(text) => Ok(serde_json::from_str(&text).unwrap_or(json!(text))),
        Err(_) => Ok(Value::Null),
    }
}

/// What `python3` and `rustup` were asked, in order. Both scripts write that into `asked`.
fn requests(root: &Path) -> Result<Vec<Value>> {
    let mut all = Vec::new();
    while let Ok(text) = fs::read_to_string(root.join(format!("asked/{}", all.len() + 1))) {
        all.push(serde_json::from_str(&text).unwrap_or(json!(text)));
    }
    Ok(all)
}

/// Everything that's left in the folders for tools, with its mode.
fn tree(root: &Path) -> Result<Vec<String>> {
    fn below(root: &Path, folder: &Path, all: &mut Vec<String>) -> Result<()> {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            let kind = fs::symlink_metadata(&path)?;
            all.push(format!("{} {:o}", path.strip_prefix(root)?.display(), kind.permissions().mode() & 0o777));
            if kind.is_dir() {
                below(root, &path, all)?;
            }
        }
        Ok(())
    }
    let mut all = Vec::new();
    for folder in ["config/language-tools", "data/red/language-tools"] {
        if root.join(folder).is_dir() {
            below(root, &root.join(folder), &mut all)?;
        }
    }
    Ok(all)
}

fn put_all(root: &Path, files: &Value) -> Result<()> {
    files.as_object().into_iter().flatten().try_for_each(|(name, content)| put(root, name, content))
}

/// A text, `{"text": …, "mode": …}`, `{"link": …}`, a folder for a name that ends with `/`, or null to remove it.
fn put(root: &Path, name: &str, content: &Value) -> Result<()> {
    let path = root.join(name.trim_end_matches('/'));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if content.is_null() {
        if path.is_dir() { fs::remove_dir_all(&path)? } else { fs::remove_file(&path)? }
    } else if name.ends_with('/') {
        fs::create_dir_all(&path)?;
    } else if let Some(target) = content["link"].as_str() {
        symlink(target, &path)?;
    } else {
        fs::write(&path, content.as_str().or(content["text"].as_str()).unwrap_or_default())?;
        fs::set_permissions(&path, fs::Permissions::from_mode(content["mode"].as_u64().unwrap_or(0o644) as u32))?;
    }
    Ok(())
}

/// The texts behind red's hashes. ROOT isn't part of these, but HOST is.
pub fn hashes() -> Result<Value> {
    let host = crate::grammar::host_target();
    let hide = |text: &str| text.replace(host, "HOST");
    let mut keys = Vec::new();
    for (manifest, source) in cases::packages() {
        let package = ActivePackage { root: "/packs/one".into(), source, manifest: toml::from_str(&manifest)? };
        for (id, language) in &package.manifest.languages {
            for role in ["lsp", "formatter"] {
                let spec = if role == "lsp" { json!(language.lsp) } else { json!(language.formatter) };
                let text = json!([store::origin(&package), package.manifest.plugin.id, id, role, spec, host]).to_string();
                ensure!(store::hash(&serde_json::from_str(&text)?) == store::key(&package, id, role), "the key of {id}");
                keys.push(json!({"id": id, "role": role, "text": hide(&text)}));
            }
        }
        keys.push(json!({"manifest": manifest, "source": package.source, "origin": store::origin(&package)}));
    }
    let meta: toml::Value = toml::from_str(&cases::recipes()[0].replace("HOST", host))?;
    let recipe = Recipe::parse(&meta, "sample", "lsp")?.context("a recipe")?;
    let artifacts = recipe.versions().zip([vec![], vec!["--stdio".to_string()], vec!["é".to_string(), "\"".into()]]).map(|(release, args)| {
        let text = json!([release, "server", "lsp", args, host]).to_string();
        let tool = Tool { command: "server".into(), role: "lsp".into(), context: Box::new(ToolContext { args: args.clone(), ..Default::default() }), ..Default::default() };
        ensure!(store::hash(&serde_json::from_str(&text)?) == tool.artifact_key(release), "the artifact");
        Ok(json!({"version": release.version, "arguments": args, "text": hide(&text)}))
    }).collect::<Result<Vec<_>>>()?;
    Ok(json!({"packages": keys, "recipe": cases::recipes()[0], "artifacts": artifacts}))
}

/// Recipes from `red-tools.toml`, and which release red picks.
pub fn recipes() -> Result<Vec<Value>> {
    let folder = tempfile::tempdir()?;
    let host = crate::grammar::host_target();
    cases::recipes().into_iter().map(|text| {
        fs::write(folder.path().join("red-tools.toml"), expanded(&text).replace("HOST", host))?;
        let told = |release: Option<&recipe::Release>| release.map(|release| json!(release));
        let answer = match recipe::metadata(folder.path()) {
            Err(error) => json!({"refused": format!("{error:#}"), "short": error.to_string()}),
            Ok(None) => anyhow::bail!("no file"),
            Ok(Some(meta)) => match Recipe::parse(&meta, "sample", "lsp") {
                Err(error) => json!({"invalid": format!("{error:#}"), "short": error.to_string()}),
                Ok(None) => json!({"recipe": null}),
                Ok(Some(recipe)) => json!({"recipe": {"method": recipe.method, "version_scheme": recipe.version_scheme,
                    "instructions": recipe.instructions, "upstream": recipe.upstream, "components": recipe.components,
                    "versions": recipe.versions().collect::<Vec<_>>()},
                    "recommended": told(recipe.select(false)), "latest": told(recipe.select(true))}),
            },
        };
        let answer: Value = serde_json::from_str(&answer.to_string().replace(host, "HOST"))?;
        Ok(json!({"text": text, "answer": answer}))
    }).collect()
}

/// `PADDING(9)` stands for nine letters.
fn expanded(text: &str) -> String {
    match text.split_once("PADDING(").and_then(|(before, rest)| Some((before, rest.strip_suffix(')')?.parse().ok()?))) {
        Some((before, count)) => format!("{before}{}", "x".repeat(count)),
        None => text.into(),
    }
}

/// Which of two versions is newer.
pub fn versions() -> Vec<Value> {
    let mut all = Vec::new();
    for scheme in ["numeric", "semver", "opaque", ""] {
        let recipe = Recipe { version_scheme: scheme.into(), ..Default::default() };
        for a in cases::VERSIONS {
            let row: String = cases::VERSIONS.iter().map(|b| match recipe.compare(a, b) {
                None => '?',
                Some(std::cmp::Ordering::Less) => '<',
                Some(std::cmp::Ordering::Equal) => '=',
                Some(std::cmp::Ordering::Greater) => '>',
            }).collect();
            all.push(json!({"scheme": scheme, "a": a, "than": cases::VERSIONS, "answer": row}));
        }
    }
    all
}
