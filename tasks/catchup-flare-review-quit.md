model: ada
effort: high
kind: review

# Review: four repairs in Flare after its second review

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes. This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**What to read.** The diff at the end; the files here already contain it. The Rust is in `rust/red/src/editor/guide/` and `rust/red/src/editor.rs` (`take_deferred_quit`, the macro loop), the rest of the Blood in `red/editor/guide/`, `red/editor/run_loop.blood`, `red/editor/turn.blood` and `red/editor/session/quit.blood`.

What each repair is for:

- A quit through Flare has saved the workspace already, so it isn't saved again and can't be lost there.
- A search that begins and is dropped within one turn also ends its worker.
- The ten seconds of a search begin when it starts, not with the turn.
- When a key of a macro answers Flare's question, its steps come before the next key, and a macro can't quit the editor.

Questions:

- Does each repair do that in every order of events, in the normal loop and in a detached editor?
- Which callers of `take_deferred_quit` relied on it to report Flare's quit?
- Macros go key by key. What about a repeated change (`.`) and the actions of a mapping: can one of them answer Flare, and does the next action then run too early, or can it quit where Rust red refuses?
- Does the new code in `run_macro_slice` have a mistake of its own, for example with a macro that waits for a program?

Tests of the whole editor don't fit in your memory limit, so read the code. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say what you only suspect. Leave out matters of taste, and don't change any files.

```diff
diff --git a/red/editor/detached/guide_search_tests.blood b/red/editor/detached/guide_search_tests.blood
index 6c7264dd..fe83d620 100644
--- a/red/editor/detached/guide_search_tests.blood
+++ b/red/editor/detached/guide_search_tests.blood
@@ -56,8 +56,10 @@ priv fn after_finished_search(
     ]
     for step in move steps {
         if approved {
-            // The window was still open when the user agreed.
-            let buffer: Option<red.text.buffer.BufferId> = .Some(core.editor.documents.buffers[0].id())
+            // The window was still open when the user agreed. Without a window, hold_for_consent notes no file.
+            let buffer: Option<red.text.buffer.BufferId> = if step.window.is_none() { .None } else {
+                .Some(core.editor.documents.buffers[0].id())
+            }
             core.editor.guide.consent.approved.push_back(HeldCommand { command: move step, buffer })
         } else { core.editor.guide.request.queue.push_back(.Do(move step)) }
     }
diff --git a/red/editor/guide/late.blood b/red/editor/guide/late.blood
index 1d0c9db5..6e1f272a 100644
--- a/red/editor/guide/late.blood
+++ b/red/editor/guide/late.blood
@@ -83,8 +83,9 @@ priv fn search_project_for_guide(
         red.system.workspace_paths.absolute(std.path.OsPath.from_str(path))
     } else { here.join_str("-") }
     let number = DefinitionSearches.start(host.definitions, move store, name.clone(), move near_file, move here)
+    editor.guide.searched = true
     editor.guide.search = .Some(GuideSearch {
-        place: place.clone(), until: services.now.monotonic + GUIDE_SEARCH_SECONDS * 1_000_000_000, number
+        place: place.clone(), until: guide_time(services) + GUIDE_SEARCH_SECONDS * 1_000_000_000, number
     })
     .None
 }
diff --git a/red/editor/guide/state.blood b/red/editor/guide/state.blood
index 4efe1b18..19c2a430 100644
--- a/red/editor/guide/state.blood
+++ b/red/editor/guide/state.blood
@@ -18,7 +18,7 @@ priv struct Guide {
     priv request: GuideRequest = GuideRequest {}
     priv consent: GuideConsent = GuideConsent {}
     priv search: Option<GuideSearch> = .None
-    /// There was a search at the end of the last turn.
+    /// A search began, and nobody has ended its worker yet.
     priv searched: bool = false
     priv places: GuidePlaces = GuidePlaces {}
     priv late: Option<GuideLate> = .None
diff --git a/red/editor/run_loop.blood b/red/editor/run_loop.blood
index a620a80a..70eef133 100644
--- a/red/editor/run_loop.blood
+++ b/red/editor/run_loop.blood
@@ -511,6 +511,12 @@ priv fn run_macro_slice(
         let waits = asked_program(editor.plugins, before)
         if waits { wait_for_program(mut editor, .Macro) }
         deliver_plugin_notes(mut editor, mut runtime, services)?
+        // A key can also have answered Flare. Its steps come before the next key, and no macro may quit.
+        finish_guide_answer(mut editor, mut runtime, services)
+        if guide_quits(mut editor.guide) {
+            stop_macro(mut editor, "macro attempted to quit the editor", services.now.monotonic)
+            return false
+        }
         if waits { return false }
         // The loop suspends red and finishes this key's mapping before the next key.
         if editor.screen.output.suspend_requested { return true }
diff --git a/red/editor/session/quit.blood b/red/editor/session/quit.blood
index 27c1bead..8d19f5ee 100644
--- a/red/editor/session/quit.blood
+++ b/red/editor/session/quit.blood
@@ -79,7 +79,6 @@ priv fn finish_deferred_quit(
 /// Recheck every buffer before persisting the workspace. A pending save
 /// that vanished without reporting back also cancels the quit.
 priv fn take_deferred_quit(mut editor: Editor) -> bool {
-    if guide_quits(mut editor.guide) { return true }
     match editor.saves.deferred_quit {
         .None => false,
         .AfterSaves(waiting) => {
diff --git a/red/editor/turn.blood b/red/editor/turn.blood
index 8955c9bc..64894883 100644
--- a/red/editor/turn.blood
+++ b/red/editor/turn.blood
@@ -31,6 +31,8 @@ priv fn finish_editor_turn(
     mut editor: Editor,
     services: Services
 ) -> bool needs { PluginTurn, Workers, PreferencesWriter } fails { Error } {
+    // Flare's quit has written the workspace already.
+    if guide_quits(mut editor.guide) { return true }
     if take_deferred_quit(mut editor) && persist_workspace_on_quit(mut editor, services) { return true }
     submit_filetypes(editor.documents, mut editor.syntax)?
     if editor.take_file_watch_request() is .Some(request) {
```
