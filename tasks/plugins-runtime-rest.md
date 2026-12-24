model: astra
effort: high
kind: improve
write: red/plugin/runtime/commands.blood
write: red/plugin/runtime/timers.blood
write: red/plugin/runtime/snapshots.blood
write: red/plugin/runtime/process.blood
write: red/plugin/host/snapshots.blood
write: red/plugin/host/tables.blood
write: red/plugin/lua/helpers.blood
write: red/plugin/lua/diff.blood
write: red/plugin/lua/filetype.blood
check: blood check && blood lint red/plugin && blood test red/plugin/runtime/snapshots_tests.blood --timeout 120 && blood test red/plugin/runtime/helpers_tests.blood -k "Native Git status" --timeout 120

# Commands, timers, snapshots and native helpers for red's Lua plugins

Write every body in these files that still calls `todo.port`. The Rust is `rust/red/src/plugin/runtime.rs` at the lines that those calls name, `plugin/host.rs:627` and `plugin/lua/mod.rs:145`. The next job writes the rest of `lua/` and `runtime/`, which runs the plugins. So nothing can load a plugin yet, and most tests in `runtime/` still fail. Your check runs the ones that don't need it. Read the others too, because your code has to pass them afterwards. `call_command` stays `todo.port` if it can't work without the next job.

**Improvements 20 and 21** in `IMPROVEMENTS.md` are included: each call is described once, and everything red knows about a plugin is in one record. Rust keeps it in shared maps that get copied for each reload. Here a new version is built on the side, and the other plugins' records are never touched. The doc comments in the files say what has to hold.

**The storage part of improvement 23** is included, too: red stores plain structs at the same moments as Rust, and a plugin's table gets built when it asks. Rust red builds JSON for each typed character. Which fields a table has, their names, order and number types stay the same. `rust/red/src/editor.rs` builds them today: `plugin_viewport_layout_payload`, `plugin_windows_payload` and `EditorInfo`.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature that other files use, unless it's necessary, and say so if you do. No other `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
