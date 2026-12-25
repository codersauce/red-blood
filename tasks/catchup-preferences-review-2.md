model: ada
effort: high
kind: review

# Review how a text editor saves its preferences

red is a text editor. This project translates it from Rust to Blood. Several open windows of the editor share one settings file, `preferences.json`, with the command history, panel sizes and what plugins store. This is an ordinary code review for correctness: does every change that a user makes end up in the file?

An earlier review, `tasks/catchup-preferences-findings.md`, listed nine cases where a change got lost. Since then the code was rewritten: one background thread does all the writing, and each save carries a copy of the window's preferences and of what the file got from this window last. Please check whether the nine cases are solved, and whether the new code has mistakes of its own.

The Rust original is `src/preferences.rs` of a newer version than the one in `rust/red`. Its changed parts are at the end of this task and count where the two differ.

The Blood code:

- `red/onboarding/preferences/saving.blood`: the copy, the merge, and what happens with a result. `storage.blood`, `store.blood` and `files.blood` change the window's copy.
- `red/editor/prompt/saves.blood`: who asked for a save and learns how it ended, `next_job`, and the last save before quitting (`finish_preferences`, called in `red/editor/run_loop.blood`).
- `red/preferences_writer.blood`: the background thread's side, with `red/system/save/saver.blood` (`take_ended`, `run_and_tell`) and `settings.blood` (`update_settings`, `publish_update`).
- `red/editor/plugins/programs.blood`: a plugin's request to store or delete a value gets its answer once the value is in the file.
- `red/editor/plugins/{settings,session_data,panel_sizes}.blood` and `red/editor/agent/trust.blood` ask for saves.

`git diff main -- red` shows all of it. Two differences from the Rust are meant: plugin values are written at the end of the turn and not inside the call, and a value restored from a session's copy never replaces a newer one in the file.

Questions to answer:

- **Quitting:** is everything in the file after `:q`, after the terminal window closes, and when the detached editor ends? Also with a save that hasn't finished yet or that failed? Can quitting wait for ever?
- **Changes while a save is under way,** including a removed value and a value that's set again. What if that save then fails?
- **Results:** does each requested save get exactly one result, also if nothing had to be written, or if the plugin that waits has ended or was restarted?
- **Idle windows:** does a result arrive without a key press, and does an idle window stay asleep?
- **Another window** that saves at the same time, and file systems without file locks.
- **The tests:** `storage_tests.blood`, `files_tests.blood` and `red/editor/prompt/saves_tests.blood` replace older ones. Does one of them prove less than before (`git show main:red/onboarding/preferences/storage_tests.blood`)?

A small test that shows a finding helps. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## The newer Rust

```rust
impl Preferences {
    /// Applies the changes made since `base` to what the file contains now.
    fn merged_into(&self, base: &Self, mut current: Self) -> Self {
        // Without `..`, a new field cannot be forgotten here.
        let Self {
            command_history,
            native_codex_workspaces,
            search_history,
            picker_history,
            plugin_storage,
            last_seen_version,
            panel_layouts,
            copilot_setup_hint_seen,
            learn_completed_lessons,
            welcome_completed,
            tutorial_progress,
        } = self;
        merge_history(
            command_history,
            &base.command_history,
            &mut current.command_history,
            COMMAND_HISTORY_LIMIT,
        );
        merge_history(
            search_history,
            &base.search_history,
            &mut current.search_history,
            SEARCH_HISTORY_LIMIT,
        );
        for (key, history) in picker_history {
            let base = base.picker_history.get(key).map_or(&[][..], Vec::as_slice);
            if history != base {
                let current = current.picker_history.entry(key.clone()).or_default();
                merge_history(history, base, current, PICKER_HISTORY_LIMIT);
            }
        }
        for key in base.picker_history.keys() {
            if !picker_history.contains_key(key) {
                current.picker_history.remove(key);
            }
        }
        merge_map(
            plugin_storage,
            &base.plugin_storage,
            &mut current.plugin_storage,
        );
        let none = HashMap::new();
        for workspace in panel_layouts.keys().chain(base.panel_layouts.keys()) {
            let ours = panel_layouts.get(workspace).unwrap_or(&none);
            let base = base.panel_layouts.get(workspace).unwrap_or(&none);
            if ours != base {
                let layouts = current.panel_layouts.entry(workspace.clone()).or_default();
                merge_map(ours, base, layouts);
                if layouts.is_empty() {
                    current.panel_layouts.remove(workspace);
                }
            }
        }
        merge_set(
            native_codex_workspaces,
            &base.native_codex_workspaces,
            &mut current.native_codex_workspaces,
        );
        merge_set(
            learn_completed_lessons,
            &base.learn_completed_lessons,
            &mut current.learn_completed_lessons,
        );
        if *last_seen_version != base.last_seen_version {
            current.last_seen_version.clone_from(last_seen_version);
        }
        if *tutorial_progress != base.tutorial_progress {
            current.tutorial_progress.clone_from(tutorial_progress);
        }
        current.copilot_setup_hint_seen |= *copilot_setup_hint_seen;
        current.welcome_completed |= *welcome_completed;
        current
    }
}

/// Appends the entries of `ours` that were added since `base`. A full history
/// drops its oldest entries, so `ours` starts with some end of `base`.
fn merge_history(ours: &[String], base: &[String], current: &mut Vec<String>, limit: usize) {
    let known = (0..=ours.len().min(base.len()))
        .rev()
        .find(|known| base.ends_with(&ours[..*known]))
        .unwrap_or(0);
    for entry in &ours[known..] {
        if current.last() != Some(entry) {
            current.push(entry.clone());
        }
    }
    current.drain(..current.len().saturating_sub(limit));
}

fn merge_map<V: Clone + PartialEq>(
    ours: &HashMap<String, V>,
    base: &HashMap<String, V>,
    current: &mut HashMap<String, V>,
) {
    for (key, value) in ours {
        if base.get(key) != Some(value) {
            current.insert(key.clone(), value.clone());
        }
    }
    for key in base.keys() {
        if !ours.contains_key(key) {
            current.remove(key);
        }
    }
}

fn merge_set<T: Clone + PartialEq>(ours: &[T], base: &[T], current: &mut Vec<T>) {
    for entry in ours {
        if !base.contains(entry) && !current.contains(entry) {
            current.push(entry.clone());
        }
    }
}

// impl PreferencesStore
    pub fn set_plugin_storage(
        &mut self,
        plugin: &str,
        key: &str,
        value: serde_json::Value,
    ) -> anyhow::Result<()> {
        let storage_key = plugin_storage_key(plugin, key);
        if !self.plugin_storage_dirty
            && self.preferences.plugin_storage.get(&storage_key) == Some(&value)
        {
            // Another window may have saved something else in the meantime, so
            // this counts as a change when the next save merges the file.
            self.saved.plugin_storage.remove(&storage_key);
            return Ok(());
        }

        self.preferences.plugin_storage.insert(storage_key, value);
        self.plugin_storage_dirty = true;
        self.save_plugin_storage()
    }

    /// Deletes and immediately persists a plugin-owned preference value.
    pub(crate) fn remove_plugin_storage(
        &mut self,
        plugin: &str,
        key: &str,
    ) -> anyhow::Result<bool> {
        let storage_key = plugin_storage_key(plugin, key);
        let value = self.preferences.plugin_storage.remove(&storage_key);
        let removed = value.is_some();
        if !removed && !self.plugin_storage_dirty {
            return Ok(false);
        }
        // The merge only removes what this window knows from the file.
        if let Some(value) = value {
            self.saved.plugin_storage.insert(storage_key, value);
        }
        self.plugin_storage_dirty = true;
        self.save_plugin_storage()?;
        Ok(removed)
    }

    /// Flushes deferred preferences and ordered exit-hook values in one write.
    pub(crate) fn flush_plugin_storage(
        &mut self,
        updates: Vec<(String, String, serde_json::Value)>,
    ) -> anyhow::Result<()> {
        for (plugin, key, value) in updates {
            self.preferences
                .plugin_storage
                .insert(plugin_storage_key(&plugin, &key), value);
            self.plugin_storage_dirty = true;
        }
        self.save_plugin_storage()
    }

    /// Returns an opaque copy suitable for co-snapshotting with editor recovery.
    ///
    /// Keys and values are intentionally not interpreted here so data from an
    /// unavailable or newer plugin survives Red upgrades and plugin reinstalls.
    #[must_use]
    pub fn plugin_storage_snapshot(&self) -> HashMap<String, serde_json::Value> {
        self.preferences.plugin_storage.clone()
    }

    /// Restores opaque plugin values without deleting keys written after the snapshot.
    pub fn merge_plugin_storage_snapshot(
        &mut self,
        snapshot: &HashMap<String, serde_json::Value>,
    ) -> anyhow::Result<()> {
        for (key, value) in snapshot {
            if let std::collections::hash_map::Entry::Vacant(entry) =
                self.preferences.plugin_storage.entry(key.clone())
            {
                entry.insert(value.clone());
                self.plugin_storage_dirty = true;
            }
        }
        self.save_plugin_storage()
    }

    fn save_plugin_storage(&mut self) -> anyhow::Result<()> {
        self.save()?;
        self.plugin_storage_dirty = false;
        Ok(())
    }

    /// Persists owner-only JSON for filesystem-backed stores.
    ///
    /// Other windows share the file, so only this window's own changes are
    /// applied to it. In-memory stores treat saving as a successful no-op.
    pub fn save(&mut self) -> anyhow::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Some file systems have no locks. Saving still works there, but two
        // windows that save at the same moment can miss each other's changes.
        let _lock = WorkspaceLock::acquire(&path.with_file_name(".preferences.lock"))
            .inspect_err(|error| {
                log_if_configured(&format!("could not lock preferences: {error}"));
            })
            .ok();
        let merged = match read_preferences(path).map(|text| serde_json::from_str(&text)) {
            Ok(Ok(current)) => self.preferences.merged_into(&self.saved, current),
            // Damaged preferences load as empty ones and get replaced.
            Ok(Err(_)) => self.preferences.clone(),
            Err(error)
                if error.downcast_ref::<io::Error>().is_some_and(|error| {
                    matches!(
                        error.kind(),
                        io::ErrorKind::NotFound | io::ErrorKind::InvalidData
                    )
                }) =>
            {
                self.preferences.clone()
            }
            Err(error) => return Err(error),
        };
        let contents = serde_json::to_string_pretty(&merged)?;
        write_preferences(path, contents.as_bytes())?;
        self.saved = self.preferences.clone();
        Ok(())
    }

}

fn write_preferences(path: &Path, contents: &[u8]) -> anyhow::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => anyhow::ensure!(
            metadata.is_file(),
            "preferences path {} is not a regular file",
            path.display()
        ),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    Ok(replace_contents(path, contents)?)
}
```

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
