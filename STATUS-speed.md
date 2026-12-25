# Where the speed work stands

For a session that starts fresh. Branch `speed`, worktree `/Users/fcoury/code/red-port.audit/.jobs/speed/tree`. `SPEED.md` has the goal, the table and what was tried.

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

**The new pin** (from Port core, 2026-12-25): red 881ac1915ccca24c3d02033f17e9506962513d3b (0.18 without #626) and vimlet 0.2.2, 4a021dc7f567e0c8c394154ba66008f018302647. The comparison of tonight, 22:30, still uses `main` and the old pin. Once the new pin is in `main`, the same comparison runs again:

- Rust red at the new pin goes into `~/port/big/.rust/red-plain` on the second Mac. The old one there has to make room, and `red-source` beside it can fetch the new commit.
- red's `main` asks the terminal through `detty` now. Check that `tools/time_red/terminal.py` answers all of its questions at the start, or the times of starting are wrong again.
- Then measure `wrapped` with the cursor in the middle of the window too, for Port catch-up.

**Where to go on** (2026-12-25: big runs only on the second Mac, `ssh m3pro port/run BRANCH COMMAND`, and measurements there with `--alone`. No big runs on this Mac until red 0.18 is out):

1. `speed-28` at 49330ea9 is handed over for PR 29. Without a result on it: the tests in `red/editor/agent`, `red/editor/plugins` and `red/editor/state`, one folder at a time with `--dev` and 48 GB.
2. `speed-typing` has `speed-registry`, the step for closing words (84eef87f) and the one for the margin check (ec630a89), all three measured and read by a separate Claude, and `main` d5decc15. The step for closing words now catches up on skipped texts in broken code, after the review. Missing before the hand-over: `type-rust` and `type-block` measured again with that (`type-block` without it: Rust red 3,495, before both steps 3,192, with them 2,035 million), a release build of the merged code, `check-editor`, `check-sessions`, the test folders and the recordings. `typing_checks.sh` in my scratch folder does all of it.
3. Then a full board with `--save`, which also replaces the old table in `SPEED.md`, and the spare scenarios.
4. Catching up on skipped parses tries the newest text first, to see whether it has an error. If the tree before had one already, that try is mostly for nothing: go straight to catching up. Measure with `type-block`.
5. The next ideas from the profile of typing in text: telling the plugins about each key (20%), and system calls in many places (24%).
6. Port agents' `leave_out_damaged_history` in `red/session_writer.blood` (branch `phase-10-inline-sessions`): read. Run the scenarios for saving, quitting and `--resume` on it after PR 29.
7. A scenario for keys in a long wrapped file, with the cursor in the middle of the window. On `catch-up` (573470fa, red #596), `ensure_cursor_visible` in `red/editor/selection.blood` looks through the window's rows several times per key. Rust red caches the layout there. Nobody has measured it. Compare `catch-up` with the state before, and with Rust red at the new pin.

**Not mine:** the first frame of a Rust file (Port syntax, `red/editor/languages/startup_colors.blood`), and until its next PR `red/plugin/runtime/{timing,host,reload,companions}`, `red/plugin/registry/{events,commands}` and `red/editor/plugins/background.blood` (Port plugins).

**When `speed-registry` meets `companion-stops`:** in `red/plugin/runtime/reload.blood`, `processes.shutdown_plugin(…)` became `stop_programs(mut runtime, …)` there, at two places. Keep that call. Port catch-up changes `Runtime.execute` after `speed-registry` is in.

**Build it:** `BLOOD_PKG_CACHE=$PWD/third_party/blood-packages blood build red.main --release --lto thin -o FILE`. Without the variable it asks for `blood pkg fetch`. `--symbols` adds the function names that `sample` needs.
