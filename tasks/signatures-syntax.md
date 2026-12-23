model: ada
effort: high
kind: signatures
write: red/syntax/
write: red/language/
check: blood check && blood lint red/syntax red/language

# Declare what red knows about each language

Write the type and function signatures of the parts of `red.syntax` and `red.language` that phase 3 needs, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. "Architecture" and "Which Blood files each big Rust file becomes" in `PLAN.md` decide the packages and files. This task has no improvements from `IMPROVEMENTS.md`, but number 6 follows later, so nothing here should compile grammars or own a parser.

**Files**

- From `highlighter.rs`: `highlighter/types`, `highlighter/registry`, `highlighter/registry_lookup`, `highlighter/definitions`, and the constants of `highlighter/queries`. These only know languages: names, aliases, file names, extensions, first lines and where the queries are. No tree-sitter yet.
- From `matchit.rs`: `matchit/brackets`, `matchit/document`, `matchit/groups`, `matchit/tokens`, `matchit/pairs`.
- From `language.rs` and the file `PLAN.md` names for it: `red/language/language` and `red/language/detection`.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures. Bundled queries belong to `red.assets` or next to the code as in `red/assets/bundled`. Say what's missing there, don't copy files.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/matchit.rs:431 groups")`. Bodies of up to three lines can be ported right away. See `red/system` and `red/text` for how effect rows and linear arguments stay checked.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.
- `red.filetype` already detects file types. `red.config` declares the settings for languages. Use both.
- **`matchit` runs for every drawn frame** (see "Small ones" in `IMPROVEMENTS.md`, `matchit.rs:89`). It must be able to read only the lines around the cursor from a borrowed rope, even if the first version of the body reads as much as the Rust does.
- Only `\n` ends a line (improvement 32).

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
