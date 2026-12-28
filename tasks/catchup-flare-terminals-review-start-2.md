model: ada
effort: high
kind: review

# Review: Flare together with red's terminals, waiting for a program to start

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes. red can also show terminals in its windows, some of the user's own and some of an agent. Both were ported apart, and this change makes them know each other. It is an ordinary code review for correctness: find differences in behavior between the Rust and the Blood.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Rust:** `rust/red/src/editor/terminal_windows.rs` (`open_terminal_at`), `rust/red/src/editor/guide/{commands,late,undo,requests,consent}.rs`.

**Blood:** `red/editor/guide/{late,outcome,commands,undo,terminals,restore,steps,service}.blood`, `red/editor/guide/starting_tests.blood`, `red/editor/terminals/service.blood`, `red/terminal/session_output.blood` (`is_starting`).

**What's intended.** In Rust red a terminal's program has started or failed when the step ends, because red waits for it. In the port a worker's thread starts it, and the editor normally hears of a failure in a later round. An earlier version let the step end first and handled the start as a late result, which left too many gaps. Now `wait_for_terminal` in `terminals.blood` waits in the step itself, for 2,000 looks a millisecond apart. If the start fails, the terminal is taken back before anyone judges the step. If it takes too long, the step has failed, the next steps don't run, and `u` can take the terminal back. The start of a program is not among the waits that improvement 3 removes. Look at `git show HEAD~1` for the change.

Questions:

- Is the order after a failed start the same as in Rust red: focus, windows, zoom, message, what changed, what `u` takes back, and what the model hears?
- Is there still a way for a later step, an approved one or an offer to run although the start failed or isn't known?
- Can the wait keep the worker from starting the program, for example through a lock, a full pipe or a wake that nobody reads? Is the newest terminal in the list always the one that the step opened?
- What happens if the program fails after those two seconds, or if the user presses `u` while it's still starting?
- `viewport_rules_changed` and the new `frame_needs_rules`: do plugins hear of the change once, and does the next real frame always look at the rules?

Tests of the whole editor need a lot of memory, so reading is enough. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Put first what could end the editor, end a program that is still running, or lose text. Say what you only suspect. Leave out matters of taste, and don't change any files.
