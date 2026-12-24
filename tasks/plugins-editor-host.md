model: ada
effort: high
kind: translation
write: red/editor/plugins/lifecycle.blood
write: red/editor/plugins/background.blood
write: red/editor/plugins/commands.blood
write: red/editor/plugins/notices.blood
write: red/editor/plugins/host_tests.blood
write: red/plugin/runtime/
write: red/plugin/registry/
check: test $(cat red/editor/plugins/lifecycle.blood red/editor/plugins/background.blood red/editor/plugins/commands.blood red/editor/plugins/notices.blood | grep -c todo.port) -le 1 && blood check && blood lint red/editor && blood test red/editor/plugins --timeout 120 && blood test red/plugin/runtime --timeout 120

# Run the plugin host beside the editor

Write the bodies in `red/editor/plugins/{lifecycle,background,commands,notices}.blood`: starting and stopping plugins, delivering what the editor noted, one background round, commands, and warnings about stopped plugins. The Rust is `rust/red/src/editor.rs` from 9418 to 10100 and from 11690 to 11850, `editor/plugin_status.rs` and `editor/notifications.rs` from 293. This task includes improvements **7**, **20** and **23**, and nothing else.

- `red/plugin/runtime/` and `red/plugin/registry/` need a few new functions for `plugin_facts_revision`, `copy_plugin_facts` and `plugin_deadline`: a counter that goes up whenever commands, listeners, activation, status or segments change, which topics someone listens for, and when the next timer or reload is due. Keep them small, and don't make starting or running plugins slower.
- **`service_plugin_background` replaces the editor's own background round while plugins are attached,** in the order of the Rust. `red/editor/service_background.blood` has that round without plugins. `run_picker_loop` and `run_loop.blood` call it. Other sessions change these files right now, so don't edit them. Share the steps of the round instead of copying them, and say in your reply which functions have to be split out. Parts that aren't ported (agents, RPC, panels, language tools, updates) get no call at all, only a line in the comment that says where they join.
- **`process_plugin_input`, `dispatch_plugin_keys`, `execute_plugin_input` and `publish_plugin_replay_slice`:** `events/process.blood`, `input/key_actions.blood` and `events/batches.blood` run several actions for one key, and don't know the host. Find the smallest way to deliver between two of them. If that needs changes in those files, leave a `todo.port` only in `publish_plugin_replay_slice`, deliver after each input, and describe the change in your reply with file and line.
- `open_plugin_status` opens a picker, with `open_picker` in `red/editor/actions/pickers.blood`.
- Look closely at failures: a handler that fails stops only its own plugin, a request that fails keeps what was noted before, and `before_exit` and all deactivations run after every kind of failure.

Recordings: `many_calls`, `timers`, `messages`, `wrong_*`. Test with `Runtime` itself: a command that gets delivered, a plugin that stops between two actions, 64 requests per round, an answer for a stopped plugin, and shutdown after a failure.

**What every part has to know**

- The declarations and their comments decide. They were written by Ada and reviewed. The Rust line in each `todo.port` says where the body comes from, but the numbers in there can be off by up to 30 lines.
- `Runtime` stays outside of `Editor`. Functions without a `Runtime` parameter only note what plugins have to hear.
- **You can't run the recordings with plugins yet,** because nothing is connected. Read the ones named below in `red/fixtures/plugins/requests.jsonl` anyway: they show the answers and screens of Rust red. After the merge they decide. Test what works on its own, with expected values from there or from the Rust.
- Other jobs write the other files in `red/editor/plugins/` at the same time. If you call one of their functions, it still ends in `todo.port`. All files of `red.editor` share one namespace, so give new private helpers names that can't collide.
- Don't connect anything in files that this task doesn't let you write. If a signature has to change, change it and say so in your reply.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40, and comments only where the code can't say it. If a test is wrong, don't work around it, but say why in your reply. No `todo.port` may remain in the files you write, except where this task says so.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
