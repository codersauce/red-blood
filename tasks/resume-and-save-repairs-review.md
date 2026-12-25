model: ada
effort: high
kind: review

# Second review: the repairs to `--resume` and to saving

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness. You reviewed the first version of these changes. The commit below repairs what you found. The code handles people's unsaved text, so a mistake could lose some of it.

**Sources.** Work only from this folder, the Rust code of red and vimlet if you can reach it, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

Repaired:

1. A failed write damaged the file, and the recovered text equals the saved one. `Buffer.keep_unsaved` (`red/text/buffer/disk.blood`) now drops the saved text as the baseline, so the buffer stays unsaved, isn't loaded again, and a plain `:w` asks.
2. A failed Save As with a formatter gives the buffer its old name back, also if the current folder is gone (`finish_save` in `red/editor/save/write.blood`).
3. Save As with a formatter refuses the file name of a plugin's scratch buffer (`scratch_buffer_at` in `red/editor/save/format.blood`).
4. "Saved unformatted" only appears if the server couldn't format (`no_formatter` in `red/editor/state/editor.blood`).

Left on purpose, because Rust red does the same: an automatic reload clears the notice of a failed save, and a file holding a single line break that appeared after the crash counts as the buffer's own. "Overwrite" gets its check under the lock with the next update of the Rust version.

Questions:

- Does each repair work in all the cases of your finding, and does it break something else? For the first one, look at undo and redo after `--resume`, the journal and the next snapshot, a second crash, `:e!`, `:w!`, `:wa`, and quitting.
- Can `keep_unsaved` hit a buffer that nobody damaged, for example after edits from the journal that led back to the saved text, and what does the user see then?
- Can an old name come back although the file was written, or although the user has renamed the buffer since?

A small test that shows a finding helps. Use only temporary folders for it, and run single test files, not all tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say which ones you only read in the code. If there are none, say so. Leave out matters of taste, and don't change any files.

## The repairs

```diff
diff --git a/red/editor/language_servers/documents.blood b/red/editor/language_servers/documents.blood
index 23d0be49..a062e86f 100644
--- a/red/editor/language_servers/documents.blood
+++ b/red/editor/language_servers/documents.blood
@@ -332,7 +332,10 @@ priv fn change_name<R>(
     .Some(change(mut names[index]))
 }
 
-priv fn server_error(error: red.lsp.LspError) -> Error { Error { message: error.message(), from_server: true } }
+priv fn server_error(error: red.lsp.LspError) -> Error {
+    let no_formatter = error is .ProtocolError(_) | .RequestTimeout(_)
+    Error { message: error.message(), from_server: true, no_formatter }
+}
 
 priv fn report_server_failure(mut notifications: Notifications, error: red.lsp.LspError, now: u64) {
     report_server_error(mut notifications, error.message(), now)
diff --git a/red/editor/language_servers/edits.blood b/red/editor/language_servers/edits.blood
index 559c147c..17924f19 100644
--- a/red/editor/language_servers/edits.blood
+++ b/red/editor/language_servers/edits.blood
@@ -48,13 +48,13 @@ priv fn execute_server_edit_action(
             let save = PendingLspFormatSave {
                 save_as: save_as.clone(), previous_file: previous_file.clone(), retry_invalid_edits: false
             }
-            complete_lsp_format_save(mut editor, buffer_id, uri, save, warning.clone(), services, mut step)?
+            complete_lsp_format_save(mut editor, buffer_id, uri, save, warning.clone(), services, mut step)
         },
         .RetryLspFormatSave { buffer_id, uri, save_as, previous_file } => {
             let save = PendingLspFormatSave {
                 save_as: save_as.clone(), previous_file: previous_file.clone(), retry_invalid_edits: false
             }
-            retry_lsp_format_save(mut editor, buffer_id, uri, move save, services, mut step)?
+            retry_lsp_format_save(mut editor, buffer_id, uri, move save, services, mut step)
         },
         .RestoreLspFormatSave { buffer_id, uri, previous_file, warning } => {
             restore_lsp_format_save_identity(mut editor, buffer_id, uri, previous_file)
@@ -198,7 +198,7 @@ priv fn apply_server_edit(
     }
     send_held_answers(mut editor, services.now.monotonic)
     if edit.save_after_uri is .Some(uri) {
-        save_after_edit(mut editor, uri, edit.save, services, mut step)?
+        save_after_edit(mut editor, uri, edit.save, services, mut step)
     } else if opened > 0 && editor.notifications.last_error.is_none() {
         let message = "LSP edit opened $opened unsaved buffer${if opened == 1 { "" } else { "s" }}"
         set_legacy_message(mut editor.notifications, .Some(message), services.now.monotonic)
@@ -217,7 +217,7 @@ priv fn refuse_edit(
     if edit.response is .Some(request) {
         answer_server_edit(mut editor, request.view(), false, .Some(reason))?
     } else if edit.save_after_uri is .Some(uri) {
-        complete_failed_format_save(mut editor, uri, edit.save, reason, services, mut step)?
+        complete_failed_format_save(mut editor, uri, edit.save, reason, services, mut step)
     }
 }
 
@@ -227,9 +227,9 @@ priv fn save_after_edit(
     save: PendingLspFormatSave,
     services: Services,
     mut step: ActionStep
-) needs { ActionServices } fails { Error } {
+) needs { ActionServices } {
     if document_with_uri(editor.documents, mut editor.servers, uri) is .Some(id) {
-        complete_lsp_format_save(mut editor, id, uri, save, .None, services, mut step)?
+        complete_lsp_format_save(mut editor, id, uri, save, .None, services, mut step)
     } else {
         set_legacy_message(mut editor.notifications, .Some(LOST_FORMAT), services.now.monotonic)
     }
diff --git a/red/editor/save/format.blood b/red/editor/save/format.blood
index fef8338d..ffa61efe 100644
--- a/red/editor/save/format.blood
+++ b/red/editor/save/format.blood
@@ -74,6 +74,11 @@ priv fn request_format_on_save(
     let index = held_buffer_index(editor.documents, id)
     let previous_file = editor.documents.buffers[index].file.clone()
     if target is .Some(path) {
+        if scratch_buffer_at(editor.documents, path)? is .Some(taken) {
+            let message = "Save As cancelled; destination is already open in another buffer: $taken"
+            set_legacy_message(mut editor.notifications, .Some(move message), services.now.monotonic)
+            return .Cancelled
+        }
         let previous_uri = save_uri(previous_file)?
         let expanded = red.system.utils.expand_user_path(path) catch {
             red.system.utils.PathError { message } => fail Error { message: move message }
@@ -106,6 +111,20 @@ priv fn request_format_on_save(
     }
 }
 
+/// A scratch buffer can have a file name too, and the servers know it by that.
+priv fn scratch_buffer_at(
+    documents: Documents,
+    path: str
+) -> Option<str> needs { std.sys.Env, std.sys.Fs } fails { Error } {
+    let destination = document_path(path)?
+    for buffer in documents.buffers {
+        if !is_scratch_document(documents, buffer.id()) { continue }
+        let .Some(file) = buffer.file else { continue }
+        if (try document_path(file)) is .Ok(taken) && taken == destination { return .Some(destination.to_str_lossy()) }
+    }
+    .None
+}
+
 priv fn borrowed<T>(value: Option<T>) -> Option<view T> from { value } {
     match value { .Some(held) => .Some(held), .None => .None }
 }
@@ -270,7 +289,7 @@ priv fn complete_lsp_format_save(
     move warning: Option<str>,
     services: Services,
     mut step: ActionStep
-) needs { ActionServices } fails { Error } {
+) needs { ActionServices } {
     let .Some(index) = server_document_index(editor.documents, mut editor.servers, id, uri) else {
         return cancel_missing_format_save(mut editor, id, services.now)
     }
@@ -278,7 +297,7 @@ priv fn complete_lsp_format_save(
     if result is .Ok(_) { journal_document_event(mut editor.documents, index, .Save) }
     let original = SaveIdentity { uri_to_sync: .Some(uri.clone()), rollback_file: save.previous_file.clone() }
     let plan = SavePlan { warning: move warning, using_lsp: save.save_as.is_some() }
-    finish_save(mut editor, id, move result, .Some(move original), move plan, services, mut step)?
+    finish_save(mut editor, id, move result, .Some(move original), move plan, services, mut step)
 }
 
 priv fn cancel_missing_format_save(
@@ -298,7 +317,7 @@ priv fn retry_lsp_format_save(
     move save: PendingLspFormatSave,
     services: Services,
     mut step: ActionStep
-) needs { ActionServices } fails { Error } {
+) needs { ActionServices } {
     let .Some(index) = server_document_index(editor.documents, mut editor.servers, id, uri) else {
         return cancel_missing_format_save(mut editor, id, services.now)
     }
@@ -312,7 +331,7 @@ priv fn retry_lsp_format_save(
         .Ok(.None) => "format-on-save unavailable; saved unformatted after a stale formatting response",
         .Err(error) => format_fallback(error.message()),
     }
-    complete_lsp_format_save(mut editor, id, uri, save, .Some(move warning), services, mut step)?
+    complete_lsp_format_save(mut editor, id, uri, save, .Some(move warning), services, mut step)
 }
 
 /// Gives the document its old name back, also at the servers. The caller has already said why.
@@ -336,10 +355,10 @@ priv fn complete_failed_format_save(
     reason: str,
     services: Services,
     mut step: ActionStep
-) needs { ActionServices } fails { Error } {
+) needs { ActionServices } {
     let .Some(id) = document_with_uri(editor.documents, mut editor.servers, uri) else { return }
     let warning = format_fallback(reason)
-    complete_lsp_format_save(mut editor, id, uri, save, .Some(move warning), services, mut step)?
+    complete_lsp_format_save(mut editor, id, uri, save, .Some(move warning), services, mut step)
 }
 
 priv fn document_with_uri(
diff --git a/red/editor/save/format_tests.blood b/red/editor/save/format_tests.blood
index 515d8f39..ef80b9cd 100644
--- a/red/editor/save/format_tests.blood
+++ b/red/editor/save/format_tests.blood
@@ -215,6 +215,29 @@ test "a formatter never changes or writes another buffer with the same file" {
     }
 }
 
+test "save as with a formatter leaves the file of a scratch buffer alone" {
+    provide { LateHost } {
+        provide { LateRoom } {
+            let dir = save_test_directory()?
+            defer std.r#test.TempDir.close_quiet(move dir)
+            let script = Mutex.new(StandIns {})
+            defer { let _ = Mutex.into_inner(move script) }
+            let stage = same_file_twice(dir.path(), script)?
+            stage.editor.settings.config.formatting.on_save = true
+            let taken = "${dir.path()}/scratch.zz"
+            let scratch = red.text.buffer.Buffer.new(stage.services.buffer_ids, .Some(taken.clone()), "note\n")
+            let _ = stage.editor.documents.scratch_buffers.insert(scratch.id(), ScratchBufferCommands { submit: .None, cancel: .None })
+            push_buffer(mut stage.editor.documents, move scratch)
+            let id = current_buffer(stage.editor.documents).id()
+            let name = current_buffer(stage.editor.documents).file.clone()
+            let asked = request_format_on_save(mut stage.editor, id, .Some(taken), stage.services)?
+            assert asked is .Cancelled
+            assert current_buffer(stage.editor.documents).file == name
+            assert stage.editor.notifications.last_error is .Some(message) && message.starts_with("Save As cancelled")
+        }
+    }
+}
+
 test "a save still waits while red has its answer but hasn't looked at it" {
     provide { LateHost } {
         provide { LateRoom } {
diff --git a/red/editor/save/write.blood b/red/editor/save/write.blood
index ba9bbfcb..ee1204bd 100644
--- a/red/editor/save/write.blood
+++ b/red/editor/save/write.blood
@@ -71,7 +71,7 @@ priv fn save_action(
         return false
     }
     let .Ok(.Some((result, plan))) = move written else { return false }
-    finish_save(mut editor, id, move result, move original, move plan, services, mut step)?
+    finish_save(mut editor, id, move result, move original, move plan, services, mut step)
     true
 }
 
@@ -205,15 +205,19 @@ priv fn finish_save(
     move plan: SavePlan,
     services: Services,
     mut step: ActionStep
-) needs { ActionServices } fails { Error } {
+) needs { ActionServices } {
     let now = services.now
     let index = held_buffer_index(editor.documents, id)
     let message = match move result {
         .Ok(message) => move message,
         .Err(error) => {
-            if plan.using_lsp && original is .Some(identity)
-                && save_uri(editor.documents.buffers[index].file)? is .Some(uri) {
-                restore_lsp_format_save_identity(mut editor, id, uri, identity.rollback_file)
+            if plan.using_lsp && original is .Some(identity) {
+                // Without the current folder, a relative name has no URI any more. The old name comes back anyway.
+                match (try learn_uri(mut editor.servers, editor.documents.buffers[index])) {
+                    .Ok(.Some(uri)) => restore_lsp_format_save_identity(mut editor, id, uri, identity.rollback_file),
+                    .Ok(.None) => (),
+                    .Err(_) => editor.documents.buffers[index].file = identity.rollback_file.clone(),
+                }
             }
             report_save_failure(mut editor.notifications, editor.documents.buffers[index], move error.message, now)
             finish_deferred_quit(
@@ -237,7 +241,7 @@ priv fn finish_save(
     if original is .Some(identity)
         && (try sync_server_identity(mut editor, identity.uri_to_sync, index)) is .Err(error) {
         // The file is written, so a language server that failed is only worth a note.
-        if plan.using_lsp {
+        if plan.using_lsp && error.no_formatter {
             set_legacy_message(mut editor.notifications, .Some(format_fallback(error.message)), now.monotonic)
         } else { report_server_error(mut editor.notifications, error.message, now.monotonic) }
     }
diff --git a/red/editor/save/write_tests.blood b/red/editor/save/write_tests.blood
index f877a04c..3f76296e 100644
--- a/red/editor/save/write_tests.blood
+++ b/red/editor/save/write_tests.blood
@@ -501,7 +501,7 @@ priv fn complete_test_writes(mut editor: Editor, services: Services) needs { Act
         editor.documents.buffers[i].set(0, "value\n")
         let assert .Some(uri) = learn_uri(mut editor.servers, editor.documents.buffers[i])?
         let step = begin_action(editor, .Files(.Save), false)
-        complete_lsp_format_save(mut editor, id, uri, save, .None, services, mut step)?
+        complete_lsp_format_save(mut editor, id, uri, save, .None, services, mut step)
     }
 }
 
diff --git a/red/editor/session/restore.blood b/red/editor/session/restore.blood
index 659439a0..ecec6ef9 100644
--- a/red/editor/session/restore.blood
+++ b/red/editor/session/restore.blood
@@ -421,6 +421,8 @@ priv fn note_files_changed_since(
         let .Ok(disk) = try red.session.read_current_session_disk_contents(std.path.OsPath.from_str(path)) else { continue }
         let .Some(change) = editor.documents.buffers[i].external_change_to(disk) else { continue }
         let _ = editor.documents.buffers[i].set_external_file_change(.Some(change))
+        // Unsaved although the text is the saved one: a save has damaged the file. Loading that would lose the text.
+        if saved.dirty && !editor.documents.buffers[i].is_dirty() { editor.documents.buffers[i].keep_unsaved() }
         let kept = editor.documents.buffers[i].is_dirty() || change == .Deleted
         if kept && !divergences.any({ difference => difference.path == path }) {
             let name = editor.documents.buffers[i].name()
diff --git a/red/editor/session/restore_tests.blood b/red/editor/session/restore_tests.blood
index 5dbfd592..528e0345 100644
--- a/red/editor/session/restore_tests.blood
+++ b/red/editor/session/restore_tests.blood
@@ -537,6 +537,33 @@ test "a_file_that_changed_after_a_crash_is_noticed_at_every_resume" {
     }
 }
 
+test "text_that_a_failed_save_took_from_the_disk_stays_unsaved" {
+    provide { ResumedFilesHost } {
+        let dir = restore_directory()?
+        defer std.r#test.TempDir.close_quiet(move dir)
+        let path = dir.join("a.txt")?
+        let snapshot = restore_recording("untouched")?
+        // The text is the saved one again, but a full disk has cut off the file.
+        snapshot.buffers = [restore_file(0, path, "first\nsecond\n")]
+        snapshot.buffers[0].dirty = true
+        std.sys.write_text(path, "first\n")?
+
+        for resume in 1u64..=2 {
+            let services = restore_test_services()
+            let editor = restore_test_editor(services, snapshot)?
+            let _ = editor.restore_session_snapshot(services, snapshot)?
+            snapshot_again(mut snapshot, editor, "first\n")
+            poll_editor(mut editor, mut services)?
+            assert editor.documents.buffers[0].contents() == "first\nsecond\n"
+            assert editor.documents.buffers[0].is_dirty()
+            // Later on there's no saved text to compare with, but a save still asks.
+            assert editor.documents.buffers[0].has_external_file_conflict() == (resume == 1)
+            assert (try editor.documents.buffers[0].write(.None, false)).is_err()
+            assert std.sys.Fs.read_text(path)? == "first\n"
+        }
+    }
+}
+
 test "a_pipe_in_place_of_a_file_does_not_stop_the_resume" {
     provide { ResumedFilesHost, std.sys.SystemProcess } {
         let dir = restore_directory()?
diff --git a/red/editor/state/editor.blood b/red/editor/state/editor.blood
index 12f59d71..bf250e9a 100644
--- a/red/editor/state/editor.blood
+++ b/red/editor/state/editor.blood
@@ -55,6 +55,8 @@ pub struct Error {
     pub message: str
     /// A command that fails because of a language server only leaves a message.
     pub from_server: bool = false
+    /// The server can't format now, so a save goes on without it.
+    pub no_formatter: bool = false
 }
 
 /// The last committed frame, including cell styles. No terminal is needed.
diff --git a/red/text/buffer/disk.blood b/red/text/buffer/disk.blood
index 48955792..ed639ec3 100644
--- a/red/text/buffer/disk.blood
+++ b/red/text/buffer/disk.blood
@@ -62,6 +62,18 @@ pub fn Buffer.external_change_to(buffer: Buffer, disk: Option<str>) -> Option<Ex
     disk_change(expected, .Some(std.bytes.of_str(text)))
 }
 
+/// The text equals the saved one, but the file doesn't hold it any more, for example because a full disk stopped
+/// a save halfway. The text stays unsaved until the next save, and that one asks before it overwrites the file.
+pub fn Buffer.keep_unsaved(mut buffer: Buffer) {
+    let saved = buffer.saved_content.take()
+    if saved is .Some(text) && buffer.backing_file.take() is .Some(backing) {
+        let contents: DiskContents = if backing.contents is .Saved { .Separate(text.clone()) } else { move backing.contents }
+        buffer.backing_file = .Some(BackingFileSnapshot { path: move backing.path, contents: move contents })
+    }
+    buffer.dirty = true
+    buffer.dirty_revision = buffer.revision
+}
+
 /// Updates conflict state without mutating the text, history, or saved baseline.
 pub fn Buffer.set_external_file_change(
     mut buffer: Buffer,
```
