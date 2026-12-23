model: astra
effort: high
kind: translate-unproven
write: red/editor/rendering/statusline/
write: red/editor/rendering/commandline.blood
write: red/editor/rendering/splash.blood
write: red/editor/rendering/window_bar.blood
write: red/editor/rendering/dialog.blood
check: blood check && blood lint red/editor

# Draw the status line, command line, splash and dialogs

Replace every `todo.port` of step 3b in the files you may write. Drawing changes nothing. It reads the settled state and the prepared `Frame`, and writes into a `RenderBuffer`. This task includes **improvement 7** from `IMPROVEMENTS.md`, and nothing else in there. The recordings compare every cell with its colors and attributes, so follow the Rust's order of layers and its rules for mixing styles exactly.

The status line shows the branch from `.git/HEAD`, also in a worktree and with a detached commit. Counts of changed lines need a program and come in phase 4. Look hardest at how sections shrink and disappear when the window gets narrow, at names with wide characters, at every setting of the status line in `red.config`, and at messages that are longer than the line.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
