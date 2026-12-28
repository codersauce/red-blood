model: ada
effort: high
kind: review

# Review: a step of Flare that opens a terminal waits for its program

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes, one after the other. One step opens a terminal. Rust red starts the program at once, and fails right there if it can't. In the port a worker thread starts programs, so that a slow start doesn't hold up the editor. This change makes Flare's step wait for that start, for at most two seconds. It is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Rust:** `rust/red/src/editor/terminal_windows.rs` (`open_terminal_at` and what it calls), `rust/red/src/editor/guide/commands.rs`, `rust/red/src/terminal/` for how a session starts its program.

**Blood:**

- `red/terminal/session.blood`: `Session.spawn`, `spawn_and_wait`, `wait_for_start`
- `red/editor/terminals/open.blood`: `open_terminal_at`, `take_back_terminal`, and `awaits_start` in `red/editor/terminals/state.blood`
- `red/editor/guide/commands.blood`: `act_for_guide`
- `red/editor/guide/starting_tests.blood`: the three tests
- `red/editor/events/finish.blood`: `take_changed_rules`, and its callers in `red/editor/plugins/events.blood`, `red/editor/rendering/frame.blood`, `red/editor/rendering/statusline/bar.blood` and `red/editor/guide/restore.blood`

**What's intended.** Only a terminal that Flare's step opens waits. One that the user opens still starts in the background, as before. If the program fails or takes too long, no trace is left: no window, no terminal, nothing for `u` to take back, and no plugin hears of it. The steps after it don't run. Separately, plugins hear once that the rules for drawing have changed, and the next real frame still gets the change, also when Flare draws a frame in memory between two steps.

Questions:

- Is there a way out of `act_for_guide` that leaves `awaits_start` on, so that the user's next terminal waits too?
- When a start is given up after two seconds, can its program still begin to run, or stay behind as a process, a thread or an open file?
- Does taking the terminal back restore everything that opening it changed: the zoomed window, the focus, the layout, the buffers, the mode?
- Can a change of the drawing rules get lost, or be told to plugins twice, with any order of steps, frames and plugin events?
- Can the wait block the editor for longer than two seconds, or run while something that the worker needs is locked?

Tests of the whole editor need a lot of memory, so reading is enough. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Put first what could end the editor, leave a program running, or lose text. Say what you only suspect. Leave out matters of taste, and don't change any files.
