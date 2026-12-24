model: astra
effort: high
kind: translation
write: red/editor/plugins/workspace_requests.blood
write: red/editor/plugins/workspace_keys.blood
write: red/editor/plugins/surface_events.blood
write: red/editor/plugins/workspace_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/workspace_requests.blood red/editor/plugins/workspace_keys.blood red/editor/plugins/surface_events.blood && blood check && blood lint red/editor && blood test red/editor/plugins/workspace_tests.blood --timeout 120

# Workspaces of plugins, and the events of panels and workspaces

Write the bodies in `workspace_requests.blood`, `workspace_keys.blood` and `surface_events.blood`. A workspace takes the whole window, such as the dashboard of the Git plugin. The Rust is `rust/red/src/editor.rs` 11493 to 11560 for the requests, 14605 to 14710 for keys and mouse, 15112 for events of panels, 9829 for those that wait, `rust/red/src/editor/keyboard_shortcuts.rs` 53 and 229, `rust/red/src/editor/command_mode.rs` 40, and `rust/red/src/plugin/{panel,workspace}.rs` for the payloads. This task includes improvements **7**, **20** and **22**, and nothing else.

- A workspace swallows every key, also the ones that it doesn't know. Only the key for the command line works there too, and only while no filter is being typed.
- Every handled event paints again. A plugin hears of it only if `notify_plugin` is true.
- The payloads have to be equal to those of the Rust field by field: which ones are left out, and which are `null`.
- `red/plugin/requests*.blood` or its neighbours already turn some of these types into JSON. Look there before you write it again.

Recordings: `workspace`, `workspace_actions`, `workspace_columns`, `workspace_diff`, `workspace_mouse`, `narrow_workspace`, and the storage of `rows`, `tree` and `conversation` for the events of panels.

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
