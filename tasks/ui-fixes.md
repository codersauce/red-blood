model: astra
effort: high
kind: translate
write: red/ui/render_buffer/
write: red/ui/dialog.blood
write: red/ui/confirmation/
write: red/ui/terminal_output.blood
check: blood check && blood lint red/ui && blood test red/ui

# Fix what a review found in the UI

A review compared `red/ui` with the Rust. Fix these. No improvement is included beyond those that are already in.

1. **Comparing two equal frames** of 200 by 60 cells takes 23 to 45 µs, and the target is 20 µs. Look at how cells are laid out and compared, for example a fast check of a whole row before cells. Measure before and after with a release build, for ASCII and for one wide character in each row. Don't make painting slower.
2. **`dump_diff`** shows the cell of the grid it's called on. Rust shows the one that the change carries (`src/ui/render_buffer.rs:448`). Changes hold only positions here, so it needs the new grid. Fix the signature and its callers in the files you may write.
3. **A dialog at an extreme position** ends the program at `red/ui/dialog.blood:125`, because `y + height - 1` overflows. Nothing outside the grid is drawn.
4. **Reading a cursor's position** at `red/ui/terminal_output.blood:62` reads a list of any length before it refuses it. Stop at the third number.
5. `ConfirmationTarget` and the delay for arming belong in `confirmation/dialog.blood`, the only file that uses them.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
