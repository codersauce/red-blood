model: ada
effort: xhigh
kind: signatures
write: red/editor/session/
write: red/editor/state/
write: red/editor/documents/changes.blood
write: red/editor/construct.blood
write: red/editor/service_background.blood
write: red/editor/run_loop.blood
write: red/editor/startup.blood
write: red/editor/startup/
write: red/program.blood
write: red/session_writer.blood
check: blood check && blood lint red

# Declare how the editor saves and restores a session (step 3d)

`red/session` reads and writes session files, the crash journal and saved workspaces. Its types and signatures are merged, and other workers fill in the bodies now. Declare the editor's side: what goes into a snapshot, how a session comes back, and who writes when. The Rust is `rust/red/src/editor.rs` (`durable_session_snapshot`, `persist_session_snapshot`, `finish_session_snapshot`, `restore_session_*` and `buffers_from_session_snapshot`, around lines 27339 to 28100), `editor/session_manager.rs`, `editor/workspace_session.rs`, and the parts about `--resume` and saved workspaces in `main.rs`. "Crash safety" in `PLAN.md` decides what's new. The comments in `red/session` say what each function there expects from its caller.

This task includes **improvement 28** from `IMPROVEMENTS.md`, and nothing else in there.

**What has to be decided**

- `session/snapshot`: what's frozen on the editor's thread, and what the worker does. Counters per part say what changed, so that an unchanged session costs almost nothing. Say for each part which place counts it up.
- `session/restore`: buffers, windows, jumps, marks, registers and selections, in the order of the Rust, with its limits when a file is gone or shorter.
- `session/journal`: after each action, the finish step writes the records of all changed documents as one frame. `documents/changes.blood` names the one place. Opening, reloading, renaming, saving and closing a buffer get a record too. Say where each of them comes from. A journal that can't be written warns the user and never stops an edit.
- `session/replay_journal`: apply a record to buffers and undo tree without touching files, the clipboard or undo a second time. A record that doesn't fit stops it.
- `session/workspace`: the saved session of a folder, at a normal start and quit.
- The order at startup, for `red`, `red FILE` and `red --resume`: claim, load, replay, first picture, first snapshot, journal, removing old sessions. And the order at the end: last snapshot, worker, journal, claims. Do the same for each step that can fail.
- One worker writes snapshots in order, in the way `red/program.blood` starts the others. The journal is written on the editor's thread.
- The text that stays on the terminal after a crash: "red stopped unexpectedly. Run red --resume to get your edits back."

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the place in the plan and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- What works today keeps working. Nothing that runs today may reach a new stub: `red.config.disabled(.Sessions)` guards it all until I switch it on. `tools/play-recordings` has to stay at 274 passed.
- If something in `red/session` has to change, say so and don't change it.
- Agent, inline history, panels and plugin values belong to later phases. They pass through a restored session unchanged. Leave out what only Helix, Husk, Windows, a detached session or Rust itself needs, and say so.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, one table with the order at startup and one with the order at the end, what's left on disk if the program ends between two steps, the order in which the files can be filled in and which can be done at the same time, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
