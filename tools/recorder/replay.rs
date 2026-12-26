//! Builds the editor each recording starts with, sends it the same inputs, and records again into `RED_RECORD`.
//! The theme can also be one for VS Code, which red turns into its own.
//! `tools/recorder/record-red` compares both files. Part of `tools/recorder`, not of red.
#[path = "../tests/common/mock_lsp.rs"]
#[allow(dead_code)]
mod mock_lsp;

use std::fs::File;
use std::path::{Path, PathBuf};

use red::buffer::{load_startup_buffers, Buffer};
use red::config::Config;
use red::editor::recorder::{plugins, use_scripted_servers, Recording};
use red::editor::Editor;
use red::lsp::{LspClient, LspManager};
use red::preferences::PreferencesStore;
use red::theme::Theme;

/// Rust red's biggest functions need a lot of stack in debug builds.
const STACK: usize = 64 << 20;

fn main() {
    let mut failed = false;
    let started_in = std::env::current_dir().expect("a current folder");
    for path in std::env::args().skip(1) {
        // The last recording may have moved to a folder that's gone now. Red can't draw without one.
        std::env::set_current_dir(&started_in).expect("the folder this started in");
        let text = std::fs::read_to_string(&path).expect("a recording");
        // The recorder names its file after the thread.
        let name = std::path::Path::new(&path).file_stem().unwrap().to_string_lossy().into_owned();
        let thread = std::thread::Builder::new().name(name).stack_size(STACK);
        let done = thread.spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            runtime.block_on(replay(&text))
        });
        let result = done.unwrap().join();
        if !matches!(result, Ok(Ok(()))) {
            eprintln!("failed: {path}");
            failed = true;
        }
    }
    std::process::exit(failed.into());
}

/// Where the files of a recording are. A given folder is emptied, and other processes wait until it's free.
enum Folder {
    Temporary(tempfile::TempDir),
    Given(PathBuf, #[allow(dead_code)] File),
}

impl Folder {
    fn new(given: Option<&Path>) -> anyhow::Result<Self> {
        let Some(path) = given else {
            return Ok(Self::Temporary(tempfile::tempdir()?));
        };
        // It gets deleted, so nothing else will do.
        let right = path.parent() == Some(Path::new("/private/tmp/red")) && path.file_name().is_some();
        anyhow::ensure!(right, "not a folder for recordings");
        std::fs::create_dir_all(path.parent().unwrap())?;
        let lock = File::create(path.with_extension("lock"))?;
        lock.lock()?;
        let _ = std::fs::remove_dir_all(path);
        std::fs::create_dir_all(path)?;
        Ok(Self::Given(path.to_path_buf(), lock))
    }

    fn path(&self) -> &Path {
        match self {
            Self::Temporary(folder) => folder.path(),
            Self::Given(path, _) => path,
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        if let Self::Given(path, _) = self {
            let _ = std::fs::remove_dir_all(path);
        }
    }
}

/// Makes a repository with everything in the folder. The settings of the user don't count.
fn commit(folder: &Path) -> anyhow::Result<()> {
    for arguments in ["init -q -b main", "add -A", "-c user.name=red -c user.email=red@example.com commit -q -m start"] {
        let git = std::process::Command::new("git")
            .args(arguments.split(' '))
            .current_dir(folder)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .status()?;
        anyhow::ensure!(git.success(), "git {arguments}");
    }
    Ok(())
}

async fn replay(text: &str) -> anyhow::Result<()> {
    let given = serde_json::from_str::<Recording>(text)?.start.folder;
    let folder = Folder::new(given.as_deref())?;
    let program = std::env::current_exe()?;
    let text = text
        .replace("{program}", &program.to_string_lossy())
        .replace("{folder}", &folder.path().to_string_lossy());
    let recording: Recording = serde_json::from_str(&text)?;
    let start = &recording.start;
    for (name, text) in &start.files {
        let path = folder.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, text)?;
    }
    if start.repository {
        commit(folder.path())?;
    }
    let with_plugins = plugins::wanted(&recording);
    let stand_ins = start.folder.is_some() && (!with_plugins || plugins::wants_servers(&recording));
    plugins::begin(stand_ins || with_plugins);
    red::editor::recorder::terminals::enable();
    if with_plugins && plugins::wants_flare(&recording) {
        use_scripted_servers();
    }
    red::buffer::NEXT_BUFFER_ID.store(1, std::sync::atomic::Ordering::Relaxed);
    red::window::NEXT_WINDOW_ID.store(0, std::sync::atomic::Ordering::Relaxed);
    let buffers = if stand_ins {
        // Like a user who starts red with these files. The recordings of one process are played one after the other.
        std::env::set_current_dir(folder.path())?;
        let files: Vec<_> = start.buffers.iter().filter_map(|(file, _)| file.clone()).collect();
        load_startup_buffers(&files).await?
    } else {
        start.buffers.iter().map(|(file, text)| Buffer::new(file.clone(), text.clone())).collect()
    };
    let mut config = start.config.clone().map(serde_json::from_value).transpose()?.unwrap_or_else(Config::default);
    if let Some(servers) = start.config.as_ref().and_then(|config| config["lsp"]["servers"].as_object()) {
        // Reading a config adds the built-in servers again, also those that the test left out.
        config.lsp.servers.retain(|name, _| servers.contains_key(name));
    }
    config.package_language_ids.extend(start.package_languages.iter().cloned());
    let theme = match &start.theme {
        Some(theme) if theme.get("tokenColors").is_some() => red::theme::recorder::parse(&theme.to_string())?,
        Some(theme) => serde_json::from_value(theme.clone())?,
        None => Theme::default(),
    };
    let (width, height) = (start.size.0.into(), start.size.1.into());
    let lsp: Box<dyn LspClient> = if stand_ins {
        use_scripted_servers();
        Box::new(LspManager::new(config.lsp.clone()))
    } else {
        Box::new(mock_lsp::MockLsp)
    };
    // Red keeps its own settings only if the recording has a file for them.
    let preferences = if start.files.contains_key("preferences.json") {
        PreferencesStore::load(folder.path().join("preferences.json"))
    } else {
        PreferencesStore::in_memory()
    };
    let mut editor = Editor::test_with_size_and_preferences(lsp, width, height, config, theme, buffers, preferences)?;
    editor.test_disable_terminal_output();
    if start.files.contains_key("config.toml") {
        // What `:languages reload` reads.
        editor.set_language_reload_source(folder.path().join("config.toml"), Vec::new());
    }
    editor.replay_set(&start.state)?;
    if plugins::wanted(&recording) {
        return plugins::play(editor, &recording, folder.path()).await;
    }
    for step in &recording.steps {
        let _ = editor.replay_input(step.input.clone()).await; // The recorder notes errors.
    }
    Ok(())
}
