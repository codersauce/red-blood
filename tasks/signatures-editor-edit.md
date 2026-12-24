model: ada
effort: xhigh
kind: signatures
write: red/editor/state/
write: red/editor/edit/
write: red/editor/repeat/
write: red/editor/file_vim/
write: red/editor/input/
write: red/editor/events/
write: red/editor/actions/dispatch.blood
write: red/editor/actions/execute.blood
write: red/editor/actions/edits.blood
write: red/editor/actions/lines.blood
write: red/editor/actions/app.blood
write: red/editor/documents/buffers.blood
write: red/editor/documents/changes.blood
write: red/editor/construct.blood
write: red/editor/edit_history.blood
write: red/editor/indentation.blood
write: red/editor/marks.blood
write: red/editor/jumps.blood
write: red/editor/windows.blood
write: red/editor/recordings/
write: red/config/action/facts.blood
check: blood check && blood lint red/editor && blood lint red/config

# Declare how the editor changes text (step 3c)

Extend `red.editor` so that it can edit: insert mode, operators, registers, the system clipboard, paste, indentation, undo and redo with the undo tree, and dot repeat. Write types and signatures, so that other workers can fill in the bodies file by file. The Rust is `rust/red/src/editor.rs`, `rust/red/src/editor/edit_history.rs`, `edit_batch.rs`, `indentation.rs` and `file_vim/`. "The editor", "Actions" and "Text" in `PLAN.md`, and the rows `edit/...`, `repeat/...`, `documents/changes`, `actions/edits` and `actions/lines` under "Which Blood files each big Rust file becomes" decide the shape and the files. Macros, substitute, multiple cursors, comments, reflow and shell commands belong to phase 4, and highlighting to phase 5.

This task includes these improvements from `IMPROVEMENTS.md`, and nothing else in there:

- **1, a list of latest edits.** `red.text.buffer` already has it. Vimlet's outcome, the indenter, format on paste, anchors and the window tracker read it instead of copying and comparing the text. Say for each who takes a hold, and who gives it back on an error.
- **2, an edit names its document.** One function edits any open document. Nobody switches the window to a file just to change it.
- **7, one finish step.** Publishing an edit, moving views in other windows, clearing caches and noting damage happen once per action. A repeat with a count, dot and undo keep their one transaction. The comment in `actions/execute.blood` about 3c says where this joins.
- **9, all Vim commands run through vimlet.** Go through every action in `Edits` and `Lines` and the parts of `edit_batch.rs`. For each, say in a table in your reply whether vimlet has the command, and which. If so, the older code doesn't get ported: `edit/blocks`, `edit/transform` and `edit/paste` keep only what no vimlet command can do. Where the older code gives another result, name the shortest example with both results. The user decides those.

**Files**

- `red/editor/state/`: registers get a group of their own. Insert state, semantic changes and block replay join `Input` or `Changes`. The linear clipboard provider is a service of the host, as `state/services.blood` says. Its worker mustn't hold up a key longer than Rust red does.
- `edit/`: `transactions`, `anchors`, `replace_range`, `positions`, `registers`, `system_clipboard`, `paste`, `indent`, `shift_lines`, `tab_settings`, and `transform` or `blocks` if improvement 9 leaves anything.
- `repeat/record`, `repeat/replay`, `edit_history`, `indentation`, `documents/changes`, `actions/edits`, `actions/lines`.
- `file_vim/apply` and `file_vim/number` get the branches that say `editing_not_ported` today.
- `recordings/`: the player already reads registers and changed texts. Say what it needs in order to play them, such as a clipboard that stays in memory. `choose.blood` gets a second question, "does this belong to 3c?", next to the one for 3b. Leave the one for 3b as it is.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures. `facts` stays complete.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- What works today keeps working. `tools/play-recordings` plays 274 recordings of 3b, and none may reach a new stub. If a function that 3b uses has to change its signature, change it and its callers in the files you may write, and report the others.
- **Only `edit/replace_range` changes a buffer's text,** and always inside a transaction, as in Rust. Show in one real example how `x`, `dw` with a count, a character typed in insert mode, and `u` go from the key to the painted screen, and which function owns each step.
- **The journal of step 3d** will write each change after its action (`PLAN.md`, "Crash safety"). It reads the buffers' list of changes. Leave one clear place for it in the finish step, and don't build it.
- **A failure in the middle of an edit** leaves the buffer, the registers and the undo tree as Rust red leaves them. Name the places where that's hard.
- Saving, watching files and quitting belong to a job that runs at the same time. It writes `red/editor/save/`, `red/editor/file_watch/`, `actions/files`, `documents/open`, `prompt/` and `session/`. It declares its state in those folders, and I join it to `Editor` afterwards.
- Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, the table for improvement 9, a list of what callers have to do differently from the Rust, the order in which the files can be filled in and which can be done at the same time, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
