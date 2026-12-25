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

**Not mine:** the first frame of a Rust file (Port syntax, `red/editor/languages/startup_colors.blood`), and until its next PR `red/plugin/runtime/{timing,host,reload,companions}`, `red/plugin/registry/{events,commands}` and `red/editor/plugins/background.blood` (Port plugins).

**Build it:** `BLOOD_PKG_CACHE=$PWD/third_party/blood-packages blood build red.main --release --lto thin -o FILE`. Without the variable it asks for `blood pkg fetch`. `--symbols` adds the function names that `sample` needs.
