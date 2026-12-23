model: astra
kind: translate-unproven
write: pkg/trash/
check: blood check && blood lint pkg/trash && blood test pkg/trash

# Move files to the trash, and get them back

red's file tree can delete to the trash, and undo that on Linux. Create `pkg/trash` from the crate in `third_party/trash`, with only what red uses (`rust/red/src/plugin/filesystem.rs`): `delete_all`, and on Linux `list` and `restore_all`.

**Never use the real trash while you work or in a test.** Tests run on people's own computers. Everything outside gets passed in: the home trash, the mounted folders, the user's number, the clock, and the program that talks to Finder.

- **On macOS** (`macos.rs`) the crate asks Finder with `osascript`, so that "Put Back" works. Keep that. Write the script as the Rust does, with its quoting, and test it with a fake `osascript` that saves its arguments. Names with quotes, backslashes, line breaks and characters outside ASCII must not end up as script.
- **On Linux** (`freedesktop.rs`) it follows the FreeDesktop rules, which are only file operations. So write it to work on both systems, and test it here in temporary folders. Cover: names that are taken already, folders, links (also broken ones, never followed), paths with percent signs and characters that need escaping, the date in the info file, a trash on another mounted folder with its rules about links and the sticky bit, several files of which one is missing, a damaged info file while listing, and restoring onto a file that exists. `third_party/trash/tests.rs` and the tests in `freedesktop.rs` have more.
- **Losing a file is the worst outcome.** The info file gets written before the file moves, and nothing gets overwritten, also if two programs do this at the same time. If the Rust can lose something, tell us instead of copying it silently.
- Errors say the same as the crate's `Display`, because red shows them.

Split it into files that each do one thing. `README.md` with an example, and the licence. `pkg/skim` shows the form.

Reply with the cases where the Rust looks wrong, and what only a test on real Linux can show.
