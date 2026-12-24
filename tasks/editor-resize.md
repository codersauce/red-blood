model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Resizing windows with keys and the mouse

Fill in the bodies of `red/editor/panes/resize.blood` from `rust/red/src/editor.rs`, and connect them: dragging a divider, the mode for resizing with `hjkl` and the arrow keys, resizing in a direction, and balancing. Nothing from `IMPROVEMENTS.md` applies. Dividers of panels come in phase 7, so for them the functions only have to compile and find none.

Line numbers in `rust/red/src/editor.rs`, unless another file is named: capture, movement, resizing and balancing belong at 22477 to 22528, `hjkl`, arrows, Escape and Enter at 14489 and 14692, the mouse on a divider at 14534, and ending a drag at 14417. Captures end with zoom, a new size and lost focus, at 5118 to 5159, 5255 and 14721, and don't get batched with the wheel at 12114. A captured divider is highlighted in `editor/rendering.rs:1469` and 2811, and the status line shows `RESIZE` at 4270.

The recordings are those in `red/fixtures/` with `resize` or `divider` in their name, and all of `window_zoom.jsonl`.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and another session changes `file_vim/` and `actions/` too. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

Play the recordings through `red/editor/recordings/suite.blood`, the way `suite_tests.blood` does, in a test file of your own. That test goes by name or by file and fails if a name is missing.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **Compare every value in the recordings named above.** Count what you compared and assert the count. Never skip a step or loosen a comparison, and never change a recording. If one seems wrong, say so in your reply.
- Also port the unit tests of the Rust by name, where the recordings don't cover them.
- Files stay under 500 lines, functions at about 60. Do not touch files that aren't listed.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
