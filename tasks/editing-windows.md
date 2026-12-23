model: astra
effort: high
kind: translate
write: red/editing/window/arrange.blood
write: red/editing/window/manager.blood
write: red/editing/window/navigate.blood
write: red/editing/window/resize.blood
write: red/editing/window/split.blood
write: red/editing/window/types.blood
write: red/editing/window/window.blood
check: blood check && blood lint red/editing && blood test red/editing -k red.editing.window

# Port red's windows and splits

Replace every `todo.port` in the files above with the code of the Rust lines it names, in `rust/red/src/window.rs`. The signatures and tests are finished. `red/editing/fixtures/windows.jsonl` has 60 random sessions of 40 commands each, with the whole layout and the exact session JSON after every step.

- **`follow_edits.blood` is another job,** because it needs the text buffer. Its two or three tests still fail, and that's fine, but nothing else may.
- **The tree is an arena.** `windows` holds exactly one window per leaf, in depth-first order. Keep that in one place that every structural change goes through, and check it with an assertion in tests. Detached slots get reused.
- **Session JSON is exact:** names, order of fields, omitted fields, `f32` as serde writes it, and the aliases it reads. A damaged session gives an error, never a trap, also with a tree nested thousands of levels deep.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. There are no improvements in this task. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
