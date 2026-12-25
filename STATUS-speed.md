# Where the speed work stands

For a session that starts fresh. Branch `speed`, worktree `/Users/fcoury/code/red-port.audit/.jobs/speed/tree`. `SPEED.md` has the goal, the table and what was tried.

**Files I'm changing:** `tools/time-red`, `tools/time_red/`, `SPEED.md`, `red/speed-board.json`, `pkg/rope/scan.blood`, `red/session/`, and on a branch of its own, `speed-registry`, on top of Port plugins' work: `red/plugin/registry`, `red/plugin/runtime`, `red/plugin/lua`, `red/editor/display_layout/lines.blood`.

**Needs Ada's review and Port core's reading**, because it touches crash safety: everything in `red/session` and `red/session_writer.blood`.

**Not mine:** the first frame of a Rust file (Port syntax, `red/editor/languages/startup_colors.blood`), and until its next PR `red/plugin/runtime/{timing,host,reload,companions}`, `red/plugin/registry/{events,commands}` and `red/editor/plugins/background.blood` (Port plugins).

**When `speed-registry` meets `companion-stops`:** in `red/plugin/runtime/reload.blood`, `processes.shutdown_plugin(…)` became `stop_programs(mut runtime, …)` there, at two places. Keep that call. Port catch-up changes `Runtime.execute` after `speed-registry` is in.

**Build it:** `BLOOD_PKG_CACHE=$PWD/third_party/blood-packages blood build red.main --release --lto thin -o FILE`. Without the variable it asks for `blood pkg fetch`. `--symbols` adds the function names that `sample` needs.
