model: ada
effort: xhigh
kind: new
write: red/system/save/
write: red/system/file_io.blood
write: red/system/rename.blood
write: red/system/package.blood
check: blood check && blood lint red/system && blood test red/system -k red.system.save

# Save files so that a crash never damages them

Write the bodies in `red/system/save/` and `red/system/file_io.blood`, which you designed. This is improvement 4 in `IMPROVEMENTS.md`. The tests in `red/system/save/` are finished. Don't change them. If one seems wrong, stop there and say why.

- **`write_observed`** is the only place that writes, syncs and renames. The comments in the file say what it has to do. On macOS, `fsync` doesn't reach the disk itself. Find out what Rust's `sync_all` calls there, and do the same.
- **`RenameSys` still lacks its native adapter.** Put it in `rename.blood`: `renameatx_np` with `RENAME_EXCL` on macOS, `renameat2` with `RENAME_NOREPLACE` on Linux, both glibc and musl. Declare the symbols in `package.blood`. `src/file_io.rs:43-170` has the Rust. The tests get the service from `red.system.file_io.TestFiles`. If that stands in for the real call today, say so and add a test in a new file that uses the real one.
- **`saver`** works through its queue in order on one worker, as its comments describe. A refused change, a lock that somebody else holds, a full disk and a closed channel each end in an error for the right ticket, and never in a trap or a wait without end. Think about what happens if the worker ends early.
- `Settings.Config` replaces `src/config.rs:2739-2805` and `src/preferences.rs:747`. Read both again. `config.rs:2781` may double `\r`: find out whether it can, tell me the shortest input, and don't copy that.
- The rest of `red.system` is another job at the same time, so its tests still fail.

Look for ways to lose data that the tests don't cover: two editors, a link that changes in between, a folder without write permission, a file on another disk, a leftover temporary file. Add tests for them in new files. Reply with what you found, what a crash can still leave behind, and what differs from the Rust.
