model: ada
effort: xhigh
kind: signatures
write: red/editor/save/
write: red/editor/file_watch/
write: red/editor/actions/files.blood
write: red/editor/documents/open.blood
write: red/editor/prompt/
write: red/editor/session/quit.blood
write: red/editor/buffer/
write: red/editor/notifications/
write: red/editor/service_background.blood
write: red/editor/run_loop.blood
check: blood check && blood lint red/editor

# Declare how the editor saves, and how it notices changes on disk (step 3c)

Extend `red.editor` with saving (`:w`, `:wq`, `:x`, `:saveas`, `:wa`, `:e!`, and the actions behind them), with quitting while there's unsaved work, and with watching open files for changes on disk. Write types and signatures, so that other workers can fill in the bodies. The Rust is `rust/red/src/editor/save.rs`, `file_watch.rs`, `buffer_manager.rs`, `buffer_do.rs`, the file actions in `rust/red/src/editor.rs`, and the disk half of `rust/red/src/buffer.rs`, which `red/text/buffer/disk.blood` already has. "Main loop and background work" in `PLAN.md` decides the shape, and the rows for `editor/save.rs`, `editor/file_watch.rs`, `session/quit` and `documents/open` decide the files. Formatting on save belongs to phase 6, and the workspace's file list to phase 4.

This task includes these improvements from `IMPROVEMENTS.md`, and nothing else in there:

- **2, an edit names its document.** Reloading a file that changed on disk doesn't switch the window to it (`file_watch.rs:528`).
- **4, one way to save a file.** `red.system.save` has it. Read "Keep" there: `:w` writes into the existing file, follows the umask, and stays as it is in Rust. Say what of `:w` may go to a thread, if anything, and why.
- **7, one finish step.** Messages, status line and views follow from what an action notes.

**Files**

- `save/write`, `file_watch/watcher`, `file_watch/conflicts`, `session/quit`, `documents/open`, `buffer/do`, and the arms of `actions/files` and `prompt/ex_commands` that say "not ported yet" today.
- The state that all of these need, declared in `file_watch/` and `save/`. Another job owns `red/editor/state/` at the same time. Name the fields that I have to add to `Editor` and its groups, and write your functions so that they take these structs as arguments.
- Watching happens on a worker of its own. Blood's package `watch` is available (`third_party/blood-packages`), but it isn't a dependency of `red.editor` yet, and you can't change `package.blood`. If you need it, declare the worker's messages here and say in your reply which dependency, capabilities and lock entry I have to add. Rust red falls back to polling where watching fails, and the port keeps that.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- What works today keeps working. `tools/play-recordings` plays 274 recordings of 3b, and none may reach a new stub.
- **Nobody's work gets lost.** Go through these, and say in your reply which function decides each, and what the user sees: the file changed on disk since it was read, it was deleted, it became a folder or a link, it can't be written, the disk is full halfway through, two buffers have the same file, the file changes while it's being saved, `:wa` fails for the second of three files, and `:q` with one unsaved buffer in another window. Where Rust red loses something, name file, line and the shortest steps, and keep its behavior.
- **A test runs without a disk that changes by itself.** The recordings in `red/fixtures` set files between steps. Tests need to hand the editor a change on disk, a timer and a worker's answer.
- Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, the fields I have to add, a list of what callers have to do differently from the Rust, the order in which the files can be filled in and which can be done at the same time, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
