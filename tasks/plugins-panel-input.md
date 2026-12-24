model: astra
effort: high
kind: translation
write: red/editor/plugins/panel_keys.blood
write: red/editor/plugins/panel_bindings.blood
write: red/editor/plugins/panel_mouse.blood
write: red/editor/plugins/panel_input_tests.blood
check: ! grep -n "todo.port" red/editor/plugins/panel_keys.blood red/editor/plugins/panel_bindings.blood red/editor/plugins/panel_mouse.blood && blood check && blood lint red/editor && blood test red/editor/plugins/panel_input_tests.blood --timeout 120

# Keys and mouse in panels

Write the bodies in `panel_keys.blood`, `panel_bindings.blood` and `panel_mouse.blood`. The Rust is `rust/red/src/editor.rs` 11955 to 11995, 14517 to 14600 and 14771 to 15400, `rust/red/src/editor/command_mode.rs` 40 and 106, and `rust/red/src/editor/keyboard_shortcuts.rs` 50 to 230. This task includes improvement **7**, and nothing else.

- **The order decides.** A key can start a command, belong to a count, go into a text field, move in the panel, be a mapping of the user that's safe in a panel, or do nothing. It never reaches the file. Go through `handle_event_unrecorded` and `handle_panel_event` line by line, also for paste, and for what happens to a waiting key sequence or a count.
- `panel_global_key_action` lets through only actions that the list in `action_runs_from_panel` allows. The list is long, so compare it by hand with the Rust, variant by variant. An action that the port doesn't have yet belongs there too, if its type exists.
- A command of a plugin that isn't loaded yet gets loaded first, and then the key is looked up again.
- Links open files only if they exist, and lines and columns count from one, columns in bytes.
- If a parameter `runtime: Option<view Services>` turns out to be wrong for what the Rust uses it for (the registrations of commands, which are in `PluginFacts`), correct it.

Recordings: `panel_keys`, `rows`, `tree`, `panel_search`, `panel_mouse`, `conversation`, `conversation_text`, `conversation_links`, `conversation_history`.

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
