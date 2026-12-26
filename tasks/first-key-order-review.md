model: ada
effort: high
kind: review

# Review: the order of steps when red starts, before any code is written

red is a text editor. This project translates it from Rust to Blood. This is an ordinary design review for correctness. The code brings back people's unsaved text after a crash, so a mistake could lose some of it. Nothing of the change is written yet.

**Sources.** Work only from this folder, the Rust code of red and vimlet if you can reach it, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Judge for yourself first.** `tasks/first-key-order.md` is the author's own page about this change, with their reasons. Please open it only once you have your findings, and then say where you disagree with it.

## How it works today

Each ordinary start makes a session folder of its own, `sessions/editor-UUID`, and locks it (`claim_session` in `red/startup.blood`). After the first picture, red writes a complete snapshot, `latest.json`, on a writer thread (`red/session_writer.blood`, `red/session/store.blood`, `red/session/write_directory.blood`). The editor thread waits for it, then opens the journal (`JournalWriter.open` in `red/session/journal/append.blood`), and only then takes the first key (`start_session_after_draw` and `finish_first_snapshot` in `red/editor/session/snapshot.blood`, called from `red/editor/run_loop.blood`). From then on, each action appends a record to the journal before the next key (`red/editor/session/journal.blood`). `--resume` loads the snapshot and repeats the records (`red/editor/session/replay_journal.blood`, `red/session/journal/set_aside.blood`).

If the first snapshot fails, red goes on without crash recovery and tries again later (`red/editor/session/late_start.blood`). Rust red writes its first snapshot after about five seconds and has no journal (`src/editor.rs`, `src/session.rs`).

## The change

An ordinary start takes keys right after the first picture, while the writer thread still writes the snapshot. The user accepts that a crash in that short moment loses what was just typed. Nothing else may get worse.

1. The editor thread draws the first picture, freezes the state for the snapshot at position 0 of a new journal stream, and sends it to the writer.
2. It takes keys. Their records are collected in memory, in order.
3. The writer publishes the snapshot as today, with the same syncs, and answers.
4. As soon as the answer is there, before the next key or between two actions of a macro, the editor thread opens the journal as today, with the same syncs.
5. It appends the collected records, the oldest first, before the next key. From there on everything is as today.

The rules it's meant to keep:

1. Only an ordinary start changes. `--resume`, a session without a terminal, and a start that couldn't make its folder keep waiting as today.
2. The snapshot holds nothing that a collected record repeats.
3. A journal that isn't open yet is no error: no warning, no second attempt and no second snapshot.
4. A collected record is only dropped if the snapshot or the opening of the journal failed, and then red warns as today.
5. Before red saves or renames a file, it waits for step 5.
6. Before red quits or suspends, it waits for step 5, also on a signal or after an error.
7. After one second without step 5, red stops taking keys until it's done.
8. No sync goes away or moves behind something that needs it.

What was on disk before must never get lost or damaged, and a later crash must recover as today.

## Questions

1. **Is rule 2 enough?** Can something be both in the frozen state and in a collected record, or in neither? Think of an insert that began before the freeze, undo history, plugins, the release notes and the welcome page.
2. **Is rule 5 complete?** These change files that can be open: `write_document` in `red/editor/save/write.blood`, the plugins' file requests in `red/editor/plugins/file_requests.blood`, and a rename by a language server in `red/editor/language_servers/edits.blood`. Is there anything else? Do programs that red starts have to wait too, such as a shell command, a formatter or an agent?
3. **Does step 4 between the actions of a macro cause trouble?** Today a snapshot's answer is only read between turns of the main loop.
4. **What happens at the limit of one second,** also inside a macro?
5. **Are the steps of opening the journal right on the editor thread?** Each start would then hold up one key for about 16 ms.
6. **Which crash or failure isn't covered?** Go through a kill between any two steps, a full disk, a writer that ends without an answer, a snapshot that's good while the journal can't be opened, a second red on the same file, a `--resume` in another window in that moment, and a second `--resume` right after a crash during the first one.

Reply with the findings, the most serious first, each with the file and line, the exact order of events, what a user would notice, and what the design has to say instead. Then answer each question in one or two sentences. Say which findings you tried and which you only read in the code. If a rule can't be kept with the code as it is, say what's in the way. If there are none, say so. Leave out matters of taste, and don't change any files. If you try something, use only temporary folders, and run single test files, not all tests.
