model: astra
effort: medium
kind: translate-unproven
write: red/editor/run_loop.blood
write: red/editor/perf_trace.blood
write: red/editor/construct.blood
write: red/editor/state/
write: red/editor/events/batches.blood
write: red/editor/rendering/frame.blood
write: red/program.blood
write: red/startup.blood
check: blood check && blood lint red

# Timings for red's benchmarks

`RED_PERF` tracing is ported in `red/system/perf.blood`, but nothing calls it. Call it where the Rust does (`rg "perf::" rust/red/src/editor.rs rust/red/src/editor/rendering.rs`), for everything that step 3b has. No other improvement is included.

- The benchmarks read the log with the patterns in `rust/red/scripts/perf_trace.py`. They need `startup:interactive`, one `event` record per key with its label, the `render:*` spans, the counters for terminal cells, and the summary at the end.
- **What `event` covers has to stay comparable.** In the Rust it starts at the dispatch and includes drawing and writing to the terminal, because every action draws. In the port the loop draws after a batch. So keep the span open until the frame that shows the event is written. A drained batch of repeated keys gives the same records as in the Rust.
- Without `RED_PERF` a key must not cost anything: no allocation, no clock and no log.
- Try it for real: build with `blood build red.main --release -o red-blood` in a scratch copy, and run `scripts/interaction_bench.py --binary PATH search --cycles 5` and `scripts/keyboard_scroll_bench.py --binary PATH --layout editor --phases down --delay-ms 10 --output FOLDER` from `rust/red`. If one of them can't run in the jail, say which and why.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
