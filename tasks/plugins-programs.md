model: astra
effort: high
kind: improve
write: red/plugin/process/manager.blood
write: red/plugin/process/output.blood
write: red/plugin/companion.blood
write: red/plugin/timer_stats.blood
write: red/plugin/timer_stats_tests.blood
check: blood check && blood lint red/plugin && blood test red/plugin/process red/plugin/companion_tests.blood red/plugin/timer_stats_tests.blood --timeout 120

# Run the programs of red's plugins

Write every body in `red/plugin/process/manager.blood`, `companion.blood` and `timer_stats.blood` that still calls `todo.port`. The Rust is `rust/red/src/plugin/process.rs`, `companion.rs` and `timer_stats.rs`. Put what turns raw output into events into `process/output.blood` if `manager` gets too long.

**Improvement 3** in `IMPROVEMENTS.md` is included: programs run on `red.system.children`, not on threads of their own. Its `README.md` explains the mailboxes. What a plugin sees stays as in Rust: the events of each stream in order, the limits, and every text. The doc comments in the files say what's different, such as events that get dropped when a plugin is replaced. Nothing here may ever wait, because it runs on the editor's thread.

Rust has no tests for `timer_stats.rs`. Write a short one for its counters, with a clear for an unknown plugin and one clear too many.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature without need, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
