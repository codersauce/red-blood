model: ada
effort: xhigh
kind: signatures
write: red/text/
check: blood check && blood lint red/text

# Declare red's text layer in Blood

Write every type and function signature of the package `red.text`, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. "Architecture" and "Which Blood files each big Rust file becomes" in `PLAN.md` decide the packages and files. This task includes **improvements 1 and 32** from `IMPROVEMENTS.md`, and nothing else in there.

**Files**

- From `buffer.rs`: `buffer/buffer`, `reading`, `regex`, `disk`, `editing`, `positions`, `words`. From `buffer/directory.rs` and `buffer/history.rs`: the same names.
- New, for improvement 1: `buffer/edits`.
- From `undo.rs`: `undo/types`, `history`, `validate`, `branches`, `revert`.
- `indent`, `tab_stops`, `text_layout`, `text_position`, `unicode_utils`, and `unicode_utils/edits`.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives and constants are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/undo.rs:441 record_replace")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away. See `red/system` for how effect rows and linear arguments stay checked.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.
- Saving and loading use `red.system`. `:w` writes into the existing file (`buffer.rs:862`), and `red.system.save` isn't for that.

**Decisions that matter most**

- **Only the buffer can change its text (improvement 1).** Every way to change it goes through as few functions as possible, and each adds to the list of latest edits. `edits_since(revision)` returns them, or nothing if the list doesn't go back that far. Read all users that the improvement names, and `lsp/` and the crash journal in `PLAN.md` ("Phases", 3d), to find out what an entry has to hold: byte ranges, characters, lines, the inserted and the removed text. Limit the list by count and by bytes, and say why you chose the limits. Undo, reload and replacing the whole text are edits too. Don't let the undo tree and this list copy the same text twice if it can be avoided cheaply.
- **Reading must stay cheap.** `rope` gives borrowed slices. Where the Rust returns a `String` for every line it draws, offer a borrowed form, and keep an owned one only where a caller needs it. `.clone()` of a `Rope` copies everything, unlike in Ropey. Find every place in red that clones `buffer.contents` or a `Buffer`, and say what each should do instead.
- **Only a line feed ends a line (improvement 32),** and a `\r` right before it belongs to the ending. Put that in one helper for a line without its ending, and use it everywhere. The file's own line endings must survive editing and saving as they do today.
- **Undo is a tree** that gets saved in sessions and in history files. Keep its JSON exactly, because both versions read the same files. Blood's automatic JSON may differ from serde's, so check each type.
- **Positions:** bytes, characters, UTF-16 units, graphemes and screen columns get mixed up easily. The Rust uses `usize` for all. Say in names or comments which one is meant. Use wrapper types only where they don't make callers clumsy.
- **Unicode:** use `pkg/unicode`, `pkg/wrap` and `std.text` for widths, graphemes and line breaking. Read their READMEs before you declare anything that they already do.
- **Errors keep red's texts,** because the user sees them.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
