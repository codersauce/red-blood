model: astra
effort: high
kind: tests
write: red/plugin/filesystem/braces_tests.blood
write: red/plugin/filesystem/remove_tests.blood
write: red/plugin/filesystem/transfer_tests.blood
write: red/plugin/filesystem/recordings_tests.blood
write: red/plugin/filesystem/testing.blood
write: red/plugin/document_symbols_tests.blood
write: red/plugin/metadata_tests.blood
check: blood check && blood lint red/plugin

# Translate the tests for the file operations, symbols and metadata of red's plugins

The signatures of `red.plugin.filesystem`, `red/plugin/document_symbols.blood` and `red/plugin/metadata.blood` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/plugin/filesystem.rs`, `plugin/document_symbols.rs` and `plugin/metadata.rs`. Keep its name as a sentence, its inputs and its expected values. A Rust test that hands `remove_selection` a closure for the removal gets a `Trash` or `Fs` layer in Blood that does the same.

**Compare with the recording** `red/plugin/fixtures/files.jsonl`: 866 file operations, each in a fresh folder. `tools/recorder/red_parts/plugins/files.rs` shows how it was recorded:

- `build` makes the folder. The workspace root is its subfolder `work`. Write the same function in Blood, with the same links, hard link and permissions.
- `OPEN` lists the files that are open in the editor. Every path is below the folder. `{root}` in the recording stands for the folder's canonical path, and `/.tmp{random}` for the name of a temporary file.
- Compare `payload`, `renames`, `removals` and `after`, which is the whole folder after the operation. A time in the payload is recorded as `"a time"`: check that it's a number, then replace it.
- **Nothing may ever reach the user's trash.** Use a `Trash` layer for the tests that fails the test when anything gets moved. Its `undo_supported` answers `false`, as on the Mac that recorded this.
- Error texts of the operating system come from Rust, such as `No such file or directory (os error 2)`. They have to match exactly, unless the recording holds `{random}`.
- Each case uses its own folder from `std.testing` or as other tests in this repo make temporary folders, and removes it afterwards, also when a case fails. `work/locked` has mode 555, so make it writable first.
- The test counts its cases, so that an empty file can't pass. A failure names the line, the operation and the field.
- Split the cases over several `test` blocks, by the kind of operation, so that they run at the same time and none takes more than a few seconds.

**Rules**

- This includes no improvement from `IMPROVEMENTS.md`.
- Expected values come from the Rust tests or the recordings, never worked out by hand.
- Use `red/text/buffer/recordings_tests.blood` as a model. Put shared helpers in `red/plugin/filesystem/testing.blood`. Test files should read well, too, and stay under 500 lines.
- If a signature makes a test impossible, don't change it. Say so in your reply.
- Use only this project, `rust/red`, `rust/vimlet` and Blood's own documentation. Don't look for other ports of red.
