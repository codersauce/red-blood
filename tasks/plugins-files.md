model: ada
effort: high
kind: translation
write: red/plugin/filesystem/braces.blood
write: red/plugin/filesystem/create.blood
write: red/plugin/filesystem/paths.blood
write: red/plugin/filesystem/remove.blood
write: red/plugin/filesystem/trash.blood
write: red/plugin/filesystem/trash_tests.blood
check: blood check && blood lint red/plugin && blood test red/plugin/filesystem

# Create, copy, move and remove files for red's plugins

Write every body in `red/plugin/filesystem/`. The Rust is `rust/red/src/plugin/filesystem.rs`. Improvements: none.

**A mistake here destroys somebody's files.** Keep every check of the Rust, in the same order, with the same error texts. Nothing outside the workspace may change, links are never followed when something gets removed, and a copy only appears under its name when it's complete. What was already done when something fails gets reported as the Rust reports it.

`red/plugin/fixtures/files.jsonl` has 866 operations with what Rust red did, and `recordings_tests.blood` replays them. `red/system/file_io` and `red/system/save` have many of the pieces.

**The trash** moves into `trash.blood` if that reads better. It replaces the Rust crate `trash`, version as in `rust/red/Cargo.lock`.

- On macOS, the crate asks Finder through `osascript`, so that "Put Back" works. Do the same, with the paths as arguments of the script, never as part of its text.
- On Linux, follow the FreeDesktop rules as the crate does: the home trash, `.Trash/UID` and `.Trash-UID` on other volumes, names that are taken, and percent-encoded paths in `.trashinfo`.
- **No test may touch the real trash of the machine it runs on.** `trash_tests.blood` tests the Linux part in a temporary folder on every system, and the script and arguments for Finder without running them.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. Don't change a signature without need, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
