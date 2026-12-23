model: astra
effort: high
kind: translate-unproven
write: red/editor/scroll/cursor_goal.blood
write: red/editor/scroll/view.blood
write: red/editor/scroll/wrapped.blood
write: red/editor/scroll/targets.blood
write: red/editor/motions/
write: red/editor/actions/motions.blood
write: red/editor/actions/text_motions.blood
write: red/editor/actions/scrolling.blood
write: red/editor/selection.blood
check: blood check && blood lint red/editor

# Scrolling, motions and selections

Replace every `todo.port` of step 3b in the files you may write. This task includes **improvement 8** from `IMPROVEMENTS.md`, and nothing else in there: scrolling and motions ask `line_rows` and `walk_rows` in `red/editor/scroll/rows.blood` for rows, and never lay out a window. Ada fills in that file at the same time. Its comments say what it does, and list for each old loop which walk replaces it.

Look hardest at counts, at the first and last line, at lines longer than the window with and without wrapping, at `scrolloff`, at what happens to the wanted column when a motion crosses short lines, and at the difference between a grapheme's index, a `char`'s index, a byte and a screen column. The signatures say which one they take.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
