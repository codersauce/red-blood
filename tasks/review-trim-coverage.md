model: ada
effort: high
kind: review

# Review: the writer thread finds out how far the journal can be trimmed

The last commit that touches `red/session/journal/trim.blood` moves work off the main thread. After each snapshot, the editor used to read and check both snapshot files before it shortened the journal. With 60 MB of text, that stopped typing for 400 ms every five seconds. Now `SnapshotWriter.coverage` does it on the thread that writes the snapshots, and passes on the covered positions with each file's stamp. `JournalWriter.trim` only trusts them while both files still have those stamps. "Crash safety" in `PLAN.md` says what has to hold.

Look for a way to lose a journal record that only one good snapshot covers:

- another program, or a second red, that changes a snapshot between the check and the trim
- an order of replies, failed snapshots, skipped snapshots and restarted journals that uses an old coverage
- a stamp that stays the same although the file changed
- an error of `coverage` after a snapshot was published: the journal has to stay usable, and later edits have to reach it

**How to review**

- Prove each finding with a small test in a scratch folder, and give the shortest way to get there. Say so when you couldn't run it.
- `red/session/journal/trim_tests.blood`, `red/session_writer_tests.blood` and `red/editor/session/restart_tests.blood` hold the tests. Say which mistake they'd miss.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments.
- Reply with the findings, the worst first, each with file and line. Leave out matters of taste. If a part is fine, say so in one line.
