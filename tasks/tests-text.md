model: astra
effort: high
kind: tests
write: red/text/recordings_tests.blood
write: red/text/unicode_utils_tests.blood
write: red/text/text_layout_tests.blood
write: red/text/indent_tests.blood
write: red/text/text_position_tests.blood
write: red/text/undo/undo_tests.blood
write: red/text/buffer/buffer_tests.blood
write: red/text/buffer/disk_tests.blood
write: red/text/buffer/edits_tests.blood
write: red/text/buffer/recordings_tests.blood
write: red/text/undo/recordings_tests.blood
check: blood check && blood lint red/text

# Translate the tests for red's text layer

The signatures of `red.text` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/buffer.rs`, `buffer/directory.rs`, `buffer/history.rs`, `undo.rs`, `unicode_utils.rs`, `unicode_utils/edits.rs`, `text_layout.rs`, `text_position.rs`, `tab_stops.rs` and `indent.rs` that concerns a function declared in Blood. Keep its name as a sentence, its inputs and its expected values. Leave out Helix, and list in your reply what you left out. One Rust test, `sparse_regex_matches…` or its neighbours, may expect a line to end at `\r`, VT, FF, NEL, U+2028 or U+2029. In the port only `\n` ends a line (improvement 32). Leave out exactly those parts, and list them.

**Compare with the recordings** in `red/text/fixtures`. `tools/recorder/red_parts/text.rs` shows how each file was recorded, with the texts and what each field means. The tests make the same calls in Blood:

- `units.jsonl` (24 lines), `tab_stops.jsonl` (7), `layouts.jsonl` (480): `unicode_utils`, `text_position`, `indent`, `tab_stops` and `text_layout`.
- `buffers.jsonl` (16) and `edits.jsonl` (16): reading, positions, words, searches and raw edits. An answer `"panics"` means that Rust red ends there. Skip it, and check that it only occurs in rows past the last line.
- `histories.jsonl` (40): replay the same random edits, undos, redos, branches and saves, and compare the state after every step, then the tree. `saved` is the exact JSON that sessions keep. Read it with the port, write it again, and expect the same text, apart from the order inside `branch_selection`.
- Every test checks how many lines and answers it has compared, so that an empty file can't pass.

**Improvement 1** has no Rust tests. `edits_tests` replays the random edits of `histories.jsonl` and checks after each step that applying `edits_since` to the text of an earlier revision gives the text of now, that both limits hold, and that a list that doesn't go back far enough says so. Undo, reload and generated text are included.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand.
- Use `red/theme/recordings_tests.blood` as a model. Files go into temporary folders. Put shared helpers in one place. Test files should read well, too, and stay under 500 lines.
- If a signature makes a test impossible, don't change it. Say so in your reply.
- A comparison that fails should say which line and field differ, and in what.
- If you need C calls in tests, say so instead of changing `package.blood`.
