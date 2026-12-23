model: ada
effort: xhigh
kind: translate-unproven
write: red/editor/rendering/frame.blood
write: red/editor/rendering/motion.blood
write: red/editor/rendering/cursor.blood
write: red/editor/terminal_state.blood
check: blood check && blood lint red/editor

# Compose frames, plan what to paint, and commit

Replace every `todo.port` of step 3b in the files you may write. Drawing changes nothing. It reads the settled state and the prepared `Frame`, and writes into a `RenderBuffer`. This task includes **improvement 7** from `IMPROVEMENTS.md`, and nothing else in there. The recordings compare every cell with its colors and attributes, so follow the Rust's order of layers and its rules for mixing styles exactly.

The plan names the rows that can differ, and must never miss one: painting them has to give the same grid as painting everything. Go through each action of step 3b and each kind of `Damage`, and look for a row that the plan would miss, such as the old cursor line, both rows of a bracket pair, relative numbers, a wrapped line that got shorter, or a message that goes away. If you're not sure, paint more. Then make the common keys cheap: moving the cursor paints a few rows and allocates next to nothing. After a failed write the next frame repaints everything.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
