model: ada
effort: xhigh
kind: signatures
write: red/editor/
check: blood check && blood lint red/editor

# Declare layout, scrolling and motions in Blood

Write the signatures of how `red.editor` lays out lines, scrolls and moves, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src/editor.rs`, `editor/display_layout.rs`, `editor/file_vim.rs` and `editor/file_vim/`. The tables at the end of `PLAN.md` say which function goes into which file. This task includes **improvement 8** from `IMPROVEMENTS.md`, and nothing else in there.

**Files** in `red/editor/`

- `display_layout/`: `options`, `segment`, `layout`, `lines`, `wrap`. Images, inline comments and concealment come later.
- `scroll/`: `rows` (new, improvement 8), `cursor_goal`, `screen_lines`, `view`, `wrapped`, `targets`.
- `motions/`: `ranges`, `move_to`, `matchit`. `jumps`, `marks`, `selection`, `panes/focus`, `panes/layout`.
- `actions/`: `motions`, `text_motions`, `scrolling`, `windows`.
- `file_vim` and `file_vim/`: `bindings`, `number`, `targets`, and of `apply` what moving needs.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- `red/editor/state` and the files next to it are declared and reviewed. Follow how they pass groups, answer questions about later phases and note what to paint. If you need another field or note, add it there in the same style, and list it in your reply.
- Leave out what only Helix, Husk or Rust itself needs, and what belongs to later phases, and say so in your reply. Text gets edited from step 3c on.

**Decisions that matter most**

- **Rows of a line (improvement 8).** An enum has the four kinds of rows, text, table, image and block, and starts with text. One function makes the rows of a line and remembers them until the line or the width changes. One walker moves by a number of rows, or counts them. Go through the eleven loops that scroll row by row, and show for each how the walker replaces it. The behaviors under "Keep" stay, and so does every difference between two loops that a user can see. Decide what the cache's key is, what drops an entry, and how much memory it may take with a line of 100 MB.
- **Nothing lays out a whole window to move the cursor.** Give the number of lines laid out for a Ctrl-D in a window with 50 rows, today and in your design.
- **Vim motions** go through `vimlet` as in the Rust, with `file_vim` as the adapter. Read `vimlet`'s README. Commands that change text stay out, but the adapter needs a place for them.
- **Splits and focus** use `red.editing.window`, which is finished.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
