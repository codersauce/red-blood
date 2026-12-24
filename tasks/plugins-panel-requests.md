model: astra
effort: high
kind: translation
write: red/editor/plugins/panel_requests.blood
write: red/editor/plugins/panel_turns.blood
write: red/editor/plugins/panel_requests_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/panel_requests.blood red/editor/plugins/panel_turns.blood && blood check && blood lint red/editor && blood test red/editor/plugins/panel_requests_tests.blood --timeout 120

# Carry out what plugins ask of panels

Write the bodies in `panel_requests.blood` and `panel_turns.blood`: every request about side panels, trees and conversation panels, and the three actions for a turn of a conversation. The Rust is `rust/red/src/editor.rs`, the arms from `CreatePanel` 11302 to `ClosePanel` in the loop over requests, 21749 to 21890 for the turns, and `clear_replaced_panel_zoom` 5142. This task includes improvements **7**, **20** and **22**, and nothing else.

- `plugin_panel_request` returns the damage, and its comment says which requests always ask for `.Everything` and which only on success. Compare each arm with the Rust, one by one. A request for a panel that doesn't exist changes nothing.
- The order when a panel is created, replaced, filled, shown or closed matters: saved sizes, the saved content of an earlier session, focus and zoom depend on it.
- `red/editor/plugins/{requests,drawing}.blood` show how the finished requests do it, and `red/plugin/panel_calls.blood` or its neighbours how the calls get decoded.

Recordings: `rows`, `tree`, `panel_search`, `panels_twice`, `conversation`, `conversation_state`, `conversation_history`, `conversation_context`, `log_at_the_bottom` and the three that end in `_refused`.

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
