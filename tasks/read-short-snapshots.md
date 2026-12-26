model: ada
effort: high
kind: review

# Review: reading snapshots that have an unchanged file's text only once

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness. The code brings back people's unsaved text after a crash, so a mistake could lose some of it.

**Sources.** Work only from this folder, the Rust code of red and vimlet if you can reach it, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**How it works.** The port keeps two snapshots, `latest.json` and `previous.json`, and a journal of every action since. For each buffer, a snapshot has `contents` and `saved_contents`. In a file that nobody has changed, both are the same. The block `red-blood.journal` in the snapshot (`JournalCheckpoint` in `red/session/journal/record.blood`) says where the journal goes on. It has a version and a checksum. Until now, the version was always 1, and any other number stopped `--resume`.

**Why two steps.** A later version will leave out `saved_contents` of a big unchanged file, and write version 2 into the block. An older port can't read that. So this version learns to read it first and still writes version 1. The writing follows a few packages later, in the branch `smaller-snapshots`. Then going back to this version works.

**This change has two parts.**

1. **Reading version 2:** `put_saved_texts_back` in `red/session/generation.blood` fills in the missing saved text of a buffer without unsaved changes, and sets the version to 1 in memory. Nothing behind it sees a difference. The checksum covers the number as it is in the file.
2. **Choosing a session for `--resume`** (`preferred_session` in `red/session/old_sessions.blood`): a session with an unknown number counts as unsaved work, so it could win and then stop `--resume`, although there was other unsaved work that could be opened. Now readable unsaved work that's nowhere else goes first (`SessionRank.recoverable`), and the editor names the folder of the other session. Without such work, `--resume` stops as before, and says which folder it is.

The rules it's meant to keep:

1. No file of a session with an unknown number gets changed, renamed or deleted, neither by `--resume`, nor by a plain start or the clean-up.
2. A missing saved text means "the same" only if the snapshot's own block has version 2. Otherwise it stays unknown, as before. `latest.json` and `previous.json` are read independently of each other.
3. A session that only a newer red can open is never hidden behind one without unsaved work of its own.
4. If that session is open in another window, it isn't named as left-over work.
5. Which session wins doesn't change if none has an unknown number.
6. This version writes the same bytes as before.

Questions:

- Does each rule hold? Try damage to the version and the checksum of the block, and to the text itself.
- Do all places that read a snapshot go through `read_snapshot`: loading, the marker, the archive, the rotation, the ranking, and deleting old ones?
- `resume_for_editor` ranks twice, before and after it has claimed the session. Can the names of the other sessions or the choice go wrong if something changes in between?
- `recheck_session` now fails for a session with an unknown number, after claiming it. Is the claim always released, and is it a problem that the lock file existed for a moment?
- Can `is_open_elsewhere` get in the way of another red that's just starting?
- Do `read_short_tests.blood`, `newer_sessions_tests.blood` and the new test in `red/startup_tests.blood` prove what their names say?

What has been tried so far:

| What | Commit | Result |
|---|---|---|
| All tests in `red/session`, debug build | 2cda28ac | 188 of 192 pass, the other 4 hit their limit of 30 s |
| The files of those 4, optimized build | 2cda28ac | 24 of 24 pass, in 59 s, and in 57 s without this change |
| `newer_sessions_tests.blood` with the old order of sessions | 2cda28ac | fails, as it should |
| The five test files around choosing a session, after `find-text` changed that code (d46f60eb) | the merge 478544ba | 50 of 50 pass |
| `red/startup_tests.blood`, optimized build | 3516e409 | 19 of 19 pass |
| `blood check red` | the code of 3516e409 | passes |
| Review by a separate Claude of another model: every byte of the block changed (77,520 changes), 1,811 damaged variants, 50 mixtures of the two files, 120 orders of sessions | 3516e409 | all six rules hold. The message said too much, and three tests checked less than their names say. Both changed since |
| `newer_sessions_tests.blood` and `read_short_tests.blood` after that, now also with the clean-up and with changes to every byte of the block | the commit after 071cf2c4 | 8 of 8 pass |
| All tests again, the editor's session tests and `compare-sessions` | - | not yet, they wait for the bundle's last commit |
| Finished programs: a session with an unknown number beside others, sessions of the real beta, Rust red | - | not yet, after the tests |

A small test that shows a finding helps. Use only temporary folders for it, and run single test files, not all tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say which ones you only read in the code. If there are none, say so. Leave out matters of taste, and don't change any files.
