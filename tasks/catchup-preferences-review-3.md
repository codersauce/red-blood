model: ada
effort: high
kind: review

# Check the repairs of the preferences, and who gets a detached editor

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness, in two independent parts.

**Part 1: the preferences.** Your review in `tasks/catchup-preferences-findings-2.md` listed seven findings and some limits. Commit 08845f5b repairs them (`git show 08845f5b -- red`), except number 7, where Rust red also drops a filter that couldn't be written. Check each repair, and whether it has mistakes of its own. Look at `red/onboarding/preferences/{saving,storage}.blood`, `red/editor/prompt/saves.blood`, `red/editor/turn.blood`, `red/system/save/saver.blood` (`take_ended`) and the new tests. Is there still a way to lose a change, or to get a success reply for a value that isn't in the file?

**Part 2: a new client of a detached editor.** The editor can run without a terminal, and one client at a time shows it. A newer Rust red lets a new client in as soon as the last one has left, even if the editor hasn't noticed yet. The Rust is at the end of this task, the Blood in `red/detach/{attachment,connection,server}.blood`, with its test in `owner_tests.blood`. In Blood one loop serves all clients, so a waiting client is a phase and not a task. Questions:

- Does exactly one client get the editor, in every order of arriving and leaving? Is one turned away that Rust would let in, or the other way round?
- What happens to a waiting client if the editor ends, if the client leaves by itself, or if it only wants to stop the session?
- Can a waiting client hold up the editor, or keep an idle editor awake for longer than it waits?

A small test that shows a finding helps. Tests of the whole editor need `--dev` to stay within the memory limit. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## The Rust for part 2

```diff
diff --git a/src/headless/mod.rs b/src/headless/mod.rs
index 1d52ca747..4c632a5d1 100644
--- a/src/headless/mod.rs
+++ b/src/headless/mod.rs
@@ -7,7 +7,10 @@ use std::time::Duration;
 #[cfg(any(unix, test))]
 use std::rc::Rc;
 #[cfg(unix)]
-use std::{cell::Cell, path::Path};
+use std::{
+    os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd},
+    path::Path,
+};
 
 pub use crate::session_ipc::*;
 use tokio::io::{AsyncRead, AsyncWrite, BufReader, ReadHalf, WriteHalf};
@@ -17,6 +20,80 @@ use tokio::io::AsyncBufRead;
 #[cfg(unix)]
 use tokio::net::UnixStream;
 
+/// How long a new client may find the previous one still connected. A process that is
+/// ending can take a moment to close its connection.
+#[cfg(unix)]
+const ATTACHED_CLIENT_GRACE: Duration = Duration::from_millis(500);
+
+/// How long a new client waits while the owner cleans up after the previous one, which
+/// can take as long as the editor is busy. Clients give up after
+/// [`CLIENT_HANDSHAKE_TIMEOUT`].
+#[cfg(unix)]
+const LEAVING_CLIENT_LIMIT: Duration = Duration::from_secs(3);
+
+#[cfg(unix)]
+enum Attachment {
+    Free,
+    /// Holds a second handle to the client's connection, to ask whether it is open.
+    Attached(OwnedFd),
+    /// The client is gone and the owner is about to clean up after it.
+    Leaving,
+}
+
+/// Attaches a new client, waiting for a previous client that has already gone.
+/// Returns `false` if another client is attached.
+#[cfg(unix)]
+async fn claim_attachment(
+    attachment: &tokio::sync::watch::Sender<Attachment>,
+    connection: BorrowedFd<'_>,
+) -> std::io::Result<bool> {
+    let started = tokio::time::Instant::now();
+    let mut changes = attachment.subscribe();
+    loop {
+        // Look at the connection itself. The owner may not have read its end yet.
+        let connected = match &*changes.borrow_and_update() {
+            Attachment::Free => None,
+            Attachment::Attached(client) => Some(!peer_has_closed(client.as_fd())?),
+            Attachment::Leaving => Some(false),
+        };
+        let retry_at = match connected {
+            None => {
+                attachment.send_replace(Attachment::Attached(connection.try_clone_to_owned()?));
+                return Ok(true);
+            }
+            Some(true) if started.elapsed() >= ATTACHED_CLIENT_GRACE => return Ok(false),
+            Some(true) => tokio::time::Instant::now() + Duration::from_millis(10),
+            Some(false) if started.elapsed() >= LEAVING_CLIENT_LIMIT => return Ok(false),
+            Some(false) => started + LEAVING_CLIENT_LIMIT,
+        };
+        _ = tokio::time::timeout_at(retry_at, changes.changed()).await;
+    }
+}
+
+/// Whether the other end of a socket is closed, even if there is still data to read.
+#[cfg(unix)]
+fn peer_has_closed(socket: BorrowedFd<'_>) -> std::io::Result<bool> {
+    let mut poll = libc::pollfd {
+        fd: socket.as_raw_fd(),
+        // macOS reports a closed peer only to callers that ask for input.
+        events: libc::POLLIN,
+        revents: 0,
+    };
+    loop {
+        // SAFETY: `poll` is one valid entry, and `socket` stays open during the call.
+        if unsafe {
+            libc::poll(&mut poll, 1, /*timeout*/ 0)
+        } >= 0
+        {
+            return Ok(poll.revents & libc::POLLHUP != 0);
+        }
+        let error = std::io::Error::last_os_error();
+        if error.kind() != std::io::ErrorKind::Interrupted {
+            return Err(error);
+        }
+    }
+}
+
 #[cfg(unix)]
 /// Runs the detachable editor owner until an authenticated client stops it.
 ///
@@ -32,7 +109,7 @@ pub async fn serve_editor_session(
         .run_until(async move {
             let _perf_session = crate::perf::PerfSession::start();
             let core = Rc::new(tokio::sync::Mutex::new(core));
-            let attached = Rc::new(Cell::new(false));
+            let attachment = Rc::new(tokio::sync::watch::Sender::new(Attachment::Free));
             let (stop_sender, mut stop_receiver) = tokio::sync::mpsc::unbounded_channel();
             let mut background_interval = tokio::time::interval(Duration::from_millis(10));
             background_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
@@ -45,27 +122,27 @@ pub async fn serve_editor_session(
                     }
                     accepted = session.listener.accept() => {
                         let (stream, _) = accepted?;
-                        if attached.get() {
-                            tokio::task::spawn_local(reject_busy_connection(
-                                stream,
-                                session.token().to_string(),
-                                stop_sender.clone(),
-                            ));
-                            continue;
-                        }
-                        attached.set(true);
                         let core = Rc::clone(&core);
-                        let attached = Rc::clone(&attached);
+                        let attachment = Rc::clone(&attachment);
                         let token = session.token().to_string();
                         let stop_sender = stop_sender.clone();
                         tokio::task::spawn_local(async move {
+                            if !claim_attachment(&attachment, stream.as_fd())
+                                .await
+                                .unwrap_or(false)
+                            {
+                                reject_busy_connection(stream, token, stop_sender).await;
+                                return;
+                            }
                             let stop = serve_editor_connection(stream, &token, Rc::clone(&core))
                                 .await
                                 .unwrap_or(false);
+                            attachment.send_replace(Attachment::Leaving);
                             let mut core = core.lock().await;
                             core.clear_pending_paste();
                             core.client_disconnected();
-                            attached.set(false);
+                            drop(core);
+                            attachment.send_replace(Attachment::Free);
                             if stop {
                                 _ = stop_sender.send(());
                             }
@@ -1279,8 +1356,8 @@ mod tests {
                 .await
                 .unwrap();
             drop(first); // Simulate a terminal or SSH connection disappearing.
-            tokio::time::sleep(Duration::from_millis(20)).await;
 
+            // The owner may not have noticed yet, but the session is not busy.
             let mut second = connect_session(directory.path(), "work", None, (40, 10))
                 .await
                 .unwrap();
@@ -1312,6 +1389,35 @@ mod tests {
         server_result.unwrap();
     }
 
+    #[cfg(unix)]
+    #[tokio::test]
+    async fn a_new_client_waits_only_for_a_client_that_has_gone() {
+        let (mut client, owner_end) = std::os::unix::net::UnixStream::pair().unwrap();
+        let attachment = tokio::sync::watch::Sender::new(Attachment::Attached(
+            owner_end.try_clone().unwrap().into(),
+        ));
+        let claim = || claim_attachment(&attachment, owner_end.as_fd());
+        assert!(!claim().await.unwrap(), "the first client is still there");
+
+        // The owner still has input to read, so it has not noticed that the client left.
+        std::io::Write::write_all(&mut client, b"input").unwrap();
+        drop(client);
+        let leave = async {
+            for next in [Attachment::Leaving, Attachment::Free] {
+                tokio::time::sleep(Duration::from_millis(20)).await;
+                attachment.send_replace(next);
+            }
+        };
+        // The connection of the client that takes over is open.
+        let (_next_client, next_end) = std::os::unix::net::UnixStream::pair().unwrap();
+        let next = || claim_attachment(&attachment, next_end.as_fd());
+        let (first, second, ()) = tokio::join!(next(), next(), leave);
+        assert!(
+            first.unwrap() ^ second.unwrap(),
+            "exactly one waiting client is attached"
+        );
+    }
+
     #[cfg(unix)]
     #[tokio::test]
     async fn idle_editor_owner_accepts_authenticated_stop_control() {
```

## The newer Rust for part 1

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
