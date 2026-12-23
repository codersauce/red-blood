model: astra
effort: high
kind: translate-unproven
write: red/editor/state/
write: red/editor/documents/
write: red/editor/windows.blood
write: red/editor/panes/
write: red/editor/actions/windows.blood
write: red/editor/buffer/
write: red/editor/languages/
write: red/editor/themes.blood
write: red/editor/notices.blood
write: red/editor/notifications/
write: red/editor/session/
check: blood check && blood lint red/editor

# Open documents, windows, splits and messages

Replace every `todo.port` of step 3b in the files you may write: open buffers and visits, the active window, focus, splits, zoom, filetypes, themes, messages, and whether red may quit. This task includes **improvement 7** as far as the comments name it, and nothing else from `IMPROVEMENTS.md`.

Look hardest at what happens to indexes and remembered positions when a buffer or window closes, and at one buffer in two windows. The position of a window's own view and that of its buffer are two different things, and Rust red updates them in a certain order.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
