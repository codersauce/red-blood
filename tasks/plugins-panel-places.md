model: astra
effort: high
kind: translation
write: red/editor/plugins/panel_places.blood
write: red/editor/plugins/panel_sizes.blood
write: red/editor/plugins/panel_places_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/panel_places.blood red/editor/plugins/panel_sizes.blood && blood check && blood lint red/editor && blood test red/editor/plugins/panel_places_tests.blood --timeout 120

# Give panels their place, size and focus

Write the bodies in `panel_places.blood` and `panel_sizes.blood`. The Rust is `rust/red/src/editor.rs` 4485 to 5345 and 22555 to 22580. This task includes improvement **7**, and nothing else.

- `red/editor/panes/{focus,layout,resize}.blood` have the same for windows only, and `red/editor/geometry/window_layout.blood` the reserved sizes. Your functions take over there once they're connected, so without any panel they have to answer exactly like those.
- Sizes are saved per workspace, panel and axis, and only when they changed. A size that doesn't fit is clamped on the screen, but the saved one stays. A failed save is reported and the live change stays.
- A narrow window shows a conversation panel over the text for a while, without changing what the user zoomed. The plugin hears of it (`view` events) in sorted order.
- Dragging a divider on the right or at the bottom goes the other way round.
- Rust can announce `visible` for a panel that was just closed, at 5212 to 5224. Port it as it is.

Recordings: `panel_places`, `panel_sizes`, `panel_reset`, `panel_mouse` for the dividers, `narrow_panels`, `narrow_conversation`, `log_at_the_bottom`, `workspace_with_panel`.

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
