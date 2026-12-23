model: ada
effort: xhigh
kind: signatures
write: red/config/
check: blood check && blood lint red/config

# Declare red's config layer in Blood

Write every type and function signature of the package `red.config`, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. "Architecture" (read "Actions" too) and "Which Blood files each big Rust file becomes" in `PLAN.md` decide the packages and files. This task includes **improvement 10** from `IMPROVEMENTS.md`, and nothing else in there. Improvement 7 replaces parts of `action.rs` later, so leave out what it replaces (`edit_batch.rs` and the lists of action kinds) unless `red.config` itself needs it.

**Files**

- From `action.rs`: `action/action`, and one file for each family: `motions`, `text_motions`, `scrolling`, `edits`, `lines`, `search`, `files`, `windows`, `app`, `multi_cursor`, `pickers`, `messages`, `language`, `completion`, `plugins`, `markdown`, `agent`, `onboarding`. All families are declared now, although some only get used in later phases, because a config may name any action.
- `action/keys`, from the file `PLAN.md` gives for it.
- From `config.rs`: `diagnostics`, `schema/config`, `schema/features`, `schema/editing`, `schema/language`, `load`, `user_values`, `keymap`, `merge`, `locate`. `write` comes in phase 4. `schema_paths` is replaced by `schema/names` (improvement 10).
- From `notification.rs`: `notification/message`, `notice`, `center`. And `command`, `config_override`, `editing_model`.

**Rules**

- Every type with its fields, variants, defaults and doc comments, public or not. Derives, defaults, constants and tables are finished code, not signatures. Names in configs, plugins and sessions stay exactly the same, including all serde renames and aliases.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/config.rs:2316 merge")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away. See `red/system` for how effect rows and linear arguments stay checked.
- Find out who uses each function in the rest of red before you decide what's public. Leave out Helix mode and Husk. If a config asks for them, red has to say that this version doesn't have them, instead of failing in a confusing way.
- A type that belongs to a package above `red.config` in the table in "Packages" comes from there. If the Rust config uses a type from a package below it, such as `red.lsp`'s or `red.ui`'s, declare the settings part here and say so in your reply.

**Decisions that matter most**

- **Actions are data.** They come from TOML, from plugins as JSON, and are saved in sessions, always in serde's form: `"MoveUp"` or `{"EnterMode":"Insert"}`. Blood's automatic JSON writes the second one differently. Find the smallest way to give 447 variants serde's exact form without writing each name twice, such as a small generated table, a derive, or a macro if Blood has one. Try it in a small test program before you decide. Unknown names need serde's error text, because red shows it.
- **An action must be cheap to compare and to look up,** because every key does that. Every key also copies the table of key bindings today (`editor.rs:17102, 17314`). A lookup should borrow it.
- **Settings are described once (improvement 10).** Read `pkg/fields/README.md`. The names come from the types, `schema/names` only adds the few that no type has, and the config gets decoded once. Keep the order of the names. A wrong value only loses that value, with the same message as today, and the rest of the config still counts. Find out in a small test program how to do that with Blood's TOML package, and say what you rejected.
- **Messages keep red's texts,** including TOML's and serde's, as far as the user sees them. If a text can't be kept without copying a parser, say which.
- **Clocks and files:** notifications have times. Functions that only compute should take the time as an argument.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
