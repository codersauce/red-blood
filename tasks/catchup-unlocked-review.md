model: ada
effort: high
kind: review

# Check which old recovery folders get deleted

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness. The part under review deletes files, so a mistake could lose someone's unsaved text.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

red keeps a recovery folder for each start, in `sessions` inside its settings folder. Until now the port only deleted folders with an `editor.lock`. The new code also deletes those from before red 0.17, which have none. These are the conditions:

- The same as in the newer Rust, which is at the end of this task: an ordinary editor's folder, no lock, not written for 30 days, no unsaved work, and not one of the newest 20. The port already counts those 20 in its own way, which isn't part of this review.
- Any doubt, also a file that can't be read, keeps the folder.
- Until the release, the port has a settings folder of its own, `red-blood`, next to Rust red's `red`. Nothing without a lock may go from a folder that Rust red uses. Either folder, or its `sessions`, can be a link.
- No link inside such a folder is ever followed.
- The conditions get checked again right before the deletion.

Look at `red/session/unlocked_sessions.blood`, the changes in `red/session/old_sessions.blood`, `rust_folders` in `red/assets/own_folder.blood`, and where `red/session_writer.blood` calls it. Questions:

- Is there any folder that goes although one of these conditions isn't met?
- What happens if a red opens, saves or resumes the session at any moment of the deletion, or if red ends in the middle of it? Can text get lost, or a folder end up where `red --resume` doesn't find it?
- Can it damage anything outside the one folder?
- `session_entries` now goes back to the start of the open folder first. Does that change anything for its other callers?
- Do the tests in `unlocked_sessions_tests.blood` prove what their names say? Which case is missing?

A small test that shows a finding helps. Use only temporary folders for it. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## The new file

```blood
// Recovery folders from before red 0.17, which made no lock. From delete_if_finished in the newer
// src/session/cleanup.rs. Whatever is unclear keeps the folder.
namespace red.session

/// Nothing shows whether such an editor still runs, so its folder has to be untouched for this long.
priv const UNLOCKED_AGE_NS: i64 = 30 * 24 * 60 * 60 * 1_000_000_000

/// What has to be known before a folder without a lock may go.
pub struct UnlockedCleanup {
    pub now: std.time.Timestamp
    /// Where Rust red keeps its settings and sessions. Nothing in there gets deleted, also if the port's own folder
    /// is a link to it.
    pub rust_folders: Vec<std.path.OsPath>
}

priv fn unlocked_candidate(
    store: SessionStore,
    now: std.time.Timestamp
) -> Option<OldSession> needs { std.sys.Fs, std.os.Libc } fails { Error } {
    let .Some(name) = store.directory.file_name() else { return .None }
    if !is_editor_folder(std.path.OsPath.from_bytes(name).to_str_lossy()) { return .None }
    let directory = open_read_directory(store) catch {
        Error.Io(io) if io.kind == .NotFound => return .None,
        error => fail error,
    }
    defer close_directory(move directory)
    inspect_unlocked_session(directory, store, now)?
}

/// Red names the folder of an ordinary editor like this. A detached session has another name.
priv fn is_editor_folder(owner: str) -> bool {
    let prefix = "editor-"
    owner.starts_with(prefix) && (try std.Uuid.parse(owner[prefix.len()..])).is_ok()
}

/// Only reads. The latest snapshot decides, as in Rust red: the one before it often has edits that were saved later.
priv fn inspect_unlocked_session(
    directory: SnapshotWriteDirectory,
    store: SessionStore,
    now: std.time.Timestamp
) -> Option<OldSession> needs { std.sys.Fs, std.os.Libc } fails { Error } {
    let modified = session_metadata(directory.directory)?.modified
    let .Some(leaves) = known_leaves(directory)? else { return .None }
    // Only the port writes journals, and it always makes a lock first.
    if leaves.contains(EDITOR_LOCK) || leaves.contains(JOURNAL_NAME) { return .None }
    let .Some(written) = leaves.get_cloned(LATEST) else { return .None }
    if now.ns.saturating_sub(written.modified.ns) < UNLOCKED_AGE_NS { return .None }

    let latest = read_generation(directory, LATEST, .Rotate)?
    if has_unsaved_work(latest) || checked_checkpoint(latest)?.is_some() { return .None }
    if leaves.contains(PREVIOUS)
        && read_generation(directory, PREVIOUS, .Rotate)?.generation > latest.generation { return .None }
    if session_metadata(directory.directory)?.modified != modified { return .None }
    verify_leaves(directory, leaves)?
    .Some(OldSession {
        store: store.clone(), directory_id: open_file_identity(directory.directory)?, lock_id: .None,
        saved_at_ms: latest.saved_at_ms, generation: latest.generation, journal_end: .None, modified,
        leaves: move leaves
    })
}

/// Rust red makes the lock first and then looks again. Here the folder first moves out of the reach of `--resume`,
/// and moves back if anything has changed in the meantime. So a folder that stays is as it was before.
priv fn delete_unlocked_session(
    config_dir: std.path.OsPath,
    candidate: OldSession,
    rules: UnlockedCleanup,
    observe: Step -> ()
) -> bool needs { std.sys.Fs, std.os.Libc, red.system.file_io.RenameSys } fails { Error } {
    let .Some((root, owner)) = store_namespace(candidate.store)? else { return false }
    let directory = open_read_directory(candidate.store)?
    defer close_directory(move directory)
    let has_lock = candidate.leaves.contains(SNAPSHOT_LOCK)
    let rotation = rotation_lock(directory, has_lock)?
    let taken = has_lock && rotation.is_none()
    defer release_session_lock(move rotation)?
    if taken { return false }
    observe(.Claimed)

    let path = config_dir.join_str(RETIRED_SESSIONS)
    let retired = open_write_directory(SessionStore.new(path.clone()), true)?
    defer close_directory(move retired)
    let sessions = open_read_directory(SessionStore.new(root.clone()))?
    defer close_directory(move sessions)
    observe(.DirectoryOpened)
    if shares_folder([config_dir.clone(), move root, move path], rules.rust_folders)? { return false }
    if !is_unchanged(directory, candidate, rules.now)? { return false }
    let name = owner.to_str_lossy()
    require_directory_id(sessions, name, candidate.directory_id)?
    let (pid, seed) = std.sys.Fs.temp_seed(name)
    let leaf = "session-$pid-$seed"
    retire_directory(sessions, name, retired, leaf)?
    observe(.Renamed)
    let moved = config_dir.join_str(RETIRED_SESSIONS).join_str(leaf)
    if !((try is_unchanged(directory, candidate, rules.now)) is .Ok(true)) {
        retire_directory(retired, leaf, sessions, name) catch { error => fail retirement_error(moved, error) }
        return false
    }
    finish_retirement(sessions, retired, leaf, directory, candidate, observe) catch {
        error => fail retirement_error(moved, error)
    }
    true
}

/// While it's held, nobody replaces a snapshot. An old folder may have no file for it.
priv fn rotation_lock(
    directory: SnapshotWriteDirectory,
    exists: bool
) -> Option<red.system.private_storage.WorkspaceLock> needs { std.sys.Fs, std.os.Libc } fails { Error } {
    if !exists { return .None }
    session_lock(directory, SNAPSHOT_LOCK, .ExistingLock)?
}

priv fn is_unchanged(
    directory: SnapshotWriteDirectory,
    candidate: OldSession,
    now: std.time.Timestamp
) -> bool needs { std.sys.Fs, std.os.Libc } fails { Error } {
    inspect_unlocked_session(directory, candidate.store, now)? is .Some(current) && same_session(candidate, current)
}

/// Whether one of our folders is one of Rust red's, or lies inside one, or the other way round. Links count as what
/// they lead to. Folders are compared by identity, because one folder can have several paths.
priv fn shares_folder(
    ours: [std.path.OsPath],
    rust_folders: [std.path.OsPath]
) -> bool needs { std.sys.Fs } fails { Error } {
    let theirs: Vec<std.path.OsPath> = []
    for folder in rust_folders {
        theirs.push(folder.clone())
        theirs.push(folder.join_str("sessions"))
    }
    for path in theirs {
        // Only a folder that isn't there at all is no problem. A link that leads nowhere is unclear.
        let found = try std.sys.Fs.stat_os(path)
        if found is .Err(error) && error.kind == .NotFound { continue }
        let their_chain = folder_chain(path)?
        for own in ours {
            let own_chain = folder_chain(own)?
            if own_chain.contains(their_chain[0]) || their_chain.contains(own_chain[0]) { return true }
        }
    }
    false
}

/// The folder itself, and then each one above it.
priv fn folder_chain(path: std.path.OsPath) -> Vec<std.sys.FileId> needs { std.sys.Fs } fails { Error } {
    let .Ok(text) = try path.to_str() else { fail .Invalid("a folder of red isn't UTF-8") }
    let folder = std.sys.Fs.resolve(text) catch { error => fail .Io(error) }
    let chain: Vec<std.sys.FileId> = []
    loop {
        let found = std.sys.Fs.stat(folder) catch { error => fail .Io(error) }
        let .Some(id) = found.file_id() else { fail .Unsupported("unknown file identity") }
        chain.push(id)
        let .Ok(parent) = try std.path.parent(folder) else { return move chain }
        if parent == folder || parent.is_empty() { return move chain }
        folder = move parent
    }
}
```

## The other changes

```diff
```

## The newer Rust, `src/session/cleanup.rs`

```rust
//! Deletes the recovery folders of editors that ended with nothing to recover.

use std::{
    fs, io,
    path::Path,
    time::{Duration, SystemTime},
};

use super::{
    generation, has_unsaved_work, Creation, SessionStore, SnapshotWriteDirectory, LATEST, PREVIOUS,
};
use crate::private_storage::WorkspaceLock;

const EDITOR_LOCK: &str = "editor.lock";
const SNAPSHOT_LOCK: &str = ".snapshot.lock";
/// Finished sessions that stay, newest first.
const KEEP: usize = 20;
/// Red before 0.17 didn't claim its folder, so nothing shows whether such an
/// editor still runs. Its folder has to be untouched for this long.
const UNCLAIMED_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// Deletes old recovery folders in the background.
pub(crate) fn start(root: std::path::PathBuf) {
    let spawned = std::thread::Builder::new()
        .name("session-cleanup".into())
        .spawn(move || {
            if let Err(error) = delete_old(&root, KEEP, SystemTime::now()) {
                crate::log!("Could not delete old session folders: {error}");
            }
        });
    if let Err(error) = spawned {
        crate::log!("Could not start the session cleanup: {error}");
    }
}

/// A folder is deleted only if all of this holds:
/// - Red named it for an ordinary editor, so it isn't a detached session.
/// - `keep` other folders were written later.
/// - It holds nothing but the files Red leaves there after a clean end.
/// - No editor has claimed it.
/// - Its latest snapshot can be read and has no unsaved work.
pub(super) fn delete_old(root: &Path, keep: usize, now: SystemTime) -> io::Result<usize> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(error) => return Err(error),
    };
    let mut sessions: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let owner = entry.file_name().into_string().ok()?;
            uuid::Uuid::try_parse(owner.strip_prefix("editor-")?).ok()?;
            if !entry.file_type().ok()?.is_dir() {
                return None;
            }
            let latest = entry.path().join(LATEST).symlink_metadata().ok()?;
            Some((latest.modified().ok()?, owner))
        })
        .collect();
    sessions.sort_unstable_by(|a, b| b.cmp(a));
    let mut deleted = 0;
    for (written, owner) in sessions.into_iter().skip(keep) {
        match delete_if_finished(root, &owner, written, now) {
            Ok(true) => deleted += 1,
            Ok(false) => {}
            Err(error) => crate::log!("Kept the session folder {owner}: {error}"),
        }
    }
    Ok(deleted)
}

fn delete_if_finished(
    root: &Path,
    owner: &str,
    written: SystemTime,
    now: SystemTime,
) -> anyhow::Result<bool> {
    let store = SessionStore::for_owner(root, owner)?;
    let mut claimed_before = false;
    for entry in fs::read_dir(&store.directory)? {
        match entry?.file_name().to_str() {
            Some(EDITOR_LOCK) => claimed_before = true,
            Some(LATEST | PREVIOUS | SNAPSHOT_LOCK) => {}
            // An interrupted write can hold newer text than the snapshots.
            _ => return Ok(false),
        }
    }
    let age = now.duration_since(written).unwrap_or_default();
    if !claimed_before && age < UNCLAIMED_AGE {
        return Ok(false);
    }

    let directory = SnapshotWriteDirectory::open(&store)?;
    let Some(_editor) = WorkspaceLock::try_claim(directory.create(EDITOR_LOCK, Creation::Lock)?)?
    else {
        return Ok(false);
    };
    let Some(_snapshot) =
        WorkspaceLock::try_claim(directory.create(SNAPSHOT_LOCK, Creation::Lock)?)?
    else {
        return Ok(false);
    };
    // Read it under the claims, since its editor may have written once more.
    let latest = generation::read(directory.open_file(LATEST)?)?;
    if has_unsaved_work(&latest) {
        return Ok(false);
    }
    // The latest snapshot goes last, so an interrupted deletion never leaves
    // an older one with work that has been saved since.
    for name in [PREVIOUS, LATEST] {
        directory.remove_if_exists(name)?;
    }
    // Windows can't delete a file that is still locked. Without its snapshots,
    // nobody can resume the session any more, so the claims can go first.
    drop((_snapshot, _editor));
    for name in [SNAPSHOT_LOCK, EDITOR_LOCK] {
        directory.remove_if_exists(name)?;
    }
    drop(directory);
    // This removes only an empty folder.
    fs::remove_dir(&store.directory)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::tests::snapshot;

    const DAY: Duration = Duration::from_secs(24 * 60 * 60);

    struct Sessions {
        _directory: tempfile::TempDir,
        root: std::path::PathBuf,
        now: SystemTime,
    }

    impl Sessions {
        fn new() -> Self {
            let directory = tempfile::tempdir().unwrap();
            let root = directory.path().canonicalize().unwrap().join("sessions");
            Self {
                _directory: directory,
                root,
                now: SystemTime::now(),
            }
        }

        /// Writes a session that ended `days` ago and returns its name.
        fn add(&self, days: u32, dirty: bool) -> String {
            let owner = format!("editor-{}", uuid::Uuid::new_v4());
            self.write(&owner, days, dirty);
            owner
        }

        fn write(&self, owner: &str, days: u32, dirty: bool) {
            let store = SessionStore::for_owner(&self.root, owner)
                .unwrap()
                .for_editor();
            // The first generation always has unsaved work, as after an edit.
            for dirty in [true, dirty] {
                let mut snapshot = snapshot("text\n");
                snapshot.buffers[0].dirty = dirty;
                store.write(&mut snapshot).unwrap();
            }
            fs::File::options()
                .write(true)
                .open(store.latest_path())
                .unwrap()
                .set_modified(self.now - DAY * days)
                .unwrap();
        }

        fn delete_old(&self, keep: usize) -> usize {
            delete_old(&self.root, keep, self.now).unwrap()
        }

        fn has(&self, owner: &str) -> bool {
            self.root.join(owner).exists()
        }
    }

    #[test]
    fn only_the_newest_finished_sessions_stay() {
        let sessions = Sessions::new();
        let names: Vec<_> = (0..5).map(|days| sessions.add(days, false)).collect();
        assert_eq!(sessions.delete_old(3), 2);
        let left: Vec<_> = names.iter().map(|name| sessions.has(name)).collect();
        assert_eq!(left, [true, true, true, false, false]);
        assert_eq!(sessions.delete_old(3), 0);
    }

    #[test]
    fn a_session_with_unsaved_work_stays() {
        let sessions = Sessions::new();
        let unsaved = sessions.add(90, true);
        assert_eq!(sessions.delete_old(0), 0);
        let store = SessionStore::for_owner(&sessions.root, &unsaved).unwrap();
        assert!(has_unsaved_work(&store.load().unwrap()));
    }

    #[test]
    fn a_session_in_use_stays_until_it_ends() {
        let sessions = Sessions::new();
        let open = sessions.add(90, false);
        let store = SessionStore::for_owner(&sessions.root, &open)
            .unwrap()
            .for_editor();
        let directory = SnapshotWriteDirectory::open(&store).unwrap();
        assert!(store.claim_for_editor(&directory).unwrap());
        assert_eq!(sessions.delete_old(0), 0);
        assert!(store.load().is_ok());

        // Windows doesn't remove a folder that is still open.
        drop((store, directory));
        assert_eq!(sessions.delete_old(0), 1);
        assert!(!sessions.has(&open));
    }

    #[test]
    fn folders_that_are_not_clearly_finished_editors_stay() {
        let sessions = Sessions::new();
        for name in ["detached-work", "editor-notes", "mine"] {
            sessions.write(name, 90, false);
        }
        let damaged = sessions.add(90, false);
        fs::write(sessions.root.join(&damaged).join(LATEST), "{").unwrap();
        let interrupted = sessions.add(90, false);
        fs::write(
            sessions.root.join(&interrupted).join("snapshot-1-1.tmp"),
            "",
        )
        .unwrap();
        fs::write(sessions.root.join(LATEST), "{}").unwrap();
        assert_eq!(sessions.delete_old(0), 0);
        for name in [
            "detached-work",
            "editor-notes",
            "mine",
            &damaged,
            &interrupted,
            LATEST,
        ] {
            assert!(sessions.has(name), "{name}");
        }
    }

    #[test]
    fn a_folder_from_before_claims_stays_for_a_month() {
        let sessions = Sessions::new();
        let [recent, old] = [29, 31].map(|days| sessions.add(days, false));
        for name in [&recent, &old] {
            fs::remove_file(sessions.root.join(name).join(EDITOR_LOCK)).unwrap();
        }
        assert_eq!(sessions.delete_old(0), 1);
        assert!(sessions.has(&recent));
        assert!(!sessions.has(&old));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_another_folder_is_left_alone() {
        let sessions = Sessions::new();
        let real = sessions.add(90, false);
        let elsewhere = sessions.root.with_file_name("elsewhere");
        fs::rename(sessions.root.join(&real), &elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, sessions.root.join(&real)).unwrap();
        assert_eq!(sessions.delete_old(0), 0);
        assert!(elsewhere.join(LATEST).exists());
    }
}
```
