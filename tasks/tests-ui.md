model: astra
effort: high
kind: tests
write: red/ui/recordings_tests.blood
write: red/ui/dialog_tests.blood
write: red/ui/geometry_tests.blood
write: red/ui/icons_tests.blood
write: red/ui/terminal_output_tests.blood
write: red/ui/screens_tests.blood
write: red/ui/render_buffer/render_buffer_tests.blood
write: red/ui/render_buffer/recordings_tests.blood
write: red/ui/action_bar/action_bar_tests.blood
write: red/ui/action_bar/recordings_tests.blood
write: red/ui/confirmation/confirmation_tests.blood
write: red/ui/confirmation/recordings_tests.blood
check: blood check && blood lint red/ui

# Translate the tests for the base of red's user interface

The signatures of `red.ui` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/ui/render_buffer.rs`, `ui/confirmation.rs`, `ui/action_bar.rs`, `ui/geometry.rs`, `ui/dialog.rs`, `ui/icons.rs`, `ui/spinner.rs`, `ui/view.rs` and `terminal_output.rs` that concerns a function declared in Blood. Keep its name as a sentence, its inputs and its expected values. Leave out Helix, and list in your reply what you left out.

**Compare with the recordings** in `red/ui/fixtures`. `tools/recorder/red_parts/ui.rs` shows how each file was recorded, with the inputs and what each field means. The theme is the bundled `red.json`. The tests make the same calls in Blood:

- `grids.jsonl` (80 lines with 12 steps each): random drawing into a small grid, the whole grid after every step, and the changes against the grid before. The inputs are in `with`.
- `action_bars.jsonl`: every width of several bars, what a key's name means as an event, and the menu.
- `confirmations.jsonl` (80): every kind of confirmation in four sizes, with random keys, clicks and resizes. Rust's `handle_event` answers `null` where ours says `Unhandled`. Rust's clock runs, ours gets passed in, so call `early` with 0 ms and everything else after 360 ms.
- `cursors.jsonl`: the exact bytes.
- `popups.jsonl` (300): where a popup goes, and the small functions of a rectangle.
- Every test checks how many lines and answers it has compared, so that an empty file can't pass. A comparison that fails says which line, step and field differ. For a screen, show both rows that differ.

**Improvement 12** has no Rust tests: `Dialog` passes each shared call on to the right kind, and the action menu opens above a dialog, returns the chosen action to it and closes without losing its state. Write a few tests for that.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand.
- Use `red/text/buffer/recordings_tests.blood` as a model. Put shared helpers in one place, such as the one that turns a grid into the recorded form. Test files should read well, too, and stay under 500 lines.
- If a signature makes a test impossible, don't change it. Say so in your reply.
