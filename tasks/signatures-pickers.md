model: ada
effort: high
kind: signatures
write: red/ui/picker/
write: red/ui/file_picker/
write: red/ui/list.blood
write: red/ui/row.blood
write: red/ui/rich_text.blood
write: red/ui/pointer.blood
write: red/ui/list_filter.blood
write: red/ui/dialogs.blood
write: red/ui/dialog.blood
write: red/ui/view.blood
write: red/ui/package.blood
write: red/assets/plugin_contract/
write: red/assets/package.blood
check: blood check && blood lint red/ui && blood lint red/assets

# Declare red's pickers in Blood

Write the types and signatures of the pickers, so that other workers can fill in the bodies file by file: the list with its search field, columns, preview and icons, the picker for files, and the theme browser with its settings. The Rust is `rust/red/src/ui/picker.rs` (4,426 lines without tests), `ui/picker/themes.rs`, `ui/picker_items.rs`, `ui/picker_matching.rs`, `ui/file_picker.rs` with `index.rs` and `search.rs`, `ui/list.rs`, `ui/row.rs`, `ui/rich_text.rs`, `ui/pointer.rs` and `plugin_contract/{dialogs,location}.rs`. "UI and command palette" and "Small files" in `PLAN.md` decide the files. This task includes improvements **6** (only where `PLAN.md` names it for these files), **12** and **13** from `IMPROVEMENTS.md`, and nothing else in there.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures. That includes the tables of file icons and kinds.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- Find out who uses each function in the rest of red before you decide what's public. Plugins open pickers too, in phase 7. Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.
- What works today keeps working: `Dialog` already has the confirmation and the action menu.

**Decisions that matter most**

- **The same results in the same order as Rust red.** That's how phase 4 gets judged. Matching uses `pkg/skim`. An enum names the ways to score a match, instead of the stored closure in `ui/picker.rs:61`. Name the sort keys in order, and what decides a tie.
- **`list_filter` (improvement 13)** serves pickers and, in phase 6, completion. It remembers eight earlier searches and uses several threads from 1,024 entries on. Typing has to stay fast with 100,000 files, so say which text gets copied per key.
- **Files get listed and searched in the background** (`file_picker/index`, `search`). Decide who owns the tasks, how they get cancelled when the picker closes, and how results reach the editor's loop without waking it up needlessly. `red/system/children` and `red/editor/state/services.blood` show how the port does that today. The walk through the project's files is `red.search`, and `red/system/workspace_paths` comes in a job of its own.
- **The preview reads files.** It may not hold up a key, and closing the picker has to end it. Highlighting it comes with `red.syntax`. Keep the place for it clear, but `red.ui` must not depend on more than it needs.
- **`Dialog`** gets the picker, the file picker, the theme browser and the theme settings. What an action needs from one kind of dialog is a `match` in its caller.
- **`line_field`** belongs to a job that runs at the same time, and I'll merge it before yours. Declare the picker's query as a type of your own, with a note, and say where `line_field` replaces it.
- **`red/ui/fixtures/pickers.jsonl`** has 170 recorded sessions, and `panels.jsonl` those of the theme dialogs. `tools/recorder/red_parts/dialogs.rs` says how they were played. Check that your signatures can play them and give every value that a step records.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, a split into jobs that can be done at the same time, with the files and recordings of each, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
