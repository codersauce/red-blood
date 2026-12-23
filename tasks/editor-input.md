model: astra
effort: high
kind: translate-unproven
write: red/editor/events/
write: red/editor/input/
write: red/editor/actions/dispatch.blood
write: red/editor/actions/execute.blood
write: red/editor/terminal_input.blood
check: blood check && blood lint red/editor

# Events, keys and the main path of an action

Replace every `todo.port` of step 3b in the files you may write. This is the path that every key takes: `process_editor_event`, `handle_event_with_runtime`, the key bindings, `execute`, the action's own code, and `finish`. This task includes **improvement 7** from `IMPROVEMENTS.md`, and nothing else in there.

- `finish` runs after every action, also after an early return and an error, and does what about 370 calls to `self.render` and three flags do in the Rust. The comments in `events/finish.blood` list the order. Go through the Rust's tail after an action line by line, and keep that order.
- The functions and matches that decide where a key goes keep the order of `handle_event_with_runtime` in the Rust. Split the long functions into named steps in that order.
- A test plays each input alone and paints after it. The program drains repeated motions and wheel events first. Both have to end in the same state.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
