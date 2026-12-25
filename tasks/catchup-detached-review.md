model: ada
effort: high
kind: review

# Check who gets a detached editor, and the hint about unsaved work

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness, in two independent parts. The changes are at the end of this task.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Part 1: clients of a detached editor.** The editor can run without a terminal, and one client at a time shows it. Your last review found three cases, and commit 7f03ce67 repairs them: a waiting client that leaves cost the next one its turn, an editor that had quit still let clients in, and the limit of connections closed new ones without an answer. Now nobody is accepted while nine connections are open, and the others wait in the socket's queue. Look at `red/detach/{attachment,connection,server}.blood` and `owner_tests.blood`. Is each case repaired? Can the loop now sleep too long, spin without a pause, or leave a client without its goodbye? The newer Rust for this is in `tasks/catchup-preferences-review-3.md`.

**Part 2: unsaved work after a crash.** If a detached session starts and an earlier owner of the same name left unsaved work, red now says how to open it. In Rust red all owners of a session start in the folder `detached-NAME`. In the port each start has a folder of its own, `detached-NAME-UUID`, so nothing could be replaced before either, but nothing said that the text was there. Look at `SessionStore.has_unsaved_detached_work` in `red/session/old_sessions.blood`, `find_unsaved_work` in `red/startup.blood` and `Editor.report_unsaved_detached_work` in `red/editor/notifications/publish.blood`. Questions:

- Does it find the work whenever `red --resume` would open it, and stay silent when an editor has it open, when it's saved, or when it belongs to another session?
- Can the look itself harm a recovery folder, or get in the way of a `red --resume` or another start at the same moment?
- Does an unreadable folder or a missing one ever stop the start?

A small test that shows a finding helps. Tests of the whole editor need `--dev` to stay within the memory limit. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## Part 1, the change

```diff
diff --git a/red/detach/attachment.blood b/red/detach/attachment.blood
index 89127e29..caea9587 100644
--- a/red/detach/attachment.blood
+++ b/red/detach/attachment.blood
@@ -20,7 +20,8 @@ priv fn claim_attachment(mut peers: Vec<ClientLink>, now: u64) needs { std.os.Li
         if !attached {
             ClientLink.let_in(mut peer, now)
             attached = true
-            limit = ATTACHED_CLIENT_GRACE
+            // It may have given up while it was waiting.
+            limit = if peer_has_closed(peer.stream) { LEAVING_CLIENT_LIMIT } else { ATTACHED_CLIENT_GRACE }
         } else if now.saturating_sub(peer.since) >= limit {
             ClientLink.turn_away(mut peer, now)
         }
diff --git a/red/detach/connection.blood b/red/detach/connection.blood
index 7a27270a..3d99c676 100644
--- a/red/detach/connection.blood
+++ b/red/detach/connection.blood
@@ -277,9 +277,11 @@ pub fn ClientLink.send(mut peer: ClientLink, message: red.session.ipc.ServerMess
     peer.output.push_back(red.session.ipc.encode_server(message) catch { e => fail client_error(e) })
 }
 
-/// Tell a client that the session is over, after any answer that's on its way.
+/// Tell the attached client that the session is over, after any answer that's on its way. The others only see that
+/// their connection closes, as in Rust red.
 priv fn say_goodbye(mut peer: ClientLink) needs { std.sys.Clock } {
-    if peer.phase == .Attached && (try peer.answer(.Stopped, .Stopped)).is_err() { peer.phase = .Closed }
+    if peer.phase == .Writing { return }
+    if peer.phase != .Attached || (try peer.answer(.Stopped, .Stopped)).is_err() { peer.phase = .Closed }
 }
 
 /// Look at every byte, so that the time doesn't tell how much of a token was right.
diff --git a/red/detach/server.blood b/red/detach/server.blood
index 975ebf6d..e33c824c 100644
--- a/red/detach/server.blood
+++ b/red/detach/server.blood
@@ -24,8 +24,8 @@ pub layer OwnerWait.Live(sleeper: view tty.Sleeper): OwnerWait needs { tty.Sourc
 
 // Only while a client is slow to read, waits for its turn, or is being turned away. An idle owner has no timer (improvement 7).
 priv const SHORT_WAIT: u64 = 10_000_000
-/// Rust red has no limit. More clients than this are closed at once, without an answer.
-priv const MAX_BUSY_CONNECTIONS: u64 = 8
+/// Rust red has no limit. Any more clients stay in the socket's queue until one of these has gone.
+priv const MAX_CONNECTIONS: u64 = 9
 /// Room for the frame of a big window, so that the owner needn't wait for its client. macOS starts with 8 KiB.
 priv const SEND_BUFFER: i32 = 256 * 1024
 
@@ -73,47 +73,48 @@ priv fn drive_owner(
     }
     loop {
         services.now = red.config.NotificationTime { monotonic: std.sys.Clock.now(), wall: std.sys.Clock.wall() }
-        let accepting = listener.is_some()
-        if listener is .Some(socket) { accepting = accept_clients(socket, mut peers) }
-        claim_attachment(mut peers, services.now.monotonic)
+        // An editor that has quit only finishes the answers that are on their way.
+        let quitting = core.stopped()
+        let accepting = !quitting && listener.is_some()
+        if !quitting {
+            if listener is .Some(socket) { accepting = accept_clients(socket, mut peers) }
+            claim_attachment(mut peers, services.now.monotonic)
+        }
 
         let progress = false
         for peer in mut peers {
+            if quitting && peer.phase != .Writing { continue }
             if advance_connection(mut peer, expected_token, mut core, mut services) { progress = true }
         }
         let stopped = close_finished(mut core, mut peers)
         if stopped { return true }
 
+        if !core.stopped() {
+            let _ = core.tick(mut services) catch { error => fail editor_error(error) }
+        }
         if core.stopped() {
-            // It quit by itself, for example once a save was done. Its client hears about it first.
+            // It can also quit by itself, for example once a save is done. Its client hears about it first.
             for peer in mut peers { say_goodbye(mut peer) }
             if !writing(peers) { return true }
-        } else {
-            let _ = core.tick(mut services) catch { error => fail editor_error(error) }
-            // Nothing would wake the owner of an editor that has just quit.
-            if core.stopped() { continue }
         }
         if listener.is_none() && peers.len_linear() == 0 { return false }
         if !progress { wait_for_work(if accepting { listener } else { .None }, accepting, peers, core)? }
     }
 }
 
-/// Take everybody who is waiting. `claim_attachment` decides who gets the editor. False means that no client can be accepted for now, as when there are too many open files. Rust red ends then, and
-/// loses what isn't saved.
+/// Take those who are waiting, as long as there's room. `claim_attachment` decides who gets the editor. False means
+/// that no client can be accepted for now, as when there are too many open files. Rust red ends then, and loses
+/// what isn't saved.
 priv fn accept_clients(
     listener: std.os.Fd,
     mut peers: Vec<ClientLink>
-) -> bool needs { std.sys.Unix, std.sys.Net, std.sys.Clock, std.os.Libc } {
-    loop {
+) -> bool needs { std.sys.Unix, std.sys.Clock, std.os.Libc } {
+    while peers.len_linear() < MAX_CONNECTIONS {
         let stream = std.sys.Unix.accept(listener) catch { error => return error.kind is .WouldBlock }
-        let attached = peers.view_linear().any { peer => !peer.busy }
-        if attached && peers.len_linear() > MAX_BUSY_CONNECTIONS {
-            std.sys.Net.close_quiet(move stream)
-            continue
-        }
         let _ = widen_send_buffer(stream)
         peers.push_linear(ClientLink.waiting(move stream, std.sys.Clock.now()))
     }
+    false
 }
 
 /// A smaller buffer only makes big frames slower, so a refusal doesn't matter.
```

## Part 2, the change

```diff
diff --git a/red/editor/notifications/publish.blood b/red/editor/notifications/publish.blood
index e56e754a..1bbd5831 100644
--- a/red/editor/notifications/publish.blood
+++ b/red/editor/notifications/publish.blood
@@ -89,6 +89,15 @@ priv fn report_issue_details(
     set_notification_message(mut notifications, .Error, .Some(message.clone()), now.monotonic)
 }
 
+/// Says how to open what the last owner of this detached session didn't save.
+pub fn Editor.report_unsaved_detached_work(mut editor: Editor, now: red.config.NotificationTime) {
+    let message = "`red --resume` opens the unsaved work of the last session."
+    let notice = red.config.Notice.new(move .Editor, .Warning, message.clone()).with_key(.Text("session:unsaved"))
+    if (try editor.notifications.notifications.publish(move notice, now)).is_err() {
+        editor.notifications.notification_fallback = .Some(message)
+    }
+}
+
 priv fn resolve_issue(
     mut notifications: Notifications,
     source: red.config.NotificationSource,
diff --git a/red/session/old_sessions.blood b/red/session/old_sessions.blood
index c820f119..8d3cae40 100644
--- a/red/session/old_sessions.blood
+++ b/red/session/old_sessions.blood
@@ -215,13 +215,7 @@ priv fn preferred_session(
     }
     defer close_directory(move pinned)
     let stores: Vec<SessionStore> = [move root]
-    for name in move session_entries(pinned)? {
-        let path = directory.join_path(name)
-        let metadata = std.sys.Fs.stat_os(path) catch { error => fail .Io(error) }
-        if metadata.kind == .Dir {
-            stores.push(SessionStore { directory: move path, namespace_root: .Some(directory.clone()) })
-        }
-    }
+    for store in move owner_stores(directory, pinned)? { stores.push(move store) }
 
     let latest: Option<PreferredSession> = .None
     let last_error = Error.Invalid("no recoverable session snapshots found")
@@ -237,6 +231,66 @@ priv fn preferred_session(
     move best
 }
 
+priv fn owner_stores(
+    directory: std.path.OsPath,
+    pinned: SnapshotWriteDirectory
+) -> Vec<SessionStore> needs { std.sys.Fs, std.os.Libc } fails { Error } {
+    let stores: Vec<SessionStore> = []
+    for name in move session_entries(pinned)? {
+        let path = directory.join_path(name)
+        let metadata = std.sys.Fs.stat_os(path) catch { error => fail .Io(error) }
+        if metadata.kind == .Dir {
+            stores.push(SessionStore { directory: move path, namespace_root: .Some(directory.clone()) })
+        }
+    }
+    stores
+}
+
+/// Whether an earlier owner of the detached session `session` left unsaved work that no editor has open, for example
+/// after a crash. A folder that can't be read stays as it is, and only `unreadable` says so.
+/// From SessionStore::for_detached_owner in the newer src/session.rs. There, all owners of a session start in the
+/// same folder. Here each has its own.
+pub fn SessionStore.has_unsaved_detached_work(
+    directory: std.path.OsPath,
+    session: str,
+    mut unreadable: Vec<CleanupFailure>
+) -> bool needs { std.sys.Fs, std.os.Libc } fails { Error } {
+    check_session_root(directory)?
+    let pinned = open_read_directory(SessionStore.new(directory.clone())) catch {
+        Error.Io(io) if io.kind == .NotFound => return false,
+        error => fail error,
+    }
+    defer close_directory(move pinned)
+    for store in move owner_stores(directory, pinned)? {
+        let .Some(name) = store.directory.file_name() else { continue }
+        if !is_detached_owner(std.path.OsPath.from_bytes(name).to_str_lossy(), session) { continue }
+        let unsaved = holds_unclaimed_work(store) catch {
+            error => {
+                unreadable.push(CleanupFailure { path: store.directory.clone(), error: move error })
+                false
+            }
+        }
+        if unsaved { return true }
+    }
+    false
+}
+
+/// `detached-NAME` is from Rust red, `detached-NAME-UUID` from here. A session can also be called `NAME-2`.
+priv fn is_detached_owner(owner: str, session: str) -> bool {
+    let shared = "detached-$session"
+    if owner == shared { return true }
+    owner.starts_with("$shared-") && (try std.Uuid.parse(owner[shared.len() + 1..])).is_ok()
+}
+
+/// The claim comes first, so that nobody can write or resume during the look.
+priv fn holds_unclaimed_work(store: SessionStore) -> bool needs { std.sys.Fs, std.os.Libc } fails { Error } {
+    let .Some(claim) = claim_for_editor(store, .Resume)? else { return false }
+    defer EditorClaim.release(move claim)?
+    // An owner that ended before its first snapshot has lost nothing.
+    if load_optional(store)?.is_none() { return false }
+    rank_session(store)?.rank.unsaved
+}
+
 priv fn rank_session(
     store: SessionStore
 ) -> PreferredSession needs { std.sys.Fs, std.os.Libc } fails { Error } {
diff --git a/red/startup.blood b/red/startup.blood
index a25df98b..68f45819 100644
--- a/red/startup.blood
+++ b/red/startup.blood
@@ -314,6 +314,7 @@ priv fn prepare_session_editor(
     // Journals and old sessions move between folders in here, and those moves refuse a symlink.
     let directory = resolved_config_dir(config_dir)
     let root = directory.join_str("sessions")
+    let left_unsaved_work = find_unsaved_work(root, args.core_session, config.log_file)
     let (claim, unclaimed, base) = claim_session(root, args)?
     defer release_startup_claim(move claim)
     let (recovered, first) = recover_startup(claim, directory, services.buffer_ids, move base)?
@@ -350,9 +351,33 @@ priv fn prepare_session_editor(
         editor.bring_back_plugin_data(services, red.plugin.PluginPackageManager.new(directory))
     }
     editor.set_workspace_session(services, move workspace, startup_view(saved))
+    if left_unsaved_work { editor.report_unsaved_detached_work(services.now) }
     move editor
 }
 
+/// Look before the new owner makes its own folder. It starts in any case.
+priv fn find_unsaved_work(
+    sessions_root: std.path.OsPath,
+    core_session: Option<str>,
+    log_file: Option<str>
+) -> bool needs { std.sys.Fs, std.os.Libc, std.sys.Clock } {
+    let .Some(session) = core_session else { return false }
+    let unreadable: Vec<red.session.CleanupFailure> = []
+    let found = red.session.SessionStore.has_unsaved_detached_work(sessions_root, session, mut unreadable) catch {
+        error => {
+            unreadable.push(red.session.CleanupFailure { path: sessions_root.clone(), error: move error })
+            false
+        }
+    }
+    let lines: Vec<str> = []
+    for failure in unreadable {
+        let reason = red.editor.session_error(failure.error).message
+        lines.push("Can't tell if ${failure.path.to_str_lossy()} has unsaved work: $reason")
+    }
+    log_skipped_files(log_file, lines)
+    found
+}
+
 priv fn startup_view<T>(item: Option<T>) -> Option<view T> from { item } {
     if item is .Some(value) { .Some(value) } else { .None }
 }
```

## Part 2, the Rust

```diff
diff --git a/src/editor/notifications.rs b/src/editor/notifications.rs
index 2cd510341..30df5ba7b 100644
--- a/src/editor/notifications.rs
+++ b/src/editor/notifications.rs
@@ -273,6 +273,17 @@ impl Editor {
         self.set_notification_message(Severity::Error, Some(message.to_owned()));
     }
 
+    /// Says how to open what the last owner of this detached session didn't save.
+    pub(crate) fn report_unsaved_detached_work(&mut self) {
+        let message = "`red --resume` opens the unsaved work of the last session.";
+        let notice = Notice::new(NotificationSource::Editor, Severity::Warning, message)
+            .with_key("session:unsaved");
+        if let Err(error) = self.publish_notification(notice) {
+            log!("could not retain the resume notice: {error}");
+            self.notification_fallback = Some(message.to_owned());
+        }
+    }
+
     pub(super) fn resolve_issue(&mut self, source: &NotificationSource, key: &str) {
         let key = crate::notification::NotificationKey::from(key);
         let ids: Vec<_> = self
diff --git a/src/session.rs b/src/session.rs
index d7deaffde..364dcd36a 100644
--- a/src/session.rs
+++ b/src/session.rs
@@ -377,6 +377,44 @@ impl SessionStore {
         self
     }
 
+    /// Claims the store for the owner of the detached session `session`.
+    ///
+    /// Every start of a session uses the same store, so an owner that crashed
+    /// leaves its unsaved work where the next one writes. That work stays, and
+    /// the new owner gets a store of its own. Returns true if there is such
+    /// work and it can be resumed.
+    pub fn for_detached_owner(
+        directory: impl AsRef<Path>,
+        session: &str,
+    ) -> anyhow::Result<(Self, bool)> {
+        let directory = directory.as_ref();
+        let store = Self::for_owner(directory, &format!("detached-{session}"))?.for_editor();
+        // The claim comes first, so nobody can write or resume after the check.
+        let claimed = SnapshotWriteDirectory::open(&store)
+            .and_then(|directory| store.claim_for_editor(&directory))
+            .unwrap_or_else(|error| {
+                crate::log!("Could not use the last recovery folder of {session}: {error}");
+                false
+            });
+        let left_unsaved_work = match store.load_optional() {
+            _ if !claimed => false,
+            Ok(Some(snapshot)) if has_unsaved_work(&snapshot) => true,
+            Ok(_) => return Ok((store, false)),
+            // It may hold unsaved work, but Red can't open it.
+            Err(error) => {
+                crate::log!("Kept the last recovery folder of {session}: {error}");
+                false
+            }
+        };
+        Ok((Self::for_new_editor(directory)?, left_unsaved_work))
+    }
+
+    /// Creates a store that no other editor uses. The cleanup knows its name.
+    pub(crate) fn for_new_editor(directory: impl AsRef<Path>) -> anyhow::Result<Self> {
+        let owner = format!("editor-{}", uuid::Uuid::new_v4());
+        Ok(Self::for_owner(directory, &owner)?.for_editor())
+    }
+
     /// Claims and loads the preferred snapshot that no running editor owns.
     ///
     /// When the preferred session is open elsewhere, only unsaved work is
@@ -3416,6 +3454,70 @@ mod tests {
         assert_eq!(work.buffers[0].contents, "crashed");
     }
 
+    #[test]
+    fn a_detached_owner_leaves_unsaved_work_to_resume() {
+        let directory = tempfile::tempdir().unwrap();
+        let root = directory.path().canonicalize().unwrap();
+        let start = || SessionStore::for_detached_owner(&root, "work").unwrap();
+        let shared = root.join("detached-work");
+        let write = |store: &SessionStore, contents: &str, dirty: bool| {
+            let mut value = snapshot(contents);
+            value.buffers[0].dirty = dirty;
+            store.write(&mut value).unwrap();
+        };
+
+        // A clean end lets the next owner continue in the same folder.
+        let (first, left) = start();
+        assert_eq!((&first.directory, left), (&shared, false));
+        write(&first, "saved", false);
+        drop(first);
+        let (crashed, left) = start();
+        assert_eq!((&crashed.directory, left), (&shared, false));
+        write(&crashed, "crashed", true);
+        drop(crashed);
+
+        let (next, left) = start();
+        assert!(left);
+        assert_ne!(next.directory, shared);
+        for contents in ["one", "two", "three"] {
+            write(&next, contents, true);
+        }
+        assert_eq!(
+            cleanup::delete_old(&root, 0, std::time::SystemTime::now()).unwrap(),
+            0
+        );
+
+        // The new owner still runs, so resuming offers the old work.
+        let (resumed, work) = SessionStore::resume_for_editor(&root).unwrap();
+        assert_eq!(resumed.directory, shared);
+        assert_eq!(work.buffers[0].contents, "crashed");
+
+        // While that editor has it open, there is nothing to resume.
+        let (other, left) = start();
+        assert!(!left);
+        assert_ne!(other.directory, shared);
+
+        write(&resumed, "crashed", false);
+        drop((resumed, other));
+        assert_eq!(start().0.directory, shared);
+    }
+
+    #[test]
+    fn a_detached_owner_keeps_a_snapshot_it_cannot_read() {
+        let directory = tempfile::tempdir().unwrap();
+        let root = directory.path().canonicalize().unwrap();
+        let shared = root.join("detached-work");
+        fs::create_dir(&shared).unwrap();
+        fs::write(shared.join(LATEST), "{").unwrap();
+
+        let (store, left) = SessionStore::for_detached_owner(&root, "work").unwrap();
+        assert!(!left);
+        for contents in ["one", "two"] {
+            store.write(&mut snapshot(contents)).unwrap();
+        }
+        assert_eq!(fs::read_to_string(shared.join(LATEST)).unwrap(), "{");
+    }
+
     #[test]
     fn resume_prefers_older_dirty_work_and_reuses_its_owner_until_clean() {
         let directory = tempfile::tempdir().unwrap();
diff --git a/src/startup.rs b/src/startup.rs
index a6aef193b..e5c4d93f8 100644
--- a/src/startup.rs
+++ b/src/startup.rs
@@ -86,15 +86,10 @@ pub async fn prepare_configured_editor(
         None
     };
     loaded.config.startup_session_resumed |= workspace_snapshot.is_some();
-    let session_store = match (&args.core_session, resumed_store) {
-        (Some(session), _) => {
-            SessionStore::for_owner(&session_root, &format!("detached-{session}"))?.for_editor()
-        }
-        (None, Some(store)) => store,
-        (None, None) => {
-            SessionStore::for_owner(&session_root, &format!("editor-{}", uuid::Uuid::new_v4()))?
-                .for_editor()
-        }
+    let (session_store, left_unsaved_work) = match (&args.core_session, resumed_store) {
+        (Some(session), _) => SessionStore::for_detached_owner(&session_root, session)?,
+        (None, Some(store)) => (store, false),
+        (None, None) => (SessionStore::for_new_editor(&session_root)?, false),
     };
 
     let lsp = Box::new(LspManager::new(loaded.config.lsp.clone())) as Box<dyn LspClient>;
@@ -155,6 +150,9 @@ pub async fn prepare_configured_editor(
         editor.enable_update_checks(Config::path("cache/updates"));
     }
     editor.set_session_store(session_store);
+    if left_unsaved_work {
+        editor.report_unsaved_detached_work();
+    }
     crate::session::cleanup::start(session_root);
 
     Ok(editor)
```
