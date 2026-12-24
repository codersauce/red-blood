model: ada
effort: xhigh
kind: signatures
write: red/session/
check: blood check && blood lint red/session

# Declare snapshots, the journal and old sessions (step 3d, lower half)

Declare `red.session` in Blood: what a session looks like on disk, how it's written and read, the new journal, and deleting old sessions. Write types and signatures, so that other workers can fill in the bodies. The Rust is `rust/red/src/session.rs`, `session/generation.rs` and `session/workspace.rs`. The journal and the clean-up are new, so `PLAN.md` decides them: read "Crash safety", "Crashes" under "How we know it's right", and proposal 5. The rows for `session.rs`, `session/generation` and `session/workspace` decide the files. The editor's side (`red/editor/session/`) follows in another job, and builds on yours.

This task includes these improvements from `IMPROVEMENTS.md`, and nothing else in there:

- **4, one way to save a file.** `red.system.save` and `red.system.private_storage` have most of what `write_directory` does by hand. Say what of `session.rs` they replace, and what has to stay.
- **28, only what changed gets saved.** Each part has a revision. A snapshot without a change isn't written, except when quitting.

**Files**

- From the Rust: `snapshot`, `store`, `write_directory`, `directories`, `disk`, `generation`, `workspace`.
- New: `journal/record`, `journal/append`, `journal/read`, `journal/trim`, `journal/set_aside`, `old_sessions`.

**What has to hold**

- **The snapshot's format stays schema 2.** Rust red 0.17.0 has to load what the port writes, and the port has to load what Rust red wrote. A new field for the place in the journal goes where Rust keeps unknown top-level fields. Say how you checked that Rust ignores it. Fields for later phases (panels, agent, inline history, plugins) are carried through unchanged as JSON, because `red.plugin` and `red.agent` have no types yet. Nothing may get lost when a snapshot from Rust red is loaded and written again.
- **The journal has every change.** `red/text/buffer/edits.blood` lists replacements, transactions, undo, redo and branches. Opening, reloading, renaming, saving and closing a buffer are records too. Design the record format: a version, a checksum or length that finds a half-written last record, the session's generation it builds on, and text of any size. Appending one record takes a few microseconds. Say what happens when the disk is full or the file gets deleted while red runs.
- **When the list of changes doesn't go back far enough,** the journal needs a full copy of the document and its undo tree. The comment in `edits.blood` names the case.
- **Replaying can fail or crash.** The marker, `failed-journals/`, and "the next `--resume` opens the snapshot without the journal" are in the plan. Show in which order files are written and synced, and go through a crash after each step. No order may lose the last good snapshot or delete a journal that nobody has read.
- **Two editors.** The lock is taken right at the start, not after five seconds as in Rust red. The clean-up gets the lock before it deletes a folder, and checks for unsaved work once more. A folder without a lock file stays.
- **Symbolic links, foreign owners and folders that get replaced meanwhile** are refused as in the Rust. Its tests show each case.
- **Tests can stop the program at every step.** The Rust has `write_with_fault`. Keep something like it for the journal, trimming, setting aside and the clean-up as well.
- Clocks, random names and process ids come from outside.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement or the section of the plan, and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away. See `red/system` for how effect rows and linear arguments stay checked.
- Leave out Windows, Helix, Husk, and what only Rust itself needs, and say so in your reply.
- You can't change `package.blood`. If you need a dependency or a capability, name it.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, the order of files on disk with every crash point, what the editor's side has to call and when, the order in which the files can be filled in and which can be done at the same time, a list of tests that need recordings from Rust red, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
