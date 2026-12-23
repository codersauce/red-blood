model: astra
effort: high
kind: translate-unproven
write: red/editor/search/
write: red/editor/actions/search.blood
check: blood check && blood lint red/editor

# Searching in a file

Replace every `todo.port` of step 3b in the files you may write: `/` and `?` with their preview, `n`, `N`, `*`, history, highlights and the message at a wrap. This task includes none of the improvements.

Look hardest at when the cursor and view go back to where the search began, at smart case, at patterns that match nothing or an empty text, at the search history, and at the limits that keep typing fast in big files. Measure one key press of a search in a file of 100 MB, and compare with Rust red's numbers if `RESEARCH.md` has them.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
