model: ada
effort: high
kind: review

# Review: --resume with a damaged journal block in the latest snapshot

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness. The code brings back people's unsaved text after a crash, so a mistake could lose some of it.

**Sources.** Work only from this folder, the Rust code of red and vimlet if you can reach it, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**How it works.** The port keeps two snapshots, `latest.json` and `previous.json`, and a journal of every action since. A block in each snapshot (`JournalCheckpoint`, checked by `checked_checkpoint` in `red/session/journal/record.blood`) says where the journal goes on. After a crash, `--resume` loads a snapshot (`select` in `red/session/generation.blood`), puts a marker next to it (`begin_replay` in `red/session/journal/set_aside.blood`), replays the journal, writes a new snapshot and removes the marker. If the replay fails, base and journal go into an archive (`set_aside`), and the user gets the text of the base. The journal is a file of the port only. Rust red ignores the block.

**The problem.** Damage to one digit in the block of `latest.json` made `--resume` refuse to start, although `previous.json` and the journal still had everything. The commit below lets it go back to `previous.json` then. The rules it's meant to keep:

1. No text gets lost or overwritten that was on disk before. If going back could lose something, red refuses as before.
2. A block written by a newer red is never passed over.
3. Every error or crash at any step can be repeated, and ends in the same place.
4. Outside of such a replay, no snapshot passes over a damaged one.

Questions:

- Does each rule hold? Try damage to each field of the block, and to the field `generation` of the snapshot itself.
- Do all places that choose a snapshot agree: loading it, the marker, the archive, the rotation, opening the journal afterwards, choosing the best session for `--resume`, and deleting old ones (`old_sessions.blood`, `unlocked_sessions.blood`)? Could a session with unsaved work now look clean and be deleted?
- Can the journal have been trimmed so far that it no longer reaches back to `previous.json`, and is that noticed?
- What happens if Rust red has used the session in between, or if a second editor looks at the session while it's being resumed?
- Do the tests in `damaged_checkpoint_tests.blood` prove what their names say?

A small test that shows a finding helps. Use only temporary folders for it, and run single test files, not all tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say which ones you only read in the code. If there are none, say so. Leave out matters of taste, and don't change any files.

## The commit

```diff
diff --git a/red/session/generation.blood b/red/session/generation.blood
index f3f7dd7d..6569e4e3 100644
--- a/red/session/generation.blood
+++ b/red/session/generation.blood
@@ -181,7 +181,37 @@ priv fn select(
     access: Access,
     directory: SnapshotWriteDirectory
 ) -> Option<Generation> needs { std.sys.Fs, std.os.Libc } fails { Error } {
-    select_generation(access) { name => try read_generation(directory, name, access) }?
+    let found = select_generation(access) { name => try read_generation(directory, name, access) }?
+    if access == .Recover && found is .Some(latest) && latest.is_latest && has_damaged_checkpoint(latest.snapshot) {
+        if (try earlier_base(directory, latest.snapshot)) is .Ok(.Some(earlier)) {
+            return .Some(Generation { snapshot: earlier.clone(), is_latest: false })
+        }
+    }
+    found
+}
+
+priv fn has_damaged_checkpoint(snapshot: SessionSnapshot) -> bool {
+    (try checked_checkpoint(snapshot)) is .Err(.Journal(_))
+}
+
+/// The snapshot before a `damaged` one that no longer says where its journal goes on. Only if the journal has everything
+/// since then, because otherwise the damaged snapshot can have the only copy of a text.
+priv fn earlier_base(
+    directory: SnapshotWriteDirectory,
+    damaged: SessionSnapshot
+) -> Option<SessionSnapshot> needs { std.sys.Fs, std.os.Libc } fails { Error } {
+    let earlier = read_generation(directory, PREVIOUS, .Rotate)?
+    let .Some(saved) = checked_checkpoint(earlier)? else { return .None }
+    if read_marker(directory)? is .Some(marker) && marker.generation == earlier.generation {
+        // A replay has started from here, when the journal was complete. By now it can be in the archive.
+        let _ = replay_base(directory, marker)?
+        return .Some(move earlier)
+    }
+    let file = private_file(directory, JOURNAL_NAME)?
+    defer std.sys.Fs.close_quiet(move file)
+    let (end, _) = scan_journal(file, saved)?
+    if damaged.journal is .Some(block) && block.position.sequence > end.position.sequence { return .None }
+    .Some(move earlier)
 }
 
 priv fn read_generation(
diff --git a/red/session/journal/damaged_checkpoint_tests.blood b/red/session/journal/damaged_checkpoint_tests.blood
new file mode 100644
index 00000000..a0406bc6
--- /dev/null
+++ b/red/session/journal/damaged_checkpoint_tests.blood
@@ -0,0 +1,175 @@
+// A latest.json that no longer says where its journal goes on.
+namespace red.session
+
+/// Two snapshots and a journal that leads on from the first. The second one covers `covered` actions of `actions`.
+priv fn two_snapshots(
+    claim: EditorClaim, covered: u64, actions: u64
+) needs { red.system.file_io.TestFiles, std.r#test.Asserts } fails { Error } {
+    let writer = start_test_journal(claim)?
+    defer JournalWriter.close(move writer)?
+    for i in 1..=actions { test_append(mut writer, claim, i)? }
+    let second = journal_snapshot(covered)
+    save_journal_snapshot(claim, mut second)?
+    assert second.generation == 2
+}
+
+/// Change the journal block of latest.json.
+priv fn change_latest(claim: EditorClaim, from: str, to: str) -> Vec<u8> needs { std.sys.Fs, std.r#test.Asserts } fails { std.sys.IoError, std.Malformed } {
+    let path = claim.store.latest_path()
+    let text = std.sys.Fs.read_text_os(path)?
+    let assert .Ok(at) = try text.find("\"$JOURNAL_FIELD\":")
+    let block = text[at..].clone().replace(from, to)
+    let changed = "${text[..at]}$block"
+    assert changed != text
+    std.sys.Fs.write_os(path, text_bytes(changed))?
+    text_bytes(changed)
+}
+
+priv fn damage_latest(claim: EditorClaim) -> Vec<u8> needs { std.sys.Fs, std.r#test.Asserts } fails { std.sys.IoError, std.Malformed } {
+    change_latest(claim, "\"generation\":2", "\"generation\":7")?
+}
+
+priv fn both_snapshots(claim: EditorClaim) -> (Vec<u8>, Vec<u8>) needs { std.sys.Fs } fails { std.sys.IoError } {
+    (std.sys.Fs.read_os(claim.store.latest_path())?, std.sys.Fs.read_os(claim.store.directory.join_str(PREVIOUS))?)
+}
+
+priv fn chosen(claim: EditorClaim) -> SessionSnapshot needs { std.sys.Fs, std.os.Libc } fails { Error } {
+    let .Some(found) = select(.Recover, claim.directory)? else { fail .Invalid("no snapshot") }
+    move found.snapshot
+}
+
+test "after damage in its journal block, the previous snapshot and the journal bring everything back" {
+    provide { red.system.file_io.TestFiles } {
+        // The journal can also end where the previous snapshot stands.
+        for (covered, actions) in [(1u64, 3u64), (0, 0)] {
+            let dir = session_temp()?
+            defer std.r#test.TempDir.close_quiet(move dir)
+            let claim = journal_claim(dir.path())?
+            defer EditorClaim.release(move claim)?
+            two_snapshots(claim, covered, actions)?
+            let _ = damage_latest(claim)?
+
+            let base = chosen(claim)?
+            assert base.generation == 1
+            let marker = test_marker(claim, base)?
+            let end = read_test_actions(claim, marker)?
+            assert end.position.sequence == actions
+
+            let replayed = journal_snapshot(actions)
+            save_journal_snapshot(claim, mut replayed)?
+            finish_replay(claim, marker, end, replayed.generation, { _ => () })?
+            let latest = chosen(claim)?
+            assert latest.generation == replayed.generation && test_binding(latest).position.sequence == actions
+            // The previous one is still the one that the replay started from.
+            assert read_generation(claim.directory, PREVIOUS, .Recover)?.generation == 1
+            let writer = JournalWriter.open(claim, test_binding(latest), { _ => () })?
+            JournalWriter.close(move writer)?
+        }
+    }
+}
+
+test "without a complete way back, a damaged journal block still stops everything" {
+    provide { red.system.file_io.TestFiles } {
+        for case in ["no previous", "previous of Rust red", "no journal", "damaged journal", "too short a journal"] {
+            let dir = session_temp()?
+            defer std.r#test.TempDir.close_quiet(move dir)
+            let claim = journal_claim(dir.path())?
+            defer EditorClaim.release(move claim)?
+            two_snapshots(claim, 1, 3)?
+            let _ = damage_latest(claim)?
+            let previous = claim.store.directory.join_str(PREVIOUS)
+            let journal = claim.store.directory.join_str(JOURNAL_NAME)
+            match case {
+                "no previous" => std.sys.Fs.remove_os(previous)?,
+                "previous of Rust red" => {
+                    let theirs = folder_snapshot("older text")
+                    theirs.generation = 1
+                    std.sys.Fs.write_os(previous, encode_snapshot(theirs)?)?
+                },
+                "no journal" => std.sys.Fs.remove_os(journal)?,
+                "damaged journal" => patch_journal(claim, b"\xff", FRAME_BYTES + FRAME_HEADER_BYTES)?,
+                _ => { let _ = change_latest(claim, "\"sequence\":1", "\"sequence\":4")? },
+            }
+            let before = std.sys.Fs.read_os(claim.store.latest_path())?
+            let latest = chosen(claim)?
+            assert latest.generation == 2
+            assert (try begin_replay(claim, latest, { _ => () })) is .Err(.Journal(_))
+            let next = journal_snapshot(3)
+            assert (try save_journal_snapshot(claim, mut next)).is_err()
+            assert std.sys.Fs.read_os(claim.store.latest_path())? == before
+        }
+    }
+}
+
+test "nobody goes back behind the journal block of a newer red" {
+    provide { red.system.file_io.TestFiles } {
+        let dir = session_temp()?
+        defer std.r#test.TempDir.close_quiet(move dir)
+        let claim = journal_claim(dir.path())?
+        defer EditorClaim.release(move claim)?
+        two_snapshots(claim, 1, 3)?
+        let _ = change_latest(claim, "\"version\":$JOURNAL_VERSION", "\"version\":${JOURNAL_VERSION + 1}")?
+        let before = both_snapshots(claim)?
+        let latest = chosen(claim)?
+        assert latest.generation == 2
+        assert (try begin_replay(claim, latest, { _ => () })) is .Err(.Unsupported(_))
+        let next = journal_snapshot(3)
+        assert (try save_journal_snapshot(claim, mut next)) is .Err(.Unsupported(_))
+        assert both_snapshots(claim)? == before
+    }
+}
+
+test "without a replay, no snapshot passes over a damaged journal block" {
+    provide { red.system.file_io.TestFiles } {
+        let dir = session_temp()?
+        defer std.r#test.TempDir.close_quiet(move dir)
+        let claim = journal_claim(dir.path())?
+        defer EditorClaim.release(move claim)?
+        two_snapshots(claim, 1, 3)?
+        let _ = damage_latest(claim)?
+        let before = both_snapshots(claim)?
+        let next = journal_snapshot(3)
+        assert (try save_journal_snapshot(claim, mut next)) is .Err(.Journal(_))
+        // And one that doesn't have everything from the journal doesn't pass over it during the replay either.
+        let _ = test_marker(claim, chosen(claim)?)?
+        let short = journal_snapshot(2)
+        assert (try save_journal_snapshot(claim, mut short)) is .Err(.Journal(_))
+        assert both_snapshots(claim)? == before
+    }
+}
+
+/// The replay itself failed, so the user gets the text of previous.json.
+priv fn set_damaged_aside(claim: EditorClaim, mut stop: JournalStop) needs { red.system.file_io.TestFiles, std.r#test.Asserts } fails { Error } {
+    two_snapshots(claim, 1, 3)?
+    let _ = damage_latest(claim) catch {
+        std.sys.IoError { kind, path } => fail .Io(std.sys.io(kind, path)), std.Malformed { .. } => fail .Invalid("damaged test file")
+    }
+    let marker = test_marker(claim, chosen(claim)?)?
+    let config = claim.store.directory.join_str("config")
+    let result = try set_aside(claim, config, marker, { _ => interrupt_journal(mut stop) })
+    check_interruption(stop, result.is_err())
+}
+
+priv fn check_damaged_aside(claim: EditorClaim) needs { red.system.file_io.TestFiles, std.r#test.Asserts } fails { Error } {
+    let damaged = std.sys.Fs.read_os(claim.store.latest_path()) catch { io => fail .Io(io) }
+    let .SetAside(marker) = begin_replay(claim, chosen(claim)?, { _ => () })? else { fail .Journal("expected the marker") }
+    let failed = set_aside(claim, claim.store.directory.join_str("config"), marker, { _ => () })?
+    assert failed.snapshot.generation == 1
+    let newer = std.sys.Fs.read_os(failed.archive.join_str(ARCHIVED_NEWER)) catch { io => fail .Io(io) }
+    assert newer == damaged
+
+    let fresh = journal_snapshot(0)
+    let checkpoint: JournalCheckpoint = test_binding(fresh).to_owned()
+    checkpoint.position.stream = JournalStream { high: 3, low: 4, base_generation: 0 }
+    fresh.journal = .Some(move checkpoint)
+    save_journal_snapshot(claim, mut fresh)?
+    finish_set_aside(claim, failed.marker, fresh.generation, { _ => () })?
+    assert chosen(claim)?.generation == fresh.generation
+}
+
+test "if the replay from the previous snapshot fails, the damaged one is in the archive too" {
+    provide { red.system.file_io.TestFiles, std.r#test.TrapChild } {
+        sweep_journal_steps({ claim, stop => try set_damaged_aside(claim, mut stop) },
+            { claim => try check_damaged_aside(claim) })?
+    }
+}
diff --git a/red/session/journal/record.blood b/red/session/journal/record.blood
index 2fe4b43a..15bed30d 100644
--- a/red/session/journal/record.blood
+++ b/red/session/journal/record.blood
@@ -213,7 +213,8 @@ pub fn PendingAction.clear(mut action: PendingAction) { action.payload.clear() }
 priv fn checked_checkpoint(
     snapshot: SessionSnapshot
 ) -> Option<view JournalCheckpoint> from { snapshot } fails { Error } {
-    if snapshot.legacy_extensions.contains(JOURNAL_FIELD) { fail .Journal("opaque journal key") }
+    // Only a newer red writes one that this red can't read, so nobody may go back behind it.
+    if snapshot.legacy_extensions.contains(JOURNAL_FIELD) { fail .Unsupported("the session's journal has an unknown format") }
     let .Some(binding) = snapshot.journal else { return .None }
     let base = binding.position.stream.base_generation
     if snapshot.version != SESSION_SCHEMA_VERSION || binding.version != JOURNAL_VERSION ||
diff --git a/red/session/journal/set_aside.blood b/red/session/journal/set_aside.blood
index a9d29ee4..b6a3d17c 100644
--- a/red/session/journal/set_aside.blood
+++ b/red/session/journal/set_aside.blood
@@ -8,6 +8,8 @@ priv const FAILED_JOURNALS: str = "failed-journals"
 priv const ARCHIVED_BASE: str = "base.json"
 /// Only next to a base from Rust red: the snapshot before it, which can be the port's own one that the journal belongs to.
 priv const ARCHIVED_OLDER: str = "older.json"
+/// Only next to a base from previous.json: the newer snapshot, whose journal block is damaged. Its texts can still be good.
+priv const ARCHIVED_NEWER: str = "newer.json"
 /// Fixed metadata and a single archive leaf. Never read an unbounded marker.
 priv const MAX_MARKER_BYTES: u64 = 4096
 
@@ -64,6 +66,7 @@ pub fn begin_replay(
         let superseded = snapshot.generation > saved.generation || (snapshot.generation == saved.generation &&
             (try replay_base(directory, saved)) is .Err(.Journal(_)))
         if !superseded { return .SetAside(saved.clone()) }
+        let _ = checked_checkpoint(snapshot)?
         // The marked replay or fallback was drawn and saved, or Rust red went on with the session. Going back to the
         // marked snapshot would lose what came after it.
         clear_marker(claim, saved, observe)?
@@ -75,13 +78,13 @@ pub fn begin_replay(
     }
     let .Some(saved) = binding else {
         // Rust red went on with a session of the port. It leaves the journal alone, and its snapshot is newer.
-        let marker = make_marker(directory, snapshot, .None)?
+        let (marker, _) = make_marker(directory, snapshot, .None)?
         errdefer { let _ = try clear_marker(claim, marker, observe) }
         publish_marker(claim, marker, false, observe)?
         verify_lock(directory, SNAPSHOT_LOCK, lock)?
         return .SetAside(move marker)
     }
-    let marker = make_marker(directory, snapshot, .Some(saved.position))?
+    let (marker, is_latest) = make_marker(directory, snapshot, .Some(saved.position))?
     let file = private_file(directory, JOURNAL_NAME)?
     defer std.sys.Fs.close_quiet(move file)
     let before = session_metadata(file)?
@@ -89,7 +92,8 @@ pub fn begin_replay(
     let scan = try scan_journal(file, saved)
     check_private_entry(directory, JOURNAL_NAME, before)?
     if scan is .Err(error) && !(error is .Journal(_)) { fail error.clone() }
-    if scan is .Ok(result) && result.0.position == saved.position &&
+    // Without a marker, the next snapshot wouldn't pass over a damaged latest.json.
+    if is_latest && scan is .Ok(result) && result.0.position == saved.position &&
         !saved.buffers.any({ b => b.active_history.is_some() || b.active_insert_end.is_some() }) {
         return .SnapshotOnly
     }
@@ -304,11 +308,12 @@ priv fn valid_digest(digest: str) -> bool {
     true
 }
 
+/// Also says whether the base is latest.json.
 priv fn make_marker(
     directory: SnapshotWriteDirectory,
     snapshot: SessionSnapshot,
     position: Option<JournalPosition>
-) -> ReplayMarker needs { std.sys.Fs, std.os.Libc } fails { Error } {
+) -> (ReplayMarker, bool) needs { std.sys.Fs, std.os.Libc } fails { Error } {
     let .Some(base) = select(.Recover, directory)? else { fail .Journal("missing snapshot") }
     let name = if base.is_latest { LATEST } else { PREVIOUS }
     let st = sync_slot(directory, name)?
@@ -316,11 +321,12 @@ priv fn make_marker(
     if encode_snapshot(decode_snapshot(bytes)?)? != encode_snapshot(snapshot)? {
         fail .Journal("snapshot changed before replay")
     }
-    ReplayMarker {
+    let marker = ReplayMarker {
         version: JOURNAL_VERSION, generation: snapshot.generation, position,
         base_sha256: std.enc.hex_str(std.crypto.sha256(bytes)), archive_leaf: journal_temp_name("failed"),
         archived_journal_sha256: .None
     }
+    (move marker, base.is_latest)
 }
 
 priv fn publish_marker(
@@ -386,8 +392,9 @@ priv fn archive_pair(
     let st = session_metadata(source)?
     if marker.position is .Some(position) { reject_foreign_anchor(source, st.len, position)? }
     if entry_metadata(parent, marker.archive_leaf)?.is_none() {
-        let older: Option<Vec<u8>> = if marker.position.is_none() { replaced_snapshot(claim.directory)? } else { .None }
-        stage_archive(root, parent, marker.archive_leaf, base, source, older, observe)?
+        let (name, other) = if marker.position.is_none() { (ARCHIVED_OLDER, replaced_snapshot(claim.directory)?) }
+            else { (ARCHIVED_NEWER, damaged_snapshot(claim.directory)?) }
+        stage_archive(root, parent, marker.archive_leaf, base, source, name, other, observe)?
     }
     let archive = archive_directory(parent, marker.archive_leaf, false)?
     defer close_directory(move archive)
@@ -469,13 +476,24 @@ priv fn replaced_snapshot(
     .Some((move bytes)?)
 }
 
+/// A latest.json that the replay didn't start from, because its journal block is damaged. The next snapshot overwrites it.
+priv fn damaged_snapshot(
+    directory: SnapshotWriteDirectory
+) -> Option<Vec<u8>> needs { std.sys.Fs, std.os.Libc } fails { Error } {
+    let stamp = entry_stamp(directory, LATEST)?
+    if stamp.is_none() { return .None }
+    let bytes = stamped_snapshot_bytes(directory, LATEST, stamp) catch { Error.Invalid(_) => return .None, _ => ? }
+    if (try decode_snapshot(bytes)) is .Ok(snapshot) && has_damaged_checkpoint(snapshot) { .Some(move bytes) } else { .None }
+}
+
 priv fn stage_archive(
     root: SnapshotWriteDirectory,
     parent: SnapshotWriteDirectory,
     leaf: str,
     base: [u8],
     source: std.os.Fd,
-    older: Option<Vec<u8>>,
+    other_name: str,
+    other: Option<Vec<u8>>,
     observe: Step -> ()
 ) needs { std.sys.Fs, std.os.Libc, red.system.file_io.RenameSys } fails { Error } {
     if !std.sys.Fs.allow_native_child_mutations(root.directory) ||
@@ -492,7 +510,7 @@ priv fn stage_archive(
     observe(.Created)
     let original = stage_archive_file(staged, ARCHIVED_BASE, base, source, mut created, observe)?
     let copy = stage_archive_file(staged, JOURNAL_NAME, base, source, mut created, observe)?
-    if older is .Some(bytes) { let _ = stage_archive_file(staged, ARCHIVED_OLDER, bytes, source, mut created, observe)? }
+    if other is .Some(bytes) { let _ = stage_archive_file(staged, other_name, bytes, source, mut created, observe)? }
     sync_directory(staged)?
     observe(.SyncedDirectory)
     check_private_entry(staged, ARCHIVED_BASE, original)?
@@ -541,7 +559,9 @@ priv fn discard_staging(
     if entry_metadata(root, name)? != .Some(session_metadata(staged.directory)?) { return }
     if created.len() > 0 { remove_if_exists(staged, ARCHIVED_BASE, created[0])? }
     if created.len() > 1 { remove_if_exists(staged, JOURNAL_NAME, created[1])? }
-    if created.len() > 2 { remove_if_exists(staged, ARCHIVED_OLDER, created[2])? }
+    if created.len() > 2 {
+        for other in [ARCHIVED_OLDER, ARCHIVED_NEWER] { remove_if_exists(staged, other, created[2])? }
+    }
     let dir = std.os.DirFd.from_raw(root.directory.borrow().raw_fd())
     defer { let _ = std.os.DirFd.into_raw(move dir) }
     dir.unlink_at_bytes(name, std.os.AT_REMOVEDIR) catch {
diff --git a/red/session/write_directory.blood b/red/session/write_directory.blood
index 4bdec9c8..cc5f7b3b 100644
--- a/red/session/write_directory.blood
+++ b/red/session/write_directory.blood
@@ -297,7 +297,11 @@ priv fn prepare_rotation(
     let latest = entry_stamp(directory, LATEST)?
     let previous = entry_stamp(directory, PREVIOUS)?
     let marker = entry_stamp(directory, REPLAY_MARKER)?
-    let current = rotation_slot(directory, LATEST, latest, read, .Stamp)?
+    let current = rotation_slot(directory, LATEST, latest, read, .Stamp) catch {
+        // After a replay from previous.json, see `select`. The marker names that file, or the archive has both.
+        Error.Journal(_) if marker.is_some() => .None,
+        _ => ?
+    }
     let prior = rotation_slot(directory, PREVIOUS, previous, read, .Stamp)?
     let backup: Option<Vec<u8>> = if current.is_some() {
         .Some(stamped_snapshot_bytes(directory, LATEST, latest)?)
```
