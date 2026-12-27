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
| `blood check red`, all session tests of the editor, one file at a time or a few together | ccc7443e, 899f5c92 | passes, 78 of 78. Two files had to run alone, because together they needed more than 20 GB |
| `red/startup_tests.blood`, `red/session_writer_tests.blood` and `red/editor/onboarding/learning_tests.blood` | ccc7443e | 44 of 44 pass |
| `compare-sessions --runs 40`, against Rust red 881ac1915 | 899f5c92 | 34 equal, 6 differ. `main` (288d2aac) and the bundle (38f9a085) differ in the same six (seeds 4, 8, 17, 19, 26, 39) with the same values, so it isn't this branch. Seeds 4 and 19 have `gJ` over a selection (`BUGS.md`, `join_line_range`), the other four the `>` mark, which the port deliberately leaves where Neovim does (`STATUS.md`, "Known view and cursor differences"). Proof: without that one condition in `red/editor/edit/anchors.blood`, 8, 17, 26 and 39 are equal, and only 4 and 19 still differ |
| Finished programs, killed with `kill -9` and opened with `--resume`: this branch (899f5c92), the second step (8605465b), the beta (4f1e8cae) and Rust red. With a file of 1.2 MB and a small one, each in five situations: no edit, an edit, with `u`, and with a snapshot in between | 899f5c92 | 62 of 63 are right. The 63rd was a mistake in my check: beside a session of a newer red, the bottom line has no room for its folder. All of it is in `:messages`, checked separately |
| The same with the package that the user has since 2026-12-26, 19:12 (288d2aac), built again from its commit | 899f5c92 | 32 of 32 are right. Its unsaved work opens here with every edit, and `u` still takes it back |
| That package itself, with five crashed sessions of the second step: `--resume`, a start without a file, and one with the same file | 8605465b | It refuses with "the session's journal has an unknown format", or starts normally. None of the files changed in any of the 15 tries |

**Seen on the way, and changed since:** if a session of a newer red lay there, each start said "Session cleanup failed: ... the session's journal has an unknown format", also in the package 288d2aac. Nothing was wrong then, the clean-up only left it alone. Now that goes to the log as `session_kept`, without a message on the screen. Every other session that the clean-up can't read, such as a damaged one, still gets the message.

A small test that shows a finding helps. Use only temporary folders for it, and run single test files, not all tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say which ones you only read in the code. If there are none, say so. Leave out matters of taste, and don't change any files.
