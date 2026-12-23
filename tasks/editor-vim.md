model: ada
effort: xhigh
kind: translate-unproven
write: red/editor/file_vim.blood
write: red/editor/file_vim/
write: red/editor/jumps.blood
write: red/editor/marks.blood
check: blood check && blood lint red/editor

# vimlet in the editor, marks and jumps

Replace every `todo.port` of step 3b in the files you may write. The Rust is in `editor/file_vim.rs`, `editor/file_vim/` and at the lines of `editor.rs` that the stubs name. This task includes none of the improvements.

`vimlet/README.md` explains how the engine asks the editor for things, and `pkg/vimlet_host` is a complete small editor around it, which passes vimlet's recordings. Look hardest at the state that has to survive between two keys, at a search in the middle of an operator, at a document that changed or got replaced since, and at the conversion between vimlet's bytes and red's graphemes. Operators and everything that changes text come in step 3c, but moving, visual mode, counts, `f`, `;`, marks, `%` and searches have to work completely.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
