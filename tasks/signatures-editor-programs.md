model: ada
effort: high
kind: signatures
write: red/editor/shell_command/
write: red/editor/directory/
write: red/editor/external_url.blood
write: red/editor/state/
write: red/editor/package.blood
check: blood check && blood lint red/editor

# Declare `:!`, folder watching, Git status and opening links

Write the types and signatures of four parts of the editor that start programs or watch folders, so that other workers can fill in the bodies file by file. The Rust is `rust/red/src/editor/shell_command.rs`, and in `rust/red/src/editor.rs`: `DirectoryWatcher` 1456, `poll_directory_watchers` 15433, `directory_listing` 30138, `git_status_listing` to `classify_git_status` 30244 to 30650, `open_external_url` 1132, `parse_shell_command` and its callers at 15653 and 15668, and the arms at 21726 and 21742. The tables in `PLAN.md` decide the files. This task includes improvements **2**, **3** and **7** from `IMPROVEMENTS.md`, and nothing else in there.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- State that these parts keep goes into `red/editor/state/`, next to what belongs with it. New fields have defaults, so nothing that exists today has to change.
- **Don't connect anything.** Other workers change `actions/`, `events/`, `input/` and `prompt/` right now. Say in your reply exactly which arm, key or command has to call what, with file and line in the Rust.

**What to look at closely**

- `red/system/children/README.md` and `service.blood` have the finished service that runs child programs. The editor needs one of it, with an owner who wakes the main loop, collects events, and shuts it down when red ends or stops. Language servers will use the same one later, so put it where both can reach it.
- **Improvement 3 decides what's different from the Rust:** a cancelled `:!` leaves no programs behind, `:!server &` keeps running, and neither Git nor a slow program holds up the editor. Say for each program in this task which `Spec` it uses.
- **Improvement 2:** output that goes into a document, such as `:r !cmd` or a filter over lines, names its document. If that document changed or was closed in the meantime, do what Rust red does.
- `red/editor/state/services.blood` has a cache for the Git numbers in the status line. `git status` for those runs in the main loop in Rust red (`editor/rendering.rs:802`) and in the background here.
- `red/editor/file_watch/` watches open files on a thread of its own. Rust red polls folders instead. Keep the polling, with the same intervals and fingerprints, and say who does it when.
- Folder listings and Git status go to plugins as JSON in phase 7. Declare them so that plugins can use them without the editor. `red/system/workspace_paths/` and `red/editor/save/` show how the project reads folders and handles names that aren't UTF-8.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a split into jobs that can be done at the same time, with the files and recordings of each, what has to be connected afterwards, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
