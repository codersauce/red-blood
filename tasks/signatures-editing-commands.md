model: ada
effort: high
kind: signatures
write: red/editor/multi_cursor/
write: red/editor/search/substitute.blood
write: red/editor/edit/comments.blood
write: red/editor/mouse/
write: red/editor/panes/resize.blood
write: red/editor/state/
write: red/editor/package.blood
check: blood check && blood lint red/editor

# Declare multiple cursors, `:s`, comments, the mouse and pane resizing

Write the types and signatures of five parts of the editor, so that other workers can fill in the bodies file by file. The Rust is `rust/red/src/editor/multi_cursor.rs`, `editor/mouse.rs`, and in `rust/red/src/editor.rs` the functions that `PLAN.md` lists under `edit/comments`, `search/substitute` and `panes/resize`. The tables in `PLAN.md` decide the files. This task includes improvements **1**, **6**, **7** and **9** from `IMPROVEMENTS.md` where they touch these parts, and nothing else in there.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- State that these parts keep goes into `red/editor/state/`, next to what belongs with it. New fields have defaults, so nothing that exists today has to change.
- **Don't connect anything.** The arms in `actions/`, the keys in `file_vim/` and `input/`, and the drawing stay as they are, because another session works there. Say in your reply exactly which arm, key or drawing step has to call what, with file and line in the Rust.

**Use what exists**

- `red/editing/multi_selection.blood`, `comment.blood`, `reflow.blood` and `red/editing/window/` have the logic without the editor. `red.editing.LineField` and `red/ui/prompt_buffer/` are for typed text.
- `red/editor/edit/` has replacing text, transactions, registers and marks. `red/editor/search/` has the search.
- `red/fixtures/multi_cursor.jsonl` has 43 recordings, and `mouse_selection_detached.jsonl` and `window_zoom.jsonl` have a few more. The functions have to be reachable by the actions and events in there.
- Substitution with confirmation asks for a key in between, and `:s` in a macro or `:bufdo` doesn't. Look how the editor waits for that key today.
- Mouse events in Rust red reach panels, pickers, window dividers and text in a certain order. Declare that order in one place. Panels come in phase 7 and links in rendered Markdown in phase 8, so they get a `todo.port` of their own.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a split into jobs that can be done at the same time, with the files and recordings of each, what has to be connected afterwards, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
