model: astra
effort: high
kind: tests
write: red/editing/recordings_tests.blood
write: red/editing/line_hunks_tests.blood
write: red/editing/motion_tests.blood
write: red/editing/keyboard_tests.blood
write: red/editing/register_tests.blood
write: red/editing/window/window_tests.blood
write: red/editing/window/split_tests.blood
write: red/editing/window/arrange_tests.blood
write: red/editing/window/navigate_tests.blood
write: red/editing/window/follow_edits_tests.blood
write: red/editing/window/recordings_tests.blood
check: blood check && blood lint red/editing

# Translate the tests for red's editing layer

The signatures of `red.editing` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/window.rs`, `editing/line_hunks.rs`, `editing/motion.rs`, `editing/register.rs`, `keyboard.rs` and `window_types.rs` that concerns a function declared in Blood. Keep its name as a sentence, its inputs and its expected values. Leave out Helix (transpose and swap, too), and list in your reply what you left out.

**Compare with the recordings** in `red/editing/fixtures`. `tools/recorder/red_parts/editing.rs` shows how each file was recorded, with the inputs and what each field means. The tests make the same calls in Blood:

- `windows.jsonl` (60 lines with 40 steps each): random splits, moves, resizes, drags and closes, with the whole layout, 8 points on the screen, the neighbours in all four directions and the exact JSON of the session after every step. `random` in the recorder isn't needed: the inputs are in `with`, except for what the recorder sets in the active window after each step (`vtop`, `cx`, `wrap`, `scroll_lines`). Take those from `saved`, which holds them.
- `follow_edits.jsonl` (400): windows on one text while it changes. The port takes the edits from the buffer (improvement 1), so the test makes them through a transaction of the buffer and calls `track_views` before and `adjust_views` after. The recorded `after` has to match exactly.
- `hunks.jsonl` (400): `line_hunks`, `map_line`, `changed_span`, `anchor_edits` and `unified_diff`.
- `motions.jsonl` (8 texts): every motion from every position. Only functions declared in Blood.
- Every test checks how many lines and answers it has compared, so that an empty file can't pass. A comparison that fails says which line, step and field differ, and in what.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand.
- Use `red/text/buffer/recordings_tests.blood` as a model. Put shared helpers in one place. Test files should read well, too, and stay under 500 lines.
- If a signature makes a test impossible, don't change it. Say so in your reply.
