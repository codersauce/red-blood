model: ada
effort: high
kind: review

# Review: the main loop, timings and the fixes after the first reviews

Compare `red/program.blood`, `red/utilities.blood`, `red/startup.blood`, `red/editor/run_loop.blood`, `red/editor/perf_trace.blood`, `red/editor/state/paint_trace.blood`, `red/editor/events/batches.blood`, `red/editor/rendering/frame.blood`, `red/editor/display_layout/cache.blood` and `red/editor/scroll/rows.blood` with the Rust that their comments name, mostly `rust/red/src/main.rs`, `rust/red/src/startup.rs` and `rust/red/src/editor.rs`. Improvements 7 and 8 are included.

These parts were changed after the last review, so look at them first:

- **A full paint now exchanges the two grids** instead of copying one (`commit_grid`). Look for a later partial paint, a failed write, a resize or a suspend that then starts from a wrong grid.
- **Rows survive an edit** (`refresh_line_rows`). Look for edits that change a line without dropping its rows: several edits between two lookups, edits that join or split lines, undo, two windows on one document, and an edit list that doesn't reach back far enough. Try random edits in a scratch test, and compare with a fresh cache.
- **Events stay open until their frame is written** (`perf_trace.blood`). Without `RED_PERF`, a key must not allocate or read the clock for it.
- **A sequence of actions stops at the first one that isn't ported** (`Notifications.unported`). Look for ways around it, and for a flag that stays set too long.
- **Leaving the editor:** every way out has to give the terminal back: `:q`, an error, a trap, Ctrl-Z and `fg`, SIGTERM and SIGHUP, a closed terminal, and a failed start.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
