model: ada
effort: xhigh
kind: improve
write: red/plugin/lua/
write: red/plugin/runtime/host.blood
write: red/plugin/runtime/reload.blood
write: red/plugin/runtime/callbacks.blood
write: red/plugin/runtime/commands.blood
write: red/plugin/runtime/timers.blood
write: red/plugin/runtime/process.blood
check: blood check && blood lint red/plugin && blood test red/plugin/runtime red/plugin/lua/lifetime_tests.blood --timeout 120 && blood test red/plugin/lua/plugin_tests.blood -k "Coroutine picker" -k "Confirm marks" -k "Limits apply" -k "Modules cannot" -k "JSON boundary" -k "Reload import" -k "Published symbols" --timeout 120

# Run red's Lua plugins

Write every body in `red/plugin/lua/` and `red/plugin/runtime/` that still calls `todo.port`. Commands, timers, snapshots and the native helpers are already there, written before a plugin could run. No test has reached commands, timers and process events yet, so correct them if a test shows a mistake. The check leaves out "Resumed budget failure only quarantines its owner", which needs the registry. The Rust is `rust/red/src/plugin/lua/mod.rs`, `lua/resources.rs`, `lua/command.rs`, `lua/value.rs`, and in `plugin/runtime.rs` the lines that the `todo.port` calls name. Read `pkg/lua/README.md` first: it has the state, turns, handles and limits.

**Improvements 20 and 21** in `IMPROVEMENTS.md` are included: each call is described once, and everything red knows about a plugin is in one record. Rust keeps it in shared maps that get copied for each reload. Here a new version is built on the side, and the other plugins' records are never touched. The doc comments in the files say what has to hold.

**What must hold, because plugins are other people's code:**

- A plugin that loops, recurses without end or takes too much memory gets stopped at the same limits as in Rust, also inside a resumed task, and only that plugin stops.
- No handle outlives its Lua state, and every root gets released: after a one-shot answer, a closed dialog, a cancelled task, a failed reload and an unload. Add a test in `lua/lifetime_tests.blood` that loads, runs and unloads a plugin a few thousand times without growing.
- A callback can call into red while the plugin runs, which may load or stop other plugins. The slot of a running plugin is empty meanwhile. Nothing may trap if a call finds it empty.
- A failed reload leaves nothing behind, and the effects of a successful one keep the order of the Rust.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
