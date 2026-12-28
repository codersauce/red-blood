model: ada
effort: high
kind: review

# Review: Flare together with red's terminals, its steps and the way back

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes. red can also show terminals in its windows, some of the user's own and some of an agent. Both were ported apart, and this change makes them know each other. It is an ordinary code review for correctness: find differences in behavior between the Rust and the Blood.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Rust:** `rust/red/src/editor/guide/{commands,consent,undo,requests}.rs` with their tests, `rust/red/src/editor/terminal_windows.rs` (`open_terminal_at`, `Place::Beside`, `show_new_terminal`, `reconcile_terminals`, `terminal_is_busy`, `busy_terminal_name`, `end`), `rust/red/src/window.rs` (`swap_adjacent`).

**Blood:** `red/editor/guide/{commands,consent,undo,restore,terminals,steps,outcome}.blood`, `red/editor/terminals/{open,place,service}.blood`, `red/editing/window/navigate.blood` (`swap_adjacent`).

**What's intended.** `CATCHUP.md`, "W34e", lists the places in the Rust. `IMPROVEMENTS.md` lists the planned changes of the design; nothing waits in the editor's loop (improvement 3). Where Rust red hangs because Flare no longer needs a search, the port follows red's later fix. 113 sessions recorded from the Rust (`red/fixtures/flare_terminals.jsonl`) all pass, so look above all for what they can't show: rare orders of events, a program that ends in the middle of a step, terminals of the agent, frozen output, several windows with the same terminal, limits, errors.

Questions:

- Can a step or `u` end a terminal in which something still runs, without the question that the Rust asks first?
- Does `u` bring back every window, terminal and focus that the Rust brings back, also after the user changed something in between?
- `WindowManager.swap_adjacent` swaps the windows and the leaves of a tree that is kept in a flat list. Can the two ever disagree, for example in nested splits, with a zoomed window or with a window ID that is used elsewhere?
- `show_for_guide` in `restore.blood` now prepares and draws a whole frame in memory between two steps. Does that use up or change something that the next real frame needs?

Tests of the whole editor need a lot of memory, so reading is enough. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Put first what could end the editor, end a program that is still running, or lose text. Say what you only suspect. Leave out matters of taste, and don't change any files.
