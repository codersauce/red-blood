model: ada
effort: high
kind: review

# Review: writing an unchanged file's text only once in a snapshot

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness. The code brings back people's unsaved text after a crash, so a mistake could lose some of it.

**Sources.** Work only from this folder, the Rust code of red and vimlet if you can reach it, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**What it's about.** This is the second step of improvement 35 (`IMPROVEMENTS.md`). The first one, `tasks/read-short-snapshots.md`, explains the files and how such a snapshot is read. Now red also writes it: a big unchanged file's snapshot has `contents` and leaves out `saved_contents`. The journal's block gets version 2 then, so that an older port stops instead of taking the missing text for unknown.

**Where to look:** `git diff origin/main...smaller-snapshots` (the first step is in `main` since 443a92b2). The core is `encode_buffer` in `red/session/json_text.blood`, and `Arranger` and `assemble_snapshot` in `red/session/snapshot_json.blood`.

Two smaller changes keep the memory down. The clean-up and `--resume` look through older sessions without keeping their texts (`texts: .Skip` in `red/session/generation.blood`). And `read_bounded_bytes` in `red/system/file_io.blood`, which many parts of red use, reads files from 1 MB on into whole megabytes.

The rules it's meant to keep:

1. The saved text stays out only if all of this is true: it's the same as the current one, the buffer has no unsaved changes, and the text has at least 1 MB (`SHORT_FROM_BYTES`). "The same" was compared, either here or already in the editor (`Buffer.is_as_saved`).
2. The block has version 2 exactly if at least one buffer leaves its text out, or if the snapshot that is `previous.json` afterwards has version 2 on the disk. So a session keeps version 2 once it has it, also after `--resume`. All other snapshots have the same bytes as before.
3. The journal's own records always have both texts.
4. A snapshot is only written if its whole form, too, stays below the limit of 256 MB (`MAX_SESSION_SNAPSHOT_BYTES`), because `--resume` writes that form again.
5. Every sync, the reading back before a snapshot replaces the last one, and all checksums stay.
6. Rust red opens such a snapshot with the same text and the same saved text.
7. An older port that can't read version 2 stops with a message and changes no file. It never opens such a session and then fails to write.

Questions:

- Does each rule hold? Above all: can a text stay out that isn't the same as the saved one, for example after a failed or half-finished `:w`, after a change on the disk, or if the editor's answer belongs to an older text?
- `left_out` is an estimate from the encoded text. Can the whole form still get larger than the limit?
- One snapshot can have several buffers, some short and some whole. Is the version right in every mixture, also if a buffer's part comes from the cache of an earlier snapshot?
- `latest.json` and `previous.json` can have different versions, and the journal can go on from either. Does replaying it stay right in both directions?
- Does reading with `.Skip` refuse exactly the snapshots that reading with the texts refuses? Does anything that decides about keeping or deleting a session need a text that's no longer there?
- Does `read_bounded_bytes` still keep to its limit, and notice a file that grows while it's read?
- Do `red/session/short_snapshot_tests.blood` and `red/editor/session/short_snapshot_tests.blood` prove what their names say?

**The first review found that rule 7 was broken** (f27cec59). Each snapshot had a number of its own. After an edit, `latest.json` had version 1 and `previous.json` version 2. An older port read the first one and showed the text, but refused to write because of the second one. Nothing typed from then on was safe. f4832fa2 repairs it with the second half of rule 2 (`leaves_short_snapshot` in `red/session/write_directory.blood`).

The trial with finished programs had this state and called it right, because it only looked at the text that the older port showed. Now it also types something there, stops the older port with `kill -9`, and looks for it.

f21529b1 makes `assemble_snapshot` refuse to leave out a text without a journal block. Its commit message says that nothing made sure of the block before. That's only true for `SnapshotWriter`: `assemble_session` in `red/session_writer.blood` always checked it, so red itself never wrote such a snapshot.

**The second review found nothing more against the repair** (8888aa0c). It tried 28 combinations through the real writer, and the session layer of 288d2aac on sessions of this branch. It named one more known limit, with Rust red in the port's own folder. That one is in `BUGS.md` too.

What has been tried so far:

| What | Commit | Result |
|---|---|---|
| Two groups of session tests | 03a2a05a | 4 of 162 failed. The tests had assumed one text or one number too much, or had no journal. Changed in 781def12 and the commits around it |
| The same tests | 781def12 | 162 of 162 pass |
| `crash-red --runs 100` | b6c97b13 | 99 pass. Seed 80 also fails on `main` (ccfbb260): it's the known `gv` difference from Rust red, where the port does what Neovim does (`BUGS.md`). No text is lost |
| `crash-red --start` | b6c97b13 | 278 of 278 pass |
| `crash-red --start --big`, with a file of 1.2 MB | b6c97b13 | 7 of 278 failed. The check expected the older session's journal too early, and red without this change failed in the same way, 9 of 278. It waits for it since 139092b8 |
| `crash-red --big --runs 60` | 1ded47d0 | 60 of 60 pass |
| `red/session_writer_tests.blood` | 1ded47d0 | 7 of 7 pass |
| `crash-red --start --big`, after that change, three times, up to 16 at once | 139092b8 | 278 of 278 pass each time |
| Recordings | 770c9a9b | 518 recordings with 7,813 steps pass |
| `blood check red` | 8605465b | passes |
| Finished programs, killed with `kill -9` and opened with `--resume`, between this branch, the first step, the beta (4f1e8cae) and Rust red | 8605465b | 62 of 63 are right, in every combination. The 63rd was a mistake in the check (see `tasks/read-short-snapshots.md`). An older port refuses with "the session's journal has an unknown format" |
| The user's package 288d2aac with five crashed sessions of this branch: `--resume`, a start without a file, and one with the same file | 8605465b | It refuses, or starts normally. None of the files changed in any of the 15 tries |
| `blood check red`, and `short_snapshot_tests.blood`, `read_short_tests.blood` and `newer_sessions_tests.blood` in `red/session` | 4c08bd89 | passes, 13 of 13 |
| The editor's session tests, after `.Skip` came in | 3d6132cc | 77 of 77 pass |
| `blood check red`, `blood lint red` | 5278c31b | pass. Since then only `QUESTIONS.md` changed |
| Eight test files in `red/session` and `red/system`, with everything that this branch changes there | 73fbbddf | 64 of 64 pass |
| All tests in `red/session`, after the repair of rule 7 | f4832fa2 | 215 of 215 pass. Without the repair, four of the nine in `short_snapshot_tests.blood` fail (one of them was still broken then) |
| Finished programs: a crash, then `--resume` with 288d2aac or the first step (e814df57), typing there, a crash of its own, and the new one again. 12 states, also with `:w` and a change by another program, each with 1.2 MB and with 600 bytes | f4832fa2 | 48 of 48 are right. The program from before the repair lost the new text in 3 of 22 cases |
| The earlier trial with finished programs, also with Rust red | f4832fa2 | 62 of 63 are right. The 63rd is the same mistake in the check as before |
| `red/session_writer_tests.blood`, and nine files with the editor's session tests | ceeba8bd | 8 of 8 and 70 of 70 pass |
| `red/session_writer_tests.blood` with a mistake put into the code: each snapshot has its own number again, a text never stays out, or the disk's text is taken for the current one | ca369f7b | The new test fails each time, and passes without the mistake |

From now on, `tools/check-older` runs the trials with finished programs for every package that somebody may go back from.

**Measured in red itself** (second Mac, M3 Pro, 2026-12-27; before = e814df57, whose code is `main` 443a92b2; after = 73fbbddf; Rust red 881ac1915; times are medians, with nothing beside them):

| | Before | After | Rust red |
|---|---|---|---|
| 60 MB unchanged: start until the first key is answered, 12 starts | 272 ms | 224 ms | 91 ms |
| of that, from the first picture on (the "175 ms") | 184 ms | 138 ms | 3 ms |
| the same start in pairs | | 52 ms sooner (22 to 89) | |
| 0.3 MB: start until the first key is answered, 24 starts | 104 ms | 106 ms, no difference in pairs | 60 ms |
| each later snapshot writes | 248 MB | 124 MB | 124 MB |
| a session on the disk | 248 MB | 124 MB | 248 MB |
| most memory, no older session | 272 MB | 272 MB | |
| most memory, with one to three older sessions | 579 MB | 273 MB | |
| most memory during the timed starts | 578 MB | 272 MB | 210 MB |

A first series had a check of another branch running beside it. It came out nearly the same: 277 and 217 ms, 56 ms sooner in pairs.

**The memory took two repairs.** The first version of this branch needed 1,201 MB, because the clean-up read all older snapshots with their texts. After `.Skip` it still grew by about 124 MB per older session: macOS only gives a big freed block to a request that isn't larger, and the snapshots differ by a few bytes. Whole megabytes make them fit (418c195d).

**The complete round on 356da2b5** (2026-12-28, second Mac; `main` with PR 50 merged in):

| What | Result |
|---|---|
| `red/editor`, in three parts | 1,602 of 1,602 pass |
| `red/session`, and the other packages of the side lane | 216 of 216, and nothing new in the others |
| `check-editor`, `check-sessions`, `check-flare` with both models, `check-recovery`, `compare-terminals`, `check-loops` | pass |
| `check-older`, back to 443a92b2, 77acd65e and 9b97e342, with 239211e3 and 288d2aac as the ones that refuse | 371 of 371 pass, also with the packages that the user has had |
| Recordings | 518 with 7,813 steps pass |
| `compare-sessions` | 34 of 40 are equal. The other six (4, 8, 17, 19, 26, 39) are the known ones from `main` |
| `crash-files`, also with `--nameless`, `--together`, `--replaced` and with marked tests | 560 runs, 0 failed |
| `crash-red`, 200 runs, and 60 with `--big` | 0 failed |
| `crash-red --start`, also with `--big` | 278 checks each, 0 failed |
| `crash-agents`, `check-escape` | 100 and 600 runs, 0 failed |

**Measured again on 356da2b5** (nothing beside it; before = the ninth package, 9b97e342):

| | Before | After | Rust red |
|---|---|---|---|
| 61 MB unchanged: start until the first key is answered, 12 starts | 284 ms | 223 ms | 92 ms |
| of that, from the first picture on | 195 ms | 136 ms | 3 ms |
| the same start in pairs | | 57 ms sooner (40 to 70) | |
| 0.3 MB: start until the first key is answered, 24 starts | 107 ms | 105 ms, no difference in pairs | 61 ms |
| each later snapshot writes | 248 MB | 124 MB | 124 MB |
| a session on the disk | 248 MB | 124 MB | 248 MB |
| most memory during the timed starts | 579 MB | 273 MB | 210 MB |

Beside 20 older sessions, all saved, whose newest snapshot has 91 MB, on the M5 Max, the ninth package reaches 3,484 MB for a moment. Together with `unsaved-after-crash` it's 192 MB, because the clean-up doesn't keep the texts any more. With 61 MB each there's no such jump (192 and 131 MB).

**Together with `unsaved-after-crash`** (138eaa47, 2026-12-28), everything passed again: `red/session` 222 tests, `red/detach` 54, `check-older` 377 checks, `check-unsaved` 15, `check-sessions` in all pairings with the ninth package and Rust red, 36 full disks, and 400 runs of `crash-files`. In `crash-red --start`, 22 of 278 checks failed because they expected the old order of the recovered texts. With the changed check none do. Both branches are in `main` since PR 51 (3681c84f), and the user said yes to them. The numbers are in `SPEED.md`: the first key with 61 MB after 227 ms instead of 267.

**A known limit,** accepted by Port core on 2026-12-27: 443a92b2 reads version 2, but writes version 1 again. So this can happen, in exactly this order:

1. The new port, with the second step of improvement 35, has a file of at least 1 MB without unsaved changes. Its `latest.json` is short and has version 2.
2. It crashes, and `red --resume` runs with 443a92b2. That version reads the short snapshot and shows the right text.
3. Its first snapshot is whole and has version 1. The short one becomes `previous.json`, with version 2.
4. 443a92b2 crashes too, before its second snapshot. The second one would make `previous.json` version 1 as well, and the gap would be closed.
5. `red --resume` runs with a port from before 443a92b2, such as 288d2aac. It can read `latest.json`, so it shows the text and lets you type. But it refuses to write a snapshot because of `previous.json`, and says "Crash recovery is not being saved".
6. If that port crashes as well, what was typed in step 5 is gone. Everything from before is still there.

It happened in one of six cases tried, and it's in `BUGS.md`. Whoever uses this step shouldn't go back further than 443a92b2.

A small test that shows a finding helps. Use only temporary folders for it, and run single test files, not all tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say which ones you only read in the code. If there are none, say so. Leave out matters of taste, and don't change any files.
