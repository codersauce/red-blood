model: astra
effort: high
kind: tests
write: red/system/file_io_tests.blood
write: red/system/framing_tests.blood
write: red/system/logger_tests.blood
write: red/system/perf_tests.blood
write: red/system/private_storage_tests.blood
write: red/system/publication_tests.blood
write: red/system/utils_tests.blood
write: red/system/workspace_access_tests.blood
write: red/system/clipboard/clipboard_tests.blood
write: red/system/save/write_tests.blood
write: red/system/save/saver_tests.blood
check: blood check && blood lint red/system

# Translate the tests for red's system layer

The signatures of `red.system` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/file_io.rs`, `framing.rs`, `logger.rs`, `perf.rs`, `private_storage.rs`, `publication.rs`, `utils.rs`, `workspace_access.rs`, `clipboard.rs` and `clipboard/transport.rs` that concerns a function declared in Blood. Look in `rust/red/tests/` too. Keep its name as a sentence, its inputs and its expected values. Leave out tests for Windows, and list them in your reply. Leave out a file above if there's nothing to test for it.

**Add tests for improvement 4,** which has no Rust tests. Read its entry in `IMPROVEMENTS.md`, and the comments in `red/system/save/`.

- `write_tests`: for new and existing files, both kinds of permissions, replacing and not replacing, links as the last part of the path (the file it points to stays untouched), a size limit, and a folder that doesn't exist. A failed write leaves the old file complete and no temporary file behind.
- **A crash at every step:** `write_observed` has a checkpoint after each step. A child program stops itself there, as a crash would (`std.os` has an exit that skips all clean-up, or send itself a kill signal). Afterwards the file holds the complete old or the complete new text. Go on until a run reaches the end, and check that every step was hit.
- `saver_tests`: jobs finish in order, `wait` gives the error of its own ticket, `wait_all` the rest in order, `finish` waits for everything, two savers changing different settings in the same file keep both changes, a refused change leaves the file alone, `Settings.Config` follows a link and keeps permissions and `\r\n`, and `Settings.Preferences` refuses a link.

**Rules**

- Expected values come from the Rust tests, or directly from the rules above and the comments in the code. If something is unclear, leave the test out and say so.
- Files go into a temporary folder that the test removes. Never touch the home folder, the real clipboard or a file named `red.log` in the project.
- Use `pkg/trash` and `red/search` for how tests make temporary folders. Look at how `pkg/clipboard`'s tests stand in for its services. Put shared helpers in one place. Test files should read well, too.
- If a signature makes a test impossible, don't change it. Say so in your reply.
- Tests that start many programs or threads should finish within a few seconds.
