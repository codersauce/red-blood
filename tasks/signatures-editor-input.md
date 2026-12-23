model: ada
effort: xhigh
kind: signatures
write: red/editor/
write: red/commands/
write: red/config/
check: blood check && blood lint red/editor && blood lint red/commands && blood lint red/config

# Declare input, search and the command line in Blood

Write the signatures of how `red.editor` handles events, keys, search and `:` commands, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src/editor.rs`, `editor/command_mode.rs`, `editor/edit_batch.rs`, `editor/terminal_input.rs`, `editor/notifications.rs`, `editor/buffer/`, `terminal_input.rs` and `command_completion.rs`. The tables at the end of `PLAN.md` say which function goes into which file. This task includes **improvement 7** and the first part of **improvement 11** from `IMPROVEMENTS.md`, and nothing else in there.

**Files**

- `red/editor/events/`: `process`, `runtime`, `batches`. `red/editor/input/`: `key_actions`, `key_to_action`, `modes`, `enter_mode`. `red/editor/terminal_input`.
- `red/editor/search/`: `matches`, `session`. `red/editor/prompt/`: `commands`, `ex_commands`, `command_line`, `history`. `red/editor/command_mode`.
- `red/editor/actions/`: `search`, `files`, `app`. `red/editor/buffer/`: `actions`, `manager`. `red/editor/notifications/`: `types`, `publish`.
- New, for improvement 11: `colon`, in the package that the plan names.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- `red/editor/state` and the files next to it are declared and reviewed. Follow how they pass groups, answer questions about later phases and note what to paint. If you need another field or note, add it there in the same style, and list it in your reply.
- Leave out what only Helix, Husk or Rust itself needs, and what belongs to later phases, and say so in your reply. Text gets edited from step 3c on.

**Decisions that matter most**

- **`colon` (improvement 11)** has one row per `:` command, with its short forms, and whether it takes a range, a `!` or arguments. It gives an enum value, and one `match` runs it. The order of the checks stays: `:w` and `:q` in scratch buffers, substitutions, ranges and plain line numbers come first. List every name and short form that the four places have today, and where they disagree. A command that isn't ported yet gives the usual message.
- **Batches (improvement 7).** `finish` replaces the three flags that hold paints back, and most of `edit_batch`. Repeated motions and wheel events still get drained before a paint. Say which events may be drained together, and why the cursor ends up where it does today.
- **Keys.** A key goes through dialogs, panels, waiting sequences, counts, the key bindings and vimlet, in today's order. Write that order down once, above one function.
- **Search** in a big file doesn't block typing any longer than today. Say where the time goes.
- **Tests give the time.** No function reads a clock that a test can't set.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
