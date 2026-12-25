model: ada
effort: high
kind: review

# Review two small changes to saving and to `--resume`

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness. Both parts handle people's unsaved text, so a mistake could lose some of it.

**Sources.** Work only from this folder, the Rust code of red and vimlet if you can reach it, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

Both changes follow a newer Rust red than the pinned one, so the Rust code you can reach here is the older one. The matching newer lines are at the end.

1. **Files that changed after a crash** (`note_files_changed_since` in `red/editor/session/restore.blood`). After `--resume`, red compares each file on the disk with the text that its buffer was loaded with. If they differ, it marks the buffer, and `:w` asks before it overwrites the file. A buffer without unsaved text is loaded again by the usual check for open files.
2. **A save that fails before anything is written** (`red/editor/save/write.blood`), for example because the current folder was deleted or the name is `~bob/x`. The error used to reach the main loop or show a short message. Now it's reported like a failed write, with a notice that stays until a save succeeds, and a waiting `:wq` doesn't quit. If a language server fails after the file was written, that's only a note.

Questions:

- Can `--resume` lose or replace unsaved text now, or load a file again although its buffer has unsaved text? Go through a buffer with edits, one without, a new file that was never saved, a deleted file, one that can't be read, two buffers for one file, and text that isn't UTF-8.
- Can the order matter: the marking runs after the buffers are restored and before the journal's edits are replayed, or after? Check which one it is, and whether the marking stays right in either case.
- Can a file be marked as changed although nobody changed it, for example because of line endings, a missing newline at the end, or a byte order mark?
- After a failed `:w NAME`, `:wq NAME` and `:saveas NAME`: does the buffer keep its name, its unsaved mark, its undo steps and an open insert? Can a later `:w` then quit red, or can `:q` lose the text?
- Is there a way through `save_action` that returns without either a write, a message or a pending formatter?
- Does the notice go away when it should, and only then?

A small test that shows a finding helps. Use only temporary folders for it, and run single test files, not all tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say which ones you only read in the code. If there are none, say so. Leave out matters of taste, and don't change any files.

## The newer Rust lines for the first change

```rust
        }
        let mut divergent_buffers = HashSet::new();
        let mut duplicate_buffers = HashSet::new();
        for (index, saved) in snapshot.buffers.iter().enumerate() {
            let Some(path) = saved.path.as_deref() else {
                continue;
            };
            let id = self.buffer_manager[index].id();
            let diverged = divergences.iter().any(|divergence| divergence.path == path);
            // The watcher only reports what changes from now on. A later snapshot has the new
            // disk contents, so the text that the buffer was loaded with decides.
            let known_base = saved.saved_contents.is_some() || !saved.dirty;
            let buffer = &mut self.buffer_manager[index];
            let change = known_base
                // A pipe or a huge file in its place must not stop the start.
                .then(|| read_current_session_disk_contents(Path::new(path)).ok())
                .flatten()
                .and_then(|disk| buffer.external_change_to(disk.as_deref()));
            if let Some(change) = change {
                buffer.set_external_file_change(Some(change));
                // An unedited buffer is loaded again soon, as for any open file.
                let kept = buffer.is_dirty() || change == ExternalFileChange::Deleted;
                if kept && !diverged {
                    let name = buffer.name().to_string();
                    self.publish_external_file_notification(id, &name, change);
                }
            }
            if diverged {
                divergent_buffers.insert(id);
            }
            if self.buffer_manager[index].is_unnamed() {
                duplicate_buffers.insert(id);
            }
        }
        if !divergences.is_empty() {
            self.recovery_issue_buffers
                .insert("recovery-files".into(), divergent_buffers);
            let mut warning = format!(
                "Recovered unsaved state; {} file(s) changed on disk (see recovery report)",
                divergences.len()
            );
            if self
                .last_error
                .as_deref()
                .is_some_and(|message| message.contains("could not be persisted"))
            {
                warning.push_str("; agent transcript could not be persisted");
            }
            self.report_issue("recovery-files".into(), format!("{warning}. Compare the recovered buffers with disk, then save or discard them."));
        }
        let duplicate_file_count = duplicate_buffers.len();
```

## The newer Rust lines for the second change

```diff
diff --git a/src/editor/save.rs b/src/editor/save.rs
index b517a08c8..3842ad618 100644
--- a/src/editor/save.rs
+++ b/src/editor/save.rs
@@ -688,11 +688,11 @@ impl Editor {
             Some(save_as) => {
                 let file = expand_user_path(save_as)?.to_string_lossy().into_owned();
                 // A managed scratch buffer can still occupy an LSP document URI.
-                let target = Path::new(&file).absolutize()?;
+                let target = normalized_file_path(save_as)?;
                 if self.buffer_manager.iter().any(|b| {
                     self.scratch_buffers.contains_key(&b.id())
                         && b.file.as_deref().is_some_and(|path| {
-                            Path::new(path).absolutize().is_ok_and(|p| p == target)
+                            normalized_file_path(path).is_ok_and(|path| path == target)
                         })
                 }) {
                     self.set_legacy_message(Some(format!(
@@ -877,13 +877,18 @@ impl Editor {
 
         let index = self.buffer_manager.active_index();
         let original = if let Some(path) = target {
-            if !self.check_save_destination(path)? {
-                return Ok(false);
+            // The name can be one that Red can't resolve, or the current folder is gone.
+            let identity = self.check_save_destination(path).and_then(|free| {
+                Ok(free.then_some(SaveIdentity {
+                    rollback_file: self.current_buffer().file.clone(),
+                    uri_to_sync: self.current_buffer().uri()?,
+                }))
+            });
+            match identity {
+                Ok(Some(identity)) => Some(identity),
+                Ok(None) => return Ok(false),
+                Err(error) => return self.abandon_save(index, &error, buffer),
             }
-            Some(SaveIdentity {
-                rollback_file: self.current_buffer().file.clone(),
-                uri_to_sync: self.current_buffer().uri()?,
-            })
         } else {
             None
         };
@@ -892,9 +897,13 @@ impl Editor {
         let prepared = self.prepare_save(target, force, buffer, runtime).await;
         let plan = match prepared {
             Ok(Some(plan)) => plan,
-            other => {
+            Ok(None) => {
                 self.resume_insert_transaction(resume);
-                return other.map(|_| false);
+                return Ok(false);
+            }
+            Err(error) => {
+                self.resume_insert_transaction(resume);
+                return self.abandon_save(index, &error, buffer);
             }
         };
         let result = self.buffer_manager[index].write(target, force);
@@ -904,6 +913,54 @@ impl Editor {
         Ok(true)
     }
 
+    /// Reports a save that failed before anything was written.
+    fn abandon_save(
+        &mut self,
+        index: usize,
+        error: &anyhow::Error,
+        buffer: &mut RenderBuffer,
+    ) -> anyhow::Result<bool> {
+        let id = self.buffer_manager[index].id();
+        self.report_save_failure(index, error.to_string());
+        self.finish_deferred_quit(id, false);
+        self.render(buffer)?;
+        Ok(false)
+    }
+
+    /// Saves over the version on disk that the conflict dialog showed. A newer version
+    /// opens the dialog again with its own difference.
+    #[inline(never)]
+    pub(super) fn overwrite_reviewed_file<'a>(
+        &'a mut self,
+        buffer: &'a mut RenderBuffer,
+        runtime: &'a mut Runtime,
+    ) -> BoxFuture<'a, anyhow::Result<()>> {
+        Box::pin(async move {
+            let Some((id, reviewed)) = self.reviewed_disk_version.take() else {
+                return Ok(());
+            };
+            if id != self.current_buffer().id() {
+                return Ok(());
+            }
+            // The dialog showed this exact text, so formatting must not change it now.
+            let index = self.buffer_manager.active_index();
+            let resume = self.pause_edit_transaction();
+            let (result, changed_again) =
+                self.buffer_manager[index].write_over(reviewed.as_deref());
+            self.resume_insert_transaction(resume);
+            self.finish_save(index, result, None, SavePlan::default(), runtime)
+                .await?;
+            if changed_again && self.open_disk_conflict_dialog(runtime).await {
+                self.set_legacy_message(Some(
+                    "The file changed again. Nothing was written; this is the new difference."
+                        .to_string(),
+                ));
+            }
+            self.sync_inline_change_summaries();
+            self.render(buffer)
+        })
+    }
+
     async fn prepare_save(
         &mut self,
         target: Option<&str>,
@@ -984,10 +1041,15 @@ impl Editor {
                 .sync_lsp_document_identity(original.uri_to_sync.as_deref(), index)
                 .await
             {
-                if !plan.using_lsp || !formatter_unavailable(&error) {
-                    return Err(error);
+                // The file is written, so a language server that failed is only worth a note.
+                if plan.using_lsp && formatter_unavailable(&error) {
+                    self.set_legacy_message(Some(format_fallback(
+                        "sync_document_identity",
+                        &error,
+                    )));
+                } else {
+                    self.report_lsp_failure("rename document", &error);
                 }
-                self.set_legacy_message(Some(format_fallback("sync_document_identity", &error)));
             }
         }
         self.notify_lsp_saved(index).await;
```
