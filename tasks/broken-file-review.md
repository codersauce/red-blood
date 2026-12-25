model: ada
effort: high
kind: review

# Third review: text stays unsaved after a save that broke its file

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness. The code handles people's unsaved text, so a mistake could lose some of it.

**Sources.** Work only from this folder, the Rust code of red and vimlet if you can reach it, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

A save can break a file if the disk is full and even putting the old bytes back fails. You found that `--resume` then marked the recovered text too late: the journal had already counted it as saved, and could reject later edits after a second crash. The commit below repairs that at the source. The failed save itself drops the saved text (`Buffer.keep_unsaved` in `red/text/buffer/disk.blood`) and puts the whole buffer into the journal as a reload (`journal_write` in `red/editor/save/write.blood`). Every snapshot and journal record after it then has no saved text and says "unsaved". The special case in `--resume` is gone.

Questions:

- Do the live buffer, the journal, its replay, the snapshots and `--resume` now agree on whether the text is unsaved, in each order of: the failed save, edits, undo back to the old text, a save that works, a snapshot, and one or two crashes?
- Can the journal get stuck or lose records because the disk is full while it writes the whole buffer?
- Does anything that needs the saved text misbehave without it: undo and redo, `:e!`, `:diffdisk`, Save As to another file, a formatter's pending save, edits by an agent, the check for changed files?
- A Save As can also break the other file, while the buffer's own file is whole. Is the state right then?

Your findings about Save As after a failed directory sync, about `:file` while a save waits, and about the persistent flag for a disk that can't be read are noted for later, so leave them out.

A small test that shows a finding helps. Use only temporary folders for it, and run single test files, not all tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say which ones you only read in the code. If there are none, say so. Leave out matters of taste, and don't change any files.

## The repair

```diff
diff --git a/red/editor/save/format.blood b/red/editor/save/format.blood
index ffa61efe..ac05afc4 100644
--- a/red/editor/save/format.blood
+++ b/red/editor/save/format.blood
@@ -294,7 +294,7 @@ priv fn complete_lsp_format_save(
         return cancel_missing_format_save(mut editor, id, services.now)
     }
     let result = try editor.documents.buffers[index].write(borrowed(save.save_as), false)
-    if result is .Ok(_) { journal_document_event(mut editor.documents, index, .Save) }
+    journal_write(mut editor.documents, index, result.is_ok())
     let original = SaveIdentity { uri_to_sync: .Some(uri.clone()), rollback_file: save.previous_file.clone() }
     let plan = SavePlan { warning: move warning, using_lsp: save.save_as.is_some() }
     finish_save(mut editor, id, move result, .Some(move original), move plan, services, mut step)
diff --git a/red/editor/save/write.blood b/red/editor/save/write.blood
index ee1204bd..162dd685 100644
--- a/red/editor/save/write.blood
+++ b/red/editor/save/write.blood
@@ -141,10 +141,19 @@ priv fn write_document(
     defer resume_insert_transaction(mut editor.documents.buffers[index], editor.screen, editor.input.mode, resume)
     let .Some(plan) = prepare_save(mut editor, id, target, force, services, mut step)? else { return .None }
     let result = try editor.documents.buffers[index].write(target, force)
-    if result is .Ok(_) { journal_document_event(mut editor.documents, index, .Save) }
+    journal_write(mut editor.documents, index, result.is_ok())
     .Some((move result, move plan))
 }
 
+/// After a save that broke the file, the journal needs the buffer without its saved text.
+priv fn journal_write(mut documents: Documents, index: u64, written: bool) {
+    if written {
+        journal_document_event(mut documents, index, .Save)
+    } else if documents.buffers[index].has_damaged_file() {
+        journal_document_event(mut documents, index, .Reload)
+    }
+}
+
 /// Exclude the target ID and scratch buffers. Use normalized_file_path and
 /// same_file_path. A bang never bypasses an open destination.
 priv fn check_save_destination(
diff --git a/red/editor/session/replay_journal_tests.blood b/red/editor/session/replay_journal_tests.blood
index bb7195ba..3477906a 100644
--- a/red/editor/session/replay_journal_tests.blood
+++ b/red/editor/session/replay_journal_tests.blood
@@ -389,3 +389,42 @@ test "session an image with no saved baseline retains its independent dirty mark
     assert doc.buffer.is_dirty() == buffer.is_dirty()
     assert doc.buffer.contents() == buffer.contents()
 }
+
+/// A full disk that also refuses to put the old bytes back.
+priv layer HalfWritten: std.sys.Fs needs { std.sys.Fs } {
+    fn write_at(fd: std.os.Fd, at: u64, bytes: [u8]) -> u64 fails { std.sys.IoError } {
+        let _ = std.sys.Fs.write_at(fd, at, bytes[..bytes.len() / 2])?
+        fail std.sys.io_of(std.os.ENOSPC, "")
+    }
+    ..
+}
+
+test "session a save that broke its file leaves the text unsaved after a replay" {
+    provide { std.sys.SystemFs, std.os.Libc, std.sys.Clock.Fixed, SeededRandom(103) } {
+        let dir = restore_directory()?
+        defer std.r#test.TempDir.close_quiet(move dir)
+        let path = dir.join("a.txt")?
+        let ids = red.text.buffer.BufferIds.new()
+        let (docs, base) = journal_base(ids)
+        std.sys.write_text(path, docs.buffers[0].contents())?
+        docs.buffers[0].file = .Some(path.clone())
+        docs.buffers[0].mark_saved()
+        journal_document_event(mut docs, 0, .Save)
+        let failed = provide { red.system.file_io.TestFiles, std.sys.Env.Empty, HalfWritten } {
+            try docs.buffers[0].write(.None, true)
+        }
+        assert failed.is_err() && docs.buffers[0].has_damaged_file()
+        journal_write(mut docs, 0, false)
+        // The next edit is in another file, so only the event above can say that this text is unsaved.
+        journal_insert(mut docs.buffers[1], 0, "x")
+        stage_test_changes(mut docs, 1)
+
+        let action = take_test_action(mut docs, test_journal_position())?
+        assert action.unsaved_work
+        let replay = begin_journal_replay(ids, mut base)?
+        apply_journal_action(mut replay, ids, move action)?
+        assert_live_journal(docs, replay)
+        finish_journal_replay(move replay, mut base)?
+        assert base.buffers[0].dirty && base.buffers[0].saved_contents.is_none()
+    }
+}
diff --git a/red/editor/session/restore.blood b/red/editor/session/restore.blood
index ecec6ef9..659439a0 100644
--- a/red/editor/session/restore.blood
+++ b/red/editor/session/restore.blood
@@ -421,8 +421,6 @@ priv fn note_files_changed_since(
         let .Ok(disk) = try red.session.read_current_session_disk_contents(std.path.OsPath.from_str(path)) else { continue }
         let .Some(change) = editor.documents.buffers[i].external_change_to(disk) else { continue }
         let _ = editor.documents.buffers[i].set_external_file_change(.Some(change))
-        // Unsaved although the text is the saved one: a save has damaged the file. Loading that would lose the text.
-        if saved.dirty && !editor.documents.buffers[i].is_dirty() { editor.documents.buffers[i].keep_unsaved() }
         let kept = editor.documents.buffers[i].is_dirty() || change == .Deleted
         if kept && !divergences.any({ difference => difference.path == path }) {
             let name = editor.documents.buffers[i].name()
diff --git a/red/editor/session/restore_tests.blood b/red/editor/session/restore_tests.blood
index 528e0345..36dfb87b 100644
--- a/red/editor/session/restore_tests.blood
+++ b/red/editor/session/restore_tests.blood
@@ -543,12 +543,13 @@ test "text_that_a_failed_save_took_from_the_disk_stays_unsaved" {
         defer std.r#test.TempDir.close_quiet(move dir)
         let path = dir.join("a.txt")?
         let snapshot = restore_recording("untouched")?
-        // The text is the saved one again, but a full disk has cut off the file.
+        // The text is the one from before again, but a full disk has cut off the file.
         snapshot.buffers = [restore_file(0, path, "first\nsecond\n")]
+        snapshot.buffers[0].saved_contents = .None
         snapshot.buffers[0].dirty = true
         std.sys.write_text(path, "first\n")?
 
-        for resume in 1u64..=2 {
+        for _ in 1u64..=2 {
             let services = restore_test_services()
             let editor = restore_test_editor(services, snapshot)?
             let _ = editor.restore_session_snapshot(services, snapshot)?
@@ -556,8 +557,6 @@ test "text_that_a_failed_save_took_from_the_disk_stays_unsaved" {
             poll_editor(mut editor, mut services)?
             assert editor.documents.buffers[0].contents() == "first\nsecond\n"
             assert editor.documents.buffers[0].is_dirty()
-            // Later on there's no saved text to compare with, but a save still asks.
-            assert editor.documents.buffers[0].has_external_file_conflict() == (resume == 1)
             assert (try editor.documents.buffers[0].write(.None, false)).is_err()
             assert std.sys.Fs.read_text(path)? == "first\n"
         }
diff --git a/red/text/buffer/disk.blood b/red/text/buffer/disk.blood
index ed639ec3..600e3f73 100644
--- a/red/text/buffer/disk.blood
+++ b/red/text/buffer/disk.blood
@@ -62,9 +62,12 @@ pub fn Buffer.external_change_to(buffer: Buffer, disk: Option<str>) -> Option<Ex
     disk_change(expected, .Some(std.bytes.of_str(text)))
 }
 
-/// The text equals the saved one, but the file doesn't hold it any more, for example because a full disk stopped
-/// a save halfway. The text stays unsaved until the next save, and that one asks before it overwrites the file.
-pub fn Buffer.keep_unsaved(mut buffer: Buffer) {
+/// Whether a save has broken a file, and no later one has worked.
+pub fn Buffer.has_damaged_file(buffer: Buffer) -> bool { buffer.damaged_file.is_some() }
+
+/// A save broke the file, so no text counts as the saved one until the next save works. Snapshots and the journal take
+/// it from here. After --resume, the text is still unsaved then, and a save asks before it overwrites the file.
+priv fn Buffer.keep_unsaved(mut buffer: Buffer) {
     let saved = buffer.saved_content.take()
     if saved is .Some(text) && buffer.backing_file.take() is .Some(backing) {
         let contents: DiskContents = if backing.contents is .Saved { .Separate(text.clone()) } else { move backing.contents }
@@ -162,7 +165,10 @@ pub fn Buffer.write(
     let repair = buffer.damaged_file is .Some(broken) && broken == path
     let damaged = false
     if (try write_buffer_contents(buffer, path, contents, force || repair, mut damaged)) is .Err(error) {
-        if damaged { buffer.damaged_file = .Some(path.clone()) }
+        if damaged {
+            buffer.damaged_file = .Some(path.clone())
+            buffer.keep_unsaved()
+        }
         if backing_file_at(buffer, path).is_some() {
             if (try buffer.detect_external_file_change()) is .Ok(change) {
                 let _ = buffer.set_external_file_change(change)
diff --git a/red/text/buffer/disk_full_tests.blood b/red/text/buffer/disk_full_tests.blood
index 3645e572..cb1f1fd8 100644
--- a/red/text/buffer/disk_full_tests.blood
+++ b/red/text/buffer/disk_full_tests.blood
@@ -153,6 +153,9 @@ test "a save that can't be undone says so and the next one repairs the file" {
                     replace_all(mut buffer, original)
                     buffer.refresh_dirty()
                     assert buffer.is_dirty()
+                    // Snapshots take these two, so it's still unsaved after a crash.
+                    assert buffer.saved_contents_snapshot().is_none()
+                    assert buffer.last_disk_text() == .Some(original)
                     replace_all(mut buffer, text)
                 }
                 let _ = save_with(mut buffer, .Never, .Nothing, false)?
```
