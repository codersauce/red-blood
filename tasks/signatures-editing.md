model: ada
effort: high
kind: signatures
write: red/editing/
check: blood check && blood lint red/editing

# Declare red's editing layer in Blood

Write every type and function signature of the package `red.editing`, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. "Architecture" and "Which Blood files each big Rust file becomes" in `PLAN.md` decide the packages and files.

**Files, all for phase 3**

- From `window.rs`: `window/types`, `window`, `split`, `manager`, `follow_edits`, `resize`, `arrange`, `navigate`. This task includes the part of **improvement 1** that concerns `window.rs:1573`: `follow_edits` reads the buffer's list of latest edits (`red/text/buffer/edits.blood`) instead of keeping a copy of the text.
- `editing`, `keyboard`, `line_hunks`, `motion`, `register` and `window_types` from the files of the same name.
- Files that `PLAN.md` gives to later phases (`textarea`, `comment`, `multi_selection`, `reflow`, `line_field`) stay out.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives and constants are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/window.rs:1057 split")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away. See `red/system` and `red/text` for how effect rows and linear arguments stay checked.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.

**Decisions that matter most**

- **Windows form a tree of splits.** Rust uses `Box` and changes nodes in place. Blood's `match` can't change what's inside an enum in place. Choose between an arena with ids and moving nodes out and back (see `PORTING.md`), try the better one in a small test program, and say why.
- **Windows hold the document's id,** not an index into a list of buffers, as far as that doesn't change what a session file looks like. Improvement 2 builds on it later. `PLAN.md` says where the ids come from.
- **Sessions save windows and splits.** Keep their JSON exactly.
- **Types shared with `red.config`:** it already declares `Mode` and a few others that belong here, because this package didn't exist yet. `red.config` lies above `red.editing`, so declare them here, name each one in your reply, and I'll have `red.config` use yours. Check that the shapes match.
- **vimlet already does most motions and registers.** Declare only what red's own code still calls, and say what vimlet replaces.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
