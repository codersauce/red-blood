model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Selecting and scrolling with the mouse

Fill in the bodies in `red/editor/mouse/` from `rust/red/src/editor/mouse.rs`, and connect them: clicks, double and triple clicks, dragging, extending with Shift, scrolling while dragging past the edge, and the order in which parts of the screen get a mouse event. Improvement **7** from `IMPROVEMENTS.md` is in the signatures. Nothing else from there. The handlers for panels (phase 7) and for links in rendered Markdown (phase 8) keep their `todo.port`.

Line numbers in `rust/red/src/editor.rs`, unless another file is named: validate the owner at 14369, then `route_mouse_event` at 14401 to 14599. Press and drag belong at 18489 and 18497, scrolling by time at 9842. The end of a line, going back to Insert mode and `gv` belong at 6440, 18316, 18406, 26218 and `editor/file_vim/bindings.rs:64`. Capture ends at 2555, 5252, 14371 and 14719. The drag of a window divider belongs to another job, which fills in `red/editor/panes/resize.blood`: call its functions only if their bodies are there.

The recordings are those in `red/fixtures/editing.jsonl` with `mouse` in their name, and all of `mouse_selection_detached.jsonl`.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and another session changes `file_vim/` and `actions/` too. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

Play the recordings through `red/editor/recordings/suite.blood`, the way `suite_tests.blood` does, in a test file of your own. That test goes by name or by file and fails if a name is missing.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **Compare every value in the recordings named above.** Count what you compared and assert the count. Never skip a step or loosen a comparison, and never change a recording. If one seems wrong, say so in your reply.
- Also port the unit tests of the Rust by name, where the recordings don't cover them.
- Files stay under 500 lines, functions at about 60. Do not touch files that aren't listed.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
