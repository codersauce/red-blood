model: ada
effort: high
kind: translation
write: red/editor/plugins/surface_drawing.blood
write: red/editor/plugins/surface_sessions.blood
write: red/editor/plugins/surface_drawing_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/surface_drawing.blood red/editor/plugins/surface_sessions.blood && blood check && blood lint red/editor && blood test red/editor/plugins/surface_drawing_tests.blood --timeout 120

# Draw panels and workspaces, and keep them over a restart

Write the bodies in `surface_drawing.blood` and `surface_sessions.blood`. The Rust is `rust/red/src/editor/rendering.rs` 1300 to 1720 and 4760 to 4900, and in `rust/red/src/editor.rs` 9749, 18501, 25555 to 25600, 27691, 27927 and 3456 (`reload_languages`), also `rust/red/src/editor/readonly_preview.rs`. This task includes improvement **7**, and nothing else.

- **Two steps:** `prepare_plugin_surfaces` runs before a frame is drawn. It has the services for highlighting and the clock, and draws all panels into a buffer of their own. `render_prepared_panels` and `render_workspace` only copy or draw from what's there. That way the functions that draw a frame don't need more services than today.
- **What gets painted again:** the player of recordings compares every partial paint with a full one. After a panel closes, moves or shrinks, nothing of it may stay behind, and a partial paint of the text must not run over a panel.
- `red/editor/rendering/{frame,separators,cursor,motion}.blood` will call these functions, and another session is changing `rendering/frame.blood` right now for Markdown. I connect them after the merge. Say in your reply what each call needs, with file and line.
- Saved sessions hold panels as JSON in the form of `editor_state_snapshot` (`red/plugin/panel/snapshot.blood`). An animation alone doesn't count as a change.
- `quit_readonly_preview` comes before the question about unsaved files. `red/editor/plugins/previews.blood` has the rest of the previews.

Recordings: every one in `surfaces.jsonl` shows a drawing, but begin with `rows`, `panel_places`, `workspace`, `narrow_workspace`, `workspace_with_panel`, `workspace_preview` and `dialog_over_panel`.

**What every part has to know**

- The declarations and their comments decide. They were written by Ada and reviewed. The Rust line in each `todo.port` says where the body comes from, but the numbers in there can be off by up to 30 lines.
- `red/plugin/panel/` and `red/plugin/workspace/` are finished and tested against recordings of the Rust. Call their methods, and don't write anything twice that they already do. If one of them lacks something or is private, say so in your reply, and make it `pub` only if this task lets you write there.
- `Screen` owns `panels` and `workspace`. The plugin `Runtime` stays outside of `Editor`: functions without a `Runtime` parameter only note what plugins have to hear, with the functions in `red/editor/plugins/events.blood`.
- **You can't run the recordings yet,** because nothing is connected. Read the ones named below in `red/fixtures/plugins/surfaces.jsonl` anyway: they show the answers, events and screens of Rust red, and `tools/recorder/record-editor-plugins` shows what each one does. After the merge they decide. Test what works on its own in the test file, with expected values from there or from the Rust and its tests.
- Other jobs write the other files at the same time. If you call one of their functions, it still ends in `todo.port`, also in a test. All files of `red.editor` share one namespace, so give new private helpers names that can't collide.
- Don't connect anything in files that this task doesn't let you write. If a signature has to change, change it and say so in your reply. Say what each call from outside needs, with file and line.
- `blood check` misses some errors that only a build finds, above all moves out of borrowed values and `return` inside of `if x is .Some(view)`. The tests catch them only for code that they run, so test every function that can run on its own.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40, and comments only where the code can't say it. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
