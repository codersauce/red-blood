//! Plays a recording in an editor with plugins. `tools/recorder/setup` adds it to our copy of red as
//! `src/editor/recorder/plugins.rs`, where it can use the editor that red keeps for detached sessions.
//! That one runs a real plugin host, and needs no terminal.
use std::cell::Cell;
use std::path::Path;

use super::*;

thread_local! {
    /// When this thread's recording began, and how much time has passed in it.
    static CLOCK: Cell<Option<(Instant, Duration)>> = const { Cell::new(None) };
}

/// The time for plugins' timers, and for what the editor does after a delay. In a recording with plugins or stand-in
/// language servers it only goes on with `Input::Wait`.
pub fn clock() -> Instant {
    CLOCK.get().map_or_else(Instant::now, |(start, passed)| start + passed)
}

/// The time of a change to the text. A recording begins at the time of `recorder::now`.
pub fn now() -> SystemTime {
    passed().map_or_else(SystemTime::now, |passed| recorder::now() + Duration::from_millis(passed as u64))
}

/// What `time.now` answers in a recording.
pub fn passed() -> Option<i64> {
    CLOCK.get().map(|(_, passed)| passed.as_millis() as i64)
}

/// A recording begins. Without plugins or stand-in servers the real time counts.
pub fn begin(stands_still: bool) {
    CLOCK.set(stands_still.then(|| (Instant::now(), Duration::ZERO)));
}

pub fn wait(milliseconds: u64) {
    let (start, passed) = CLOCK.get().unwrap_or_else(|| (Instant::now(), Duration::ZERO));
    CLOCK.set(Some((start, passed + Duration::from_millis(milliseconds))));
}

/// The other recordings have red's own plugins in their config too, but never ran them.
pub fn wanted(recording: &Recording) -> bool {
    recording.steps.first().is_some_and(|step| matches!(step.input, Input::Plugins))
}

/// Red loads the files of such a recording from its folder, and stand-in servers look after them.
pub fn wants_servers(recording: &Recording) -> bool {
    recording.steps.iter().any(|step| matches!(step.input, Input::Server { .. } | Input::ServerFails { .. }))
}

/// Red talks to a stand-in for Flare's model then, but to no language servers.
pub fn wants_flare(recording: &Recording) -> bool {
    recording.steps.iter().any(|step| matches!(step.input, Input::Flare(_)))
}

pub async fn play(mut editor: Editor, recording: &Recording, folder: &Path) -> anyhow::Result<()> {
    if editor.config.log_file.is_none() {
        // Red opens its log on the first message, as red.log in the current folder. Here a recording lists that folder.
        log!("Recording {}", folder.display());
    }
    // Plugins are told where red was started. The recordings of one process are played one after the other.
    std::env::set_current_dir(folder)?;
    if use_config_folder(folder) {
        editor.config_path = Config::config_dir().join("config.toml");
    }
    editor.recorder.root = Some(folder.to_path_buf());
    editor.recorder.started = recording.start.folder.clone();
    let started = editor.record_before(|| Input::Plugins);
    let mut core = DetachedEditorCore::new(editor).await?;
    core.editor.record_after(started, None);
    for step in &recording.steps[1..] {
        let input = step.input.clone();
        core.editor.forget_idle_time();
        let recorded = core.editor.record_before(|| input.clone());
        let result = core.play_one(input).await;
        core.editor.recorder.done = Some(Instant::now());
        core.editor.record_after(recorded, result.unwrap_or_else(|error| Some(format!("error: {error}"))));
    }
    core.runtime.deactivate_all().await
}

/// Packages are installed in red's config folder. A recording that has one doesn't share it. Red refuses this
/// catalog's address before it connects, so a recording gives red the packages of a catalog itself.
fn use_config_folder(folder: &Path) -> bool {
    std::env::set_var("RED_PLUGIN_CATALOG_URL", "http://localhost/none.json");
    let config = folder.join("config");
    if !config.is_dir() {
        std::env::remove_var("XDG_CONFIG_HOME");
        return false;
    }
    std::env::set_var("XDG_CONFIG_HOME", config);
    // Red looks for language servers. What this Mac has installed doesn't belong into a recording.
    std::env::set_var("HOME", folder.join("home"));
    for programs in ["bin", "home/.local/bin", "home/go/bin"] {
        for file in std::fs::read_dir(folder.join(programs)).into_iter().flatten().flatten() {
            let _ = std::fs::set_permissions(file.path(), std::os::unix::fs::PermissionsExt::from_mode(0o755));
        }
    }
    // tools/no_browser.py puts a folder in front, where `open` does nothing. It has to stay ahead of the real one.
    let path = std::env::var("PATH").unwrap_or_default();
    let stand_ins = path.split(':').find(|part| part.ends_with("/tools/stand_ins")).expect("the folder of tools/no_browser.py in PATH");
    std::env::set_var("PATH", format!("{}:{stand_ins}:/usr/bin:/bin", folder.join("bin").display()));
    for name in ["RUSTUP_HOME", "CARGO_HOME"] {
        std::env::set_var(name, folder.join("rust"));
    }
    true
}

/// The picker that shows that red prepares a package or looks for tools.
const PROGRESS: i32 = 9_105;

impl DetachedEditorCore {
    /// What a step's `result` says: "quit", or nothing.
    async fn play_one(&mut self, input: Input) -> anyhow::Result<Option<String>> {
        let Self { editor, render_buffer: screen, runtime, .. } = self;
        let quit = match input {
            Input::Action(action) => editor.execute(&action, screen, runtime).await?,
            Input::Event(event) => editor.process_editor_event(event, screen, runtime, EventRenderMode::Immediate).await?.quit,
            Input::Background => {
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::Answers(milliseconds) => {
                wait(milliseconds);
                // Requests have numbers from 1. An open dialog's request has no end, so it can't be open here.
                let waiting = |runtime: &Runtime| (1..2000).any(|id| runtime.request_plugin(RequestId::from_raw(id)).is_some());
                // Work on packages holds the runtime until it has sent its result.
                let works = |editor: &Editor, runtime: &Runtime| {
                    runtime.holders() > 1 || editor.current_dialog.as_ref().and_then(|dialog| dialog.picker_id()) == Some(PROGRESS)
                };
                let began = Instant::now();
                let worked = works(editor, runtime);
                editor.service_background(screen, runtime).await?;
                // A result can come right after the turn, and it can start more work. So it takes two quiet turns.
                let mut quiet = !worked;
                loop {
                    if !waiting(runtime) && !editor.plugin_registry.waits_for_programs() && !works(editor, runtime) {
                        if quiet {
                            break;
                        }
                        quiet = true;
                    } else {
                        quiet = false;
                    }
                    anyhow::ensure!(began.elapsed() < Duration::from_secs(10), "a request got no answer");
                    tokio::time::sleep(Duration::from_millis(5)).await;
                    editor.service_background(screen, runtime).await?;
                }
                editor.take_deferred_quit()
            }
            Input::Flare(does) => {
                flare::does(does);
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::Wait(milliseconds) => {
                if let Some(manager) = editor.scripted_manager() {
                    crate::lsp::manager::recorder::postpone(manager, Duration::from_millis(milliseconds), false);
                }
                wait(milliseconds);
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::Terminal { program, does } => {
                super::terminals::act(program, does)?;
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::Server { server, to, message } => {
                let to = to.map(|to| if to == 0 { scripted::asked(server) } else { to });
                scripted::say(server, message, to).await;
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::ServerFails { server, reason } => {
                scripted::fail(server, reason).await;
                editor.service_background(screen, runtime).await?;
                editor.take_deferred_quit()
            }
            Input::Plugins | Input::Lookup(_) | Input::Set(_) | Input::Write(_) | Input::Explored | Input::Searched => anyhow::bail!("this input doesn't work with plugins"),
        };
        Ok(quit.then(|| "quit".to_string()))
    }
}
