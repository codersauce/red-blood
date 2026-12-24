model: astra
effort: high
kind: translate-unproven
write: red/editor/actions/edits.blood
write: red/editor/actions/lines.blood
write: red/editor/edit/indent.blood
write: red/editor/edit/paste.blood
write: red/editor/edit/shift_lines.blood
write: red/editor/edit/insert_tests.blood
write: red/editor/indentation.blood
write: red/editor/indentation_tests.blood
check: blood check && blood lint red/editor && blood test red/editor -k indentation

# Type, paste and indent

Replace every `todo.port` in `actions/edits.blood`, `actions/lines.blood`, `edit/indent.blood`, `edit/paste.blood`, `edit/shift_lines.blood` and `indentation.blood`. This task includes **improvements 1 and 9** from `IMPROVEMENTS.md`, and nothing else in there: vimlet plans the edits, and these files do what only red knows, such as indentation.

- The indenter reads what changed from the buffer's list of edits, and never compares or copies the whole text.
- `paste_format_range` has to give the same range as the comparison of the whole text in `editor/save.rs`.
- Actions of a later phase (macros, comments, formatting, swapping) report that they aren't ported, as `unported_action` does.

Write `indentation_tests.blood`, which only needs `indentation.blood`: translate the Rust tests in `editor.rs` that are about tab stops, soft tab stops, shifting, rounding, `copyindent` and `preserveindent`, as far as they concern these functions. Write `edit/insert_tests.blood` with random edits that compare `paste_format_range` with the difference between the whole texts.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. `tools/play-recordings --3c` plays red's recordings, and tests the rest once everything is merged. `tools/play-recordings` has to stay at 274 passed and 0 failed.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
