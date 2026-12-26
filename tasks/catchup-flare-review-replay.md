model: ada
effort: high
kind: review

# Review: a macro or `.` that answers Flare's question

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. It asks the user before some of its steps. In Rust red the steps run inside the action of the answer. In the port, actions have no plugin runtime, so the steps begin right after the input (`finish_guide_answer`). This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**What to read.** The diff at the end; the files here already contain it. The Rust is in `rust/red/src/editor.rs` (`replay_semantic_steps`, `drain_macro_replay`, `Action::GuideAnswer`, `take_deferred_quit`, `DetachedEditorCore`) and `rust/red/src/editor/guide/`. The mechanism that the repair uses is in `red/editor/plugins/waiting.blood`: the rest of a macro, `.` or mapping waits for a plugin's program.

The idea: an answer that a macro or `.` gives counts like a command that a program takes. So the rest waits, the steps run, and then the rest goes on in the same turn. If a step ends red, that is refused with Rust red's message.

Questions:

- Can the rest of a macro or `.` get lost, run twice, or run too early? Look at nested macros, `.` in a macro, counts, a mapping that plays a macro, and an answer that comes while a program's answer lets a macro go on.
- Can `consent.replayed` stay behind and refuse a later quit that the user really wanted?
- Can a step that runs longer, such as a search or a save, let the rest go on differently from Rust red?
- Is the order in `resume_refused_commands`, `service_guide` and the detached turn right, also after an error?
- Do the tests in `red/editor/detached/guide_replay_tests.blood` fail without the repair, and would they pass with it?

One difference is known: a macro that agrees to a plugin's command doesn't wait for that command's program.

Tests of the whole editor don't fit in your memory limit, so read the code. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say what you only suspect. Leave out matters of taste, and don't change any files.

```diff
diff --git a/red/editor/detached/guide_replay_tests.blood b/red/editor/detached/guide_replay_tests.blood
new file mode 100644
index 00000000..a70e258a
--- /dev/null
+++ b/red/editor/detached/guide_replay_tests.blood
@@ -0,0 +1,62 @@
+// Keys that a macro or `.` plays and that answer Flare's question. The rest of them waits until Flare's steps are done,
+// and red doesn't quit. In Rust red the steps run inside the answer's action, which gives the same order.
+namespace red.editor
+
+/// The key `Z` agrees to a step here, without the dialog, and `x` deletes a character after it.
+priv const AGREE_THEN_DELETE: str = "Zx"
+
+test "the rest of a macro waits for the steps that it agreed to" {
+    provide { DetachedHost } {
+        let (text, stopped, _) = replay_an_answer("edit.join", .Some(2), "@a")?
+        assert text == "onetwo\nthree\n" && !stopped
+    }
+}
+
+test "a macro that agrees to quitting doesn't quit" {
+    provide { DetachedHost } {
+        let (text, stopped, message) = replay_an_answer("file.quit", .None, "@a")?
+        assert text == "one\ntwo\nthree\n" && !stopped
+        assert message == "macro attempted to quit the editor"
+    }
+}
+
+test "the rest of a repeated change waits for the steps that it agreed to" {
+    provide { DetachedHost } {
+        let (text, stopped, _) = replay_an_answer("edit.join", .Some(2), ".")?
+        assert text == "onetwo\nthree\n" && !stopped
+    }
+}
+
+test "a repeated change that agrees to quitting doesn't quit" {
+    provide { DetachedHost } {
+        let (text, stopped, message) = replay_an_answer("file.quit", .None, ".")?
+        assert text == "one\ntwo\nthree\n" && !stopped
+        assert message == "repeated change attempted to quit the editor"
+    }
+}
+
+/// Returns the text, whether red has stopped, and its last message.
+priv fn replay_an_answer(
+    id: str, cells: Option<u16>, keys: str
+) -> (str, bool, str) needs { DetachedTurn, std.sys.Env.TestControl } fails { Error, std.sys.IoError } {
+    let dir = detached_test_folder()?
+    defer std.r#test.TempDir.close_quiet(move dir)
+    let services = save_test_services()
+    let core = DetachedEditorCore.new(detached_test_editor(services, "one\ntwo\nthree\n")?, mut services)?
+    defer DetachedEditorCore.shutdown(move core, services)
+    core.editor.settings.config.keys.normal.insert("Z", .Single(.Agent(.GuideAnswer { question: 1, accepted: true })))
+    set_macro_register(mut core.editor, std.text.Char('a'), AGREE_THEN_DELETE, 0)
+    core.editor.input.last_semantic_change = .Some(.Input([
+        input_key(.Char(std.text.Char('Z'))), input_key(.Char(std.text.Char('x')))
+    ]))
+    refresh_guide_catalog(mut core.editor)
+    hold_for_consent(mut core.editor, red.guide.Command { id: id.clone(), cells })
+    // The question as the dialog would show it. An answer to another one doesn't count.
+    let asked = questions_about_held(mut core.editor)
+    core.editor.guide.consent.said = question_text(asked)
+    core.editor.guide.consent.asking = .Some(1)
+    for key in keys.chars() { let _ = core.key(.Character(std.text.Char(key)), mut services)? }
+    let _ = core.tick(mut services)?
+    let text = current_buffer(core.editor.documents).contents()
+    (move text, core.stopped(), core.editor.notifications.last_error.clone().unwrap_or(""))
+}
diff --git a/red/editor/detached/turn.blood b/red/editor/detached/turn.blood
index 00e32719..ff430836 100644
--- a/red/editor/detached/turn.blood
+++ b/red/editor/detached/turn.blood
@@ -53,6 +53,8 @@ priv fn drive_detached_turn(
     core.turn_time = services.now
     receive_preferences(mut core.editor, services.now)
     service_plugins_and_agents(mut core.editor, mut core.runtime, mut core.agents, services)?
+    // No key that was held back may change a file after that.
+    if quits_after_background(mut core.editor, services) { core.stopped = true }
     replay_held_input(mut core, services)?
     serve_language_servers(mut core.editor, services)?
     if prepare_turn_display(mut core.editor, services, core.frame) { paint_detached(mut core, services) }
diff --git a/red/editor/guide/consent.blood b/red/editor/guide/consent.blood
index b390f537..84e82c8e 100644
--- a/red/editor/guide/consent.blood
+++ b/red/editor/guide/consent.blood
@@ -19,6 +19,8 @@ priv struct GuideConsent {
     priv approved: std.VecDeque<HeldCommand> = std.VecDeque.new()
     /// They begin at the end of the same input. See finish_guide_answer.
     priv begins: bool = false
+    /// A macro or `.` gave the answer.
+    priv replayed: Option<ReplayedAnswer> = .None
 }
 
 /// A command that waits for the user, with the buffer that its window showed.
@@ -201,6 +203,7 @@ priv fn answer_for_guide(
     editor.guide.consent.approved.clear()
     for held in move std.mem.take(mut editor.guide.consent.held) { editor.guide.consent.approved.push_back(move held) }
     editor.guide.consent.begins = true
+    if replays_input(editor.input) { hold_replay_for_guide(mut editor) }
 }
 
 /// Runs what the user has just agreed to. Look at guide_quits after it.
@@ -212,6 +215,9 @@ priv fn finish_guide_answer(
     if !std.mem.replace(mut editor.guide.consent.begins, false) { return }
     if (try continue_guide(mut editor, mut runtime, services)) is .Err(error) { fail_guide(mut editor, error.message) }
     editor.guide.dirty = true
+    if editor.guide.consent.replayed.take() is .Some(answer) {
+        release_replay_for_guide(mut editor, move answer, services.now.monotonic)
+    }
 }
 
 /// Runs the next command that the user agreed to. One that did not work, such as a failed save, keeps the others from
diff --git a/red/editor/guide/late.blood b/red/editor/guide/late.blood
index 6e1f272a..9ad98a88 100644
--- a/red/editor/guide/late.blood
+++ b/red/editor/guide/late.blood
@@ -108,14 +108,14 @@ priv fn guide_time(services: Services) -> u64 needs { std.sys.Clock } {
 }
 
 /// Whether the search is still going on.
-priv fn guide_search_is_running(mut editor: Editor, services: Services) -> bool {
+priv fn guide_search_is_running(mut editor: Editor, services: Services) -> bool needs { std.sys.Clock } {
     let .Some(taken) = editor.guide.search.take() else { return false }
     let search = move taken
     let running = false
     if search.found.is_none() && services.explore is .Some(host) {
         search.found = DefinitionSearches.poll(host.definitions, search.number)
         running = search.found.is_none()
-        if running && search.until <= services.now.monotonic {
+        if running && search.until <= guide_time(services) {
             // It ends soon, with what it has.
             search.cut_short = true
             DefinitionSearches.cut_short(host.definitions)
diff --git a/red/editor/guide/service.blood b/red/editor/guide/service.blood
index 4576f9a4..d9045950 100644
--- a/red/editor/guide/service.blood
+++ b/red/editor/guide/service.blood
@@ -7,9 +7,12 @@ priv fn service_guide(
     mut runtime: red.plugin.Runtime,
     services: Services
 ) needs { PluginTurn } {
+    // Without an input at the end of which it could happen, such as when a program's answer lets a macro go on.
+    finish_guide_answer(mut editor, mut runtime, services)
     if guide_rests(editor.guide) { return }
-    let .Err(error) = try service_guide_now(mut editor, mut runtime, services) else { return }
-    fail_guide(mut editor, error.message)
+    let served = try service_guide_now(mut editor, mut runtime, services)
+    if move served is .Err(error) { fail_guide(mut editor, error.message) }
+    end_dropped_search(mut editor.guide, services)
 }
 
 /// An error in one of Flare's steps would otherwise end the editor, and the user's work with it.
@@ -44,7 +47,6 @@ priv fn service_guide_now(
     hear_guide(mut editor, mut runtime, services)?
     continue_guide(mut editor, mut runtime, services)?
     ask_for_guide(mut editor, services)
-    end_dropped_search(mut editor.guide, services)
     if std.mem.replace(mut editor.guide.canvas.greets, false) { editor.guide.canvas.light.start_burst(now) }
     paint_guide_when_due(mut editor, now)
 }
diff --git a/red/editor/plugin_recordings/player.blood b/red/editor/plugin_recordings/player.blood
index d954c942..34a4383e 100644
--- a/red/editor/plugin_recordings/player.blood
+++ b/red/editor/plugin_recordings/player.blood
@@ -328,19 +328,19 @@ priv fn play_plugin_input(
         .Background => try {
             begin_replayed_scans(mut editor, services)
             service_plugin_background(mut editor, mut runtime, services)?
-            take_deferred_quit(mut editor)
+            guide_quits(mut editor.guide) || take_deferred_quit(mut editor)
         },
         .Wait(milliseconds) => try {
             std.sys.Clock.TestControl.advance(std.time.Duration { ns: (milliseconds * 1_000_000).to_i64() })
             services.now = replayed_now()
             service_plugin_background(mut editor, mut runtime, services)?
-            take_deferred_quit(mut editor)
+            guide_quits(mut editor.guide) || take_deferred_quit(mut editor)
         },
         .Answers(milliseconds) => try {
             std.sys.Clock.TestControl.advance(std.time.Duration { ns: (milliseconds * 1_000_000).to_i64() })
             services.now = replayed_now()
             answer_replayed_requests(mut editor, mut runtime, services)?
-            take_deferred_quit(mut editor)
+            guide_quits(mut editor.guide) || take_deferred_quit(mut editor)
         },
         .Searched => try {
             finish_guide_search(mut editor, mut runtime, services)?
diff --git a/red/editor/plugins/lifecycle.blood b/red/editor/plugins/lifecycle.blood
index 5b253750..9f25a6ae 100644
--- a/red/editor/plugins/lifecycle.blood
+++ b/red/editor/plugins/lifecycle.blood
@@ -133,7 +133,6 @@ pub fn process_plugin_input(
     let result = (move processed)?
     (move settled)?
     if resume_refused_commands(mut editor, mut runtime, services)? { result.quit = true }
-    finish_guide_answer(mut editor, mut runtime, services)
     if guide_quits(mut editor.guide) { result.quit = true }
     result
 }
@@ -165,7 +164,6 @@ priv fn settle_plugin_input(
 ) needs { PluginTurn } fails { Error } {
     deliver_plugin_notes(mut editor, mut runtime, services)?
     if resume_refused_commands(mut editor, mut runtime, services)? { editor.saves.deferred_quit = .Ready }
-    finish_guide_answer(mut editor, mut runtime, services)
     // Nothing may change a file after the user agreed to lose what isn't saved.
     if editor.guide.quit { return }
     if !editor.plugins.background_before_next_input { return }
diff --git a/red/editor/plugins/waiting.blood b/red/editor/plugins/waiting.blood
index d5a43d48..27fd73a6 100644
--- a/red/editor/plugins/waiting.blood
+++ b/red/editor/plugins/waiting.blood
@@ -78,17 +78,52 @@ priv fn drop_waiting_tails(mut plugins: Plugins, event: tty.Event) {
     if interrupts { plugins.waiting.clear() }
 }
 
-/// Go on where no program took the command, in the same turn as the key. True ends red.
+/// Flare's steps begin after the input that agreed to them. In a macro or `.`, the rest waits for them like for a
+/// program, and a step may not end red.
+priv struct ReplayedAnswer {
+    priv number: u64
+    priv refusal: str
+}
+
+priv fn hold_replay_for_guide(mut editor: Editor) {
+    let what = if editor.input.replaying_semantic_change { "repeated change" } else { "macro" }
+    editor.plugins.asked += 1
+    editor.guide.consent.replayed = .Some(ReplayedAnswer {
+        number: editor.plugins.asked, refusal: "$what attempted to quit the editor"
+    })
+}
+
+/// The steps are done, so the rest of the keys goes on, in the text as the steps have left it.
+priv fn release_replay_for_guide(mut editor: Editor, move answer: ReplayedAnswer, now: u64) {
+    let ReplayedAnswer { number, refusal } = move answer
+    let held = take_waiting(mut editor.plugins, { until => until is .Command(n) && n == number })
+    if guide_quits(mut editor.guide) {
+        set_legacy_message(mut editor.notifications, .Some(move refusal), now)
+        note_change(mut editor.changes, .Cursor)
+        return
+    }
+    let .Some(found) = move held else { return }
+    let sequence = move found
+    sequence.until = .Nothing
+    if sequence.playback.take() is .Some((_, keys)) {
+        sequence.playback = .Some((file_version(editor.documents), move keys))
+    }
+    editor.plugins.waiting.push(move sequence)
+}
+
+/// Go on where no program took the command, in the same turn as the key. True ends red, and so does Flare's `quit`.
 priv fn resume_refused_commands(
     mut editor: Editor,
     mut runtime: red.plugin.Runtime,
     services: Services
 ) -> bool needs { PluginTurn } fails { Error } {
-    while !replays_input(editor.input)
-        && take_waiting(mut editor.plugins, { until => until is .Nothing }) is .Some(sequence) {
+    loop {
+        // The rest of a macro can answer Flare as well.
+        finish_guide_answer(mut editor, mut runtime, services)
+        if editor.guide.quit || replays_input(editor.input) { return false }
+        let .Some(sequence) = take_waiting(mut editor.plugins, { until => until is .Nothing }) else { return false }
         if resume_sequence(mut editor, mut runtime, move sequence, services)? { return true }
     }
-    false
 }
 
 /// Go on after the programs' answers. The registry already knows them. A program that
diff --git a/red/editor/run_loop.blood b/red/editor/run_loop.blood
index 70eef133..a620a80a 100644
--- a/red/editor/run_loop.blood
+++ b/red/editor/run_loop.blood
@@ -511,12 +511,6 @@ priv fn run_macro_slice(
         let waits = asked_program(editor.plugins, before)
         if waits { wait_for_program(mut editor, .Macro) }
         deliver_plugin_notes(mut editor, mut runtime, services)?
-        // A key can also have answered Flare. Its steps come before the next key, and no macro may quit.
-        finish_guide_answer(mut editor, mut runtime, services)
-        if guide_quits(mut editor.guide) {
-            stop_macro(mut editor, "macro attempted to quit the editor", services.now.monotonic)
-            return false
-        }
         if waits { return false }
         // The loop suspends red and finishes this key's mapping before the next key.
         if editor.screen.output.suspend_requested { return true }
diff --git a/red/editor/turn.blood b/red/editor/turn.blood
index 64894883..a20ce8d5 100644
--- a/red/editor/turn.blood
+++ b/red/editor/turn.blood
@@ -31,9 +31,7 @@ priv fn finish_editor_turn(
     mut editor: Editor,
     services: Services
 ) -> bool needs { PluginTurn, Workers, PreferencesWriter } fails { Error } {
-    // Flare's quit has written the workspace already.
-    if guide_quits(mut editor.guide) { return true }
-    if take_deferred_quit(mut editor) && persist_workspace_on_quit(mut editor, services) { return true }
+    if quits_after_background(mut editor, services) { return true }
     submit_filetypes(editor.documents, mut editor.syntax)?
     if editor.take_file_watch_request() is .Some(request) {
         Workers.submit_file_watch(move request)
@@ -42,6 +40,11 @@ priv fn finish_editor_turn(
     false
 }
 
+/// Whether a save or one of Flare's steps ended red in the background. Flare's quit has written the workspace already.
+priv fn quits_after_background(mut editor: Editor, services: Services) -> bool needs { PluginTurn } {
+    guide_quits(mut editor.guide) || (take_deferred_quit(mut editor) && persist_workspace_on_quit(mut editor, services))
+}
+
 /// The preferences come first, because a plugin's before_exit may never return. What it changes gets saved after it.
 /// The steps have the names from Rust red in its performance log. A detached editor has no such log.
 priv fn shutdown_with_plugins(
```
