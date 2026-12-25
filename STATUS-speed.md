# Where the speed work stands

For a session that starts fresh. Branch `speed`, worktree `/Users/fcoury/code/red-port.audit/.jobs/speed/tree`. `SPEED.md` has the goal, the table and what was tried.

**Files I'm changing:** `tools/time-red`, `tools/time_red/`, `SPEED.md`, `red/speed-board.json`, `pkg/rope/scan.blood`, `red/session/`, `red/session_writer.blood`, `red/editor/turn.blood`, `red/editor/run_loop.blood`, `red/editor/perf_trace.blood`, `red/editor/prompt/saves.blood`, `red/onboarding/preferences/saving.blood`, `red/editor/markdown/`, and on a branch of its own, `speed-registry`, on top of Port plugins' work: `red/plugin/registry`, `red/plugin/runtime`, `red/plugin/lua`, `red/editor/display_layout/lines.blood`.

**Needs Ada's review and Port core's reading**, because it touches crash safety: everything in `red/session` and `red/session_writer.blood`, and the order of the saves while quitting in `red/editor/prompt/saves.blood`. Both have read it twice.

**Repaired after the first review:** a snapshot's bytes are compared before it replaces the last one and before the journal gets shorter. The journal opens only on the snapshot that was checked. A claim ends when the session's folder or the one above becomes a link. The preferences are saved before the plugins' `before_exit`.

**Left as it is after the second review** of 42876950 and 6131d617. Ada would have held the merge for these five points, and Port core decided that they stay:

1. **The journal opens on a snapshot that got damaged without a new stamp.** The writer has read those bytes right before, so the damage would have to happen within that moment. `main` reads the file once more here, so this window is new.
2. **The trim trusts the stamps after it has read both snapshots.** `main` does too.
3. **A rotation replaces a newer previous.json if its stamp is the same as before.** For that, another file would need the same file id, length and times. `main` reads previous.json each time, so this is new too. Closing it would cost one more read of the whole file for each snapshot.
4. **A linked folder above the settings.** `resolved_config_dir` resolves it at each start. Tried out: the settings folder moved while red was running, and a link took its name. `--resume` brings back everything on `speed`, and on `main` (7f274bb0) it lost what was typed after the move.
5. **A save of the preferences that's still running when red quits** holds back the newest changes until after `before_exit`. `main` does the same. They only get lost if a plugin hangs there too.

**The journal's last sync when quitting stays.** Both say that it may be skipped if the same open journal has synced up to its end and nothing has happened to it since. That would be a change of its own.

**Not mine:** the first frame of a Rust file (Port syntax, `red/editor/languages/startup_colors.blood`), and until its next PR `red/plugin/runtime/{timing,host,reload,companions}`, `red/plugin/registry/{events,commands}` and `red/editor/plugins/background.blood` (Port plugins).

**Build it:** `BLOOD_PKG_CACHE=$PWD/third_party/blood-packages blood build red.main --release --lto thin -o FILE`. Without the variable it asks for `blood pkg fetch`. `--symbols` adds the function names that `sample` needs.
