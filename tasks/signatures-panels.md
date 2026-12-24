model: ada
effort: high
kind: signatures
write: red/ui/info.blood
write: red/ui/input_prompt.blood
write: red/ui/keymap_hints.blood
write: red/ui/messages.blood
write: red/ui/keyboard_shortcuts/
write: red/ui/shortcut_catalog.blood
write: red/ui/statusline_layout/
write: red/ui/dialogs.blood
write: red/ui/package.blood
write: red/commands/
check: blood check && blood lint red/ui && blood lint red/commands && blood test red/commands

# Declare the small panels and the command palette in Blood

Write the types and signatures of the small panels and of the command palette, so that other workers can fill in the bodies file by file. The Rust is `rust/red/src/ui/{info,input_prompt,keymap_hints,messages,keyboard_shortcuts,shortcut_catalog,statusline_layout}.rs`, `command_palette.rs` and `command_completion.rs`. "UI and command palette" and "Small files" in `PLAN.md` decide the files. `red/ui/statusline_layout/` and `red/commands/` have parts from phase 3. This task includes improvements **11**, **12** and **13** from `IMPROVEMENTS.md`, and nothing else in there.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures. That includes the palette's 104 entries with their labels.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.

**Decisions that matter most**

- **Commands are described once (improvement 11).** `red/commands/colon.blood` already has a row for each `:` command. The palette's entries, the labels for key hints and the shortcuts in the palette have to come from one table, not from three that repeat each other. Rust red's order and texts stay exactly as they are, also where the same action has two labels. Say in your reply which rows don't fit the table and why.
- **The palette takes its entries from the user's key bindings,** and plugins add commands in phase 7. Decide what a caller hands over, without `red.commands` depending on `red.editor`.
- **`Dialog`** gets the panels that are dialogs in Rust red. What an action needs from one kind of dialog is a `match` in its caller. The list of keyboard shortcuts isn't a dialog there, so look how the editor owns it.
- **`red.editing.LineField`** holds the search text of the shortcuts, with `SHORTCUTS_FIELD`. `LineField`'s bodies are being written by another job.
- **`red/ui/picker/`, `list.blood`, `row.blood` and `rich_text.blood`** are declared, and other jobs write their bodies right now. Use them, don't change them.
- **`red/ui/fixtures/panels.jsonl`, `key_hints.jsonl` and `shortcuts.jsonl`** are the recordings. `tools/recorder/red_parts/dialogs.rs` says how they were played. Check that your signatures can play them and give every value that a step records.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, a split into jobs that can be done at the same time, with the files and recordings of each, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
