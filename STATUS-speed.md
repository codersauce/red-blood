# Where the speed work stands

For a session that starts fresh. The worktree is `.jobs/speed/bundle` in the audit's worktree. `SPEED.md` has the goal, the table and what was tried. Last updated 2026-12-31, 13:45.

**In `main` since PR 51** (3681c84f, 2026-12-28): `smaller-snapshots`, the second step of improvement 35. Results are in `tasks/smaller-snapshots.md`.

**Done:** Blood 0.0.22 against 0.0.25, before and after PR 52. Nothing is slower by more than the spread, see `SPEED.md`, "Blood 0.0.22 and 0.0.25".

**Also done:** `read-big-files` and `speed-accents` are in `main` since PR 53. The complete table of 2026-12-28 has the twelfth package's program next to Rust red, with both scenarios for characters outside ASCII. Linux is checked for `read-big-files` (`tasks/read-big-files.md`).

**`count-in-groups`** is in `main` since PR 55 (db9f2998, 2026-12-29). The complete table of 2026-12-29 has the fourteenth package's program next to Rust red.

**Pasting:** the 15% more instructions since PR 48 come from the compiler, which builds `parse_csi` as a function of its own (`SPEED.md`, "What the table says"). `@inline` was tried (`inline-paste-check`, 774daf36, not for merging) and changes nothing. "Look only for the end of a paste" in `IDEAS.md` would help. Port core asks the user.

**`walk-pieces-once`** makes moving and typing in very long lines faster, with the user's yes of 2026-12-31, for the twentieth package. It's merged into `with-helix` (8add11ce), measured, and all recordings that my player can play pass. Those with terminals come in the package's round. The numbers are in `SPEED.md`, "What was tried".

**Port core's three questions about code that Helix mode and Mermaid share with Vim mode,** 03cc77e0 against a6a37622, M3 Max, nine rounds:

- **Two windows on the same file:** typing took about 28% longer, because red asked for all colors twice after each letter. Rust red draws twice there, so the second round is needed. Now the first one only notes what it would parse (e1754657), and typing is within the spread of the nineteenth package again. 1,200 random runs give the same as before.
- **The start:** 1% more instructions, nothing in time beyond the spread, and about half a megabyte more memory without a file. It stays (`IDEAS.md`).
- **Long code blocks in an answer that's still being written:** 38 µs for 5,000 lines, and drawing them takes 4,354. It stays.

**36 of those 1,200 random runs differ from Rust red,** with and without this change: 17 in Helix mode (Port terminals looks into them) and 19 in Vim mode (here, after the round). Seeds, script and the first difference of each are in `.jobs/speed/split-seeds` in the audit checkout, not in Git.

**`helix-cursor-tests`** (a6a37622, from `with-helix`) only has tests: in Helix mode the cursor may stand behind the last character of a line. They fail if one of the three places that limit its column forgets that.

**`count-to-cursor`** (from 9152f89e) has the two repairs that the user said yes to on 2026-12-30: counting a line only up to the cursor, and the common letters without the table. Measured, the tests and the recordings for motions, selections and wrapped lines pass. Port core merges it for the nineteenth package, with the complete round. The next idea for such text is `walk-pieces-once`.

**The three slowest scenarios** (starting with 60 MB, long lines with `é`, quitting) are taken apart, in `main` since 2026-12-29, only documents. Causes and steps are in `SPEED.md`, "The three slowest scenarios, step by step", and four ideas in `IDEAS.md`. Nothing is built. Port core takes the best ones to the user.

**The test files:** `tools/time-red` copies them from `.rust/red-plain`. On the second Mac that's red at the pin, and on the user's Mac an older version. So compare instructions of Rust files only between runs on the same Mac.

**Not before the user has said yes:** sending a detached session's answer before the background work (`IDEAS.md`).

**Measurements** on the second Mac only while nothing else runs in either lane.

**Open branches, in the order in which they go in:**

| Branch | What | State |
|---|---|---|
| `speed-first-key` | Only a design, for taking keys while the first snapshot is written. | On hold until the user has decided. |

**Tests and measurements:** big runs on the second Mac, one paid run on GitHub per pull request, and only Port core opens those.

**Files I'm changing:** `tools/time-red`, `tools/time_red/`, `SPEED.md`, `red/speed-board.json`, `pkg/rope/scan.blood`, `red/session/`, `red/session_writer.blood`, `red/editor/turn.blood`, `red/editor/run_loop.blood`, `red/editor/perf_trace.blood`, `red/editor/prompt/saves.blood`, `red/onboarding/preferences/saving.blood`, `red/editor/markdown/`, and on a branch of its own, `speed-registry`, on top of Port plugins' work: `red/plugin/registry`, `red/plugin/runtime`, `red/plugin/lua`, `red/editor/display_layout/lines.blood`.

**Needs Ada's review and Port core's reading**, because it touches crash safety: everything in `red/session` and `red/session_writer.blood`, and the order of the saves while quitting in `red/editor/prompt/saves.blood`. Both have read it twice.

**Repaired after the first review:** a snapshot's bytes are compared before it replaces the last one and before the journal gets shorter. The journal opens only on the snapshot that was checked. A claim ends when the session's folder or the one above becomes a link. The preferences are saved before the plugins' `before_exit`.

**Left as it is after the second review** of 42876950 and 6131d617. Ada would have held the merge for five points, and Port core decided that they stay. The reasons are in `STATUS.md`, under "The faster sessions of Port speed go in". Two of the points are new compared with `main`:

- The journal opens on the snapshot that the writer has just read back, and doesn't read it once more.
- A rotation trusts the stamp of a newer `previous.json`. Closing that would cost one more read of the whole file for each snapshot.

Tried out for the point about linked folders: the settings folder moved while red was running, and a link took its name. `--resume` brings back everything on `speed`, and on `main` (7f274bb0) it lost what was typed after the move.

**Next, on `speed-memory`:** damage that leaves a snapshot valid is noticed, but then accepted. `main` has the same gap. It's repaired there in 094915ba.

**The journal's last sync when quitting stays.** Both say that it may be skipped if the same open journal has synced up to its end and nothing has happened to it since. That would be a change of its own.

**`speed-memory`, a change of its own on top of `speed`, was reviewed twice.** Changed: `red/session/{snapshot_json,json_text,snapshot,store,checked_generation,generation,write_directory,workspace_session}.blood`, `red/session/journal/{record,trim}.blood`, `red/session_writer.blood`, `red/editor/session/{snapshot,frozen_parts}.blood`, `red/system/save/write.blood` and `Buffer.is_as_saved` in `red/text/buffer/reading.blood`. The questions for the review:

- The writer's image has no texts after a snapshot. A buffer that changed has to bring them again, or the snapshot fails with "the text of buffer N is gone". Can a text get lost in another way?
- If the saved text is the same as the current one, the editor leaves it out, and the writer puts it into the JSON twice. Can the two get mixed up, for example after a failed write?
- After writing, the file is compared byte by byte with what the writer holds. The JSON is checked where it is: each big text by itself, and the rest with `""` in their places. Is that as strict as decoding the file?
- `write_pieces` writes several parts one after another. The order of the steps, the checkpoints and the syncs are the same as before.

**The findings of both reviews, repaired:** damage can leave a snapshot valid, for example with one letter changed. The writer noticed it, but then accepted the file because its JSON was fine. `main` has the same gap. Now one rule decides:

- **Once a writer has put a snapshot in place, only the digests in `known` count.** They're the snapshots that it found at first, and later those that it has written and read back. Any other file is unusable, whatever is wrong with it, and nothing gets decoded for that. A new writer still takes any valid snapshot that it finds.
- If `latest.json` isn't what was written, it's written once more at once, and the previous one stays. If that doesn't help, the snapshot has failed, and the next one brings everything again within five seconds.
- After an error behind the rename, `latest.json` can be good without being known. It only becomes the previous one if there's no known previous one. The journal stays complete until both are known again.
- If neither file is usable, the writer writes anyway. The editor still has all texts.
- While quitting, red can write two snapshots in a row. The second one reads the first one back before it replaces anything.
- If the first snapshot after `--resume` fails after it has replaced `latest.json`, the editor tries again later (`SnapshotOutcome.Replaced`). Before, it stopped for good, because the old snapshot and journal had to stay as they were. The same goes for a snapshot whose replay marker can't be removed.
- After a late or restarted snapshot, a second one follows at once. The buffers have new IDs then, and both files need them, or `--resume` would have to put the journal aside if `latest.json` got damaged.

**A changed test:** "damage that the stamp doesn't show never replaces the good generation" ended by expecting a refusal from a writer that had published before. Such a writer writes anyway now, which has its own test. The refusal is checked with a new writer on the same files.

**Left as it is:**

- **A `latest.json` that can't be read** because of an error of the disk (`.Io`) fails the snapshot, as on `main`. Such errors can be temporary, the editor tries again, and the user is warned. An idea: if `previous.json` is known by its digest, an unreadable `latest.json` could be passed over.
- **A `latest.json` from a program without the lock,** such as a sync program or a backup, is overwritten if `previous.json` is known. Before, it became `previous.json`. The running editor has the newer text.

**`speed-quit`: one last snapshot instead of two.** Port plugins and Port core have read it. `save_last_values` in `red/editor/prompt/saves.blood` saves what plugins store in `before_exit` and waits for that, for 100 ms at most. If that isn't enough, the second snapshot corrects the first, as before. If a signal or a closed terminal ends red, it doesn't wait. A signal that arrives while red is already quitting doesn't shorten the wait.

**The new pin** is in `main`: red 881ac191 and vimlet 0.2.2. On the second Mac, Rust red at this pin is `~/port/side/.rust/on-main/.rust/red-plain/target/release/red`. The old one is still in `~/port/big/.rust/red-plain`, and its sources are the files that both editors open, so the tables can be compared.

**Which Rust red gets measured:** `tools/time-red` says which commit it's from, and `--save` only takes the pinned one. A copy needs a note beside it, such as `rust.commit` next to `rust`. The tables until now are right: my script checked the pin before it copied Rust red.

**My folders on the second Mac** (2026-12-28). The user had `terminal-target` and 11 old builds deleted on 2026-12-27. Nothing else gets deleted without their word.

| Under `~/port` | Size | |
|---|---|---|
| `big/.blood/speed`: `rust`, `rust-terminal`, `round`, `today`, `short4`, `table`, `search`, `select`, `symbols`, `symbols.dSYM` and their `.commit` files | 0.5 GB | **Needed.** Rust red at the pin, without and with terminals, and the builds to compare with. |
| `big/.blood/speed`: `trial` | 45 MB | Needed until `smaller-snapshots` is in `main`: both branches together. |
| `big/.blood/speed`: `connect*`, `flare-*`, `player-*`, `terminal-trial` | 0.8 GB | Look first whose they are, and whether anybody still compares with them. |
| `big/.rust/red-plain/target` | 2.1 GB | The build of the old pin (a9af0d1f). Ask the others first, because it lies where tools look for Rust red. |
| `big/.rust/red-plain` without `target` | 0.1 GB | **Needed.** The files that both editors open in every measurement. |

**Where to go on** (big runs only on the second Mac, `ssh $(git config port.secondmac) port/run BRANCH COMMAND`, and measurements there with `--alone`):

1. The complete table is in `SPEED.md` (2026-12-26, 9284ad1e, with everything up to PR 39).
2. Slower than in Rust red are the starts, quitting, and with 60 MB the first key. The first key and quitting are about crash safety. Both have an entry in `IDEAS.md`, and need the user's approval and a review by Ada and Port core.
3. The small starts are explained in `SPEED.md`, "Where 2x can't be reached": 8 ms for the plugins, because Rust red prepares them on several threads, and 4.5 for the new session's folder and its sync, which stays without the user's word. Two ideas are in `IDEAS.md` and need the user's word: read the plugins' source code on other threads (about 5 ms, tested outside of red), and sync the folder while the plugins load (up to 4.5 ms). `start-again-empty` and `start-again-text` measure an everyday start.
4. **The port's terminals are measured** with a trial program (`terminals-trial`, 7c85ba58): `SPEED.md`, "Terminals inside of red". Once they're connected in the finished red, run `tools/time-red --terminals` again. Rust red with terminals is `~/port/big/.blood/speed/rust-terminal` on the second Mac.
5. Measure `wrapped` with the cursor in the middle of the window too, for Port catch-up.
6. Catching up on skipped parses tries the newest text first, to see whether it has an error. If the tree before had one already, that try is mostly for nothing: go straight to catching up. Measure with `type-block`.
7. Selecting lines and words is at 1.34 of Rust red's speed (`speed-select`, dbdc0ee5), before that at 0.92. Of what's kept aside, only the start with a Lua file is still slower (0.67), for the same reasons as the other starts.
8. After the port is done, because typing is already faster than in Rust red: telling the plugins about each key (19% while typing in text), and repeated system calls. For each typed key, the port asks 11.2 times for a file's details, and Rust red 5.3 times (881ac191). Many of these belong to the journal and stay. The others are mostly the check of the file's folder for Git, which runs in several turns per key. The terminal's size is asked for 1.9 times (`service_pictures`), and in Rust red 0.4 times. While scrolling, the port asks less often than Rust red: 2.7 times against 4.7, and Rust red also resolves 5.6 paths per key.
