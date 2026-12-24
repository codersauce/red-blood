model: ada
effort: high
kind: review

# Review: suspending in the middle of a binding, and start arguments

The last review of the main loop found five problems. Claude fixed them in the two commits "Main loop: suspend the whole pipeline ..." and "Fix the order of lines in an agent's edit ...". Look at what changed there (`git show`), and compare it with the Rust that the comments name, mostly `rust/red/src/main.rs`, `rust/red/src/editor.rs`, `rust/red/src/config.rs` and `rust/red/src/editing/line_hunks.rs`.

- **Suspending** (`red/program.blood`, `red/editor/terminal_state.blood`, `red/editor/input/key_actions.blood`, `red/editor/run_loop.blood`): Rust stops inside the action. The port sets a flag, stops in the main loop, and then runs the rest of the binding (`after_suspend`). Look for a rest that gets lost, runs twice, runs too early or stays behind for a later suspend: nested sequences, a count, a macro or `.`, a prompt or a mode change in the rest, quitting in the rest, two suspends in one binding, keys typed right after `fg`, a failed stop, and a terminal whose size changed meanwhile.
- **SIGSTOP goes to the whole process group,** as in Rust. Look for a way that leaves the terminal in raw mode or the alternate screen while red is stopped.
- **Background work and timings** (`publish` in `run_loop.blood`, `perf_trace.blood`): each piece of work must run once per turn of the loop and in Rust's order, and nothing may get drawn late.
- **Arguments** that aren't valid UTF-8.
- **Two approved differences from Rust:** `hunks_from_diff` adds up the lengths instead of reading the positions, and a misspelled action in a key group gets reported instead of ending red (`red/config/merge.blood`, `red/config/keymap.blood`). Check that nothing else changes with them.

**How to review**

- Assume that the tests miss something. Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the changed code reads next to `vimlet/motion/objects.blood`: names, order, length, comments.
- Reply with the findings, the worst first, each with file and line on both sides. If a part is fine, say so in one line.
