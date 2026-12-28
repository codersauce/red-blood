model: ada
effort: high
kind: review

# Review: Flare together with red's terminals, waiting for a program to start

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes. red can also show terminals in its windows, some of the user's own and some of an agent. Both were ported apart, and this change makes them know each other. It is an ordinary code review for correctness: find differences in behavior between the Rust and the Blood.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Rust:** `rust/red/src/editor/terminal_windows.rs` (`open_terminal_at`), `rust/red/src/editor/guide/{commands,late,undo,requests,consent}.rs`.

**Blood:** `red/editor/guide/{late,outcome,commands,undo,terminals,restore,steps,service}.blood`, `red/editor/guide/starting_tests.blood`, `red/editor/terminals/service.blood`, `red/terminal/session_output.blood` (`is_starting`).

**What's intended.** In Rust red a terminal's program has started or failed when the step ends. In the port it starts a moment later, on another thread, because nothing waits in the editor's loop (improvement 3 in `IMPROVEMENTS.md`). So a step that opens a terminal now has a late result, `AwaitedResult.Start`, like a step that waits for a language server. The steps after it wait. If the start fails, `forget_failed_start` puts back what `u` could take back before. What the user sees in the end has to be the same as in Rust red.

Questions:

- Can the wait last too long, never end, or end too early? Think of `terminal.toggle`, `terminal.new` with and without a side, a terminal that already runs, a program that ends at once, and a user who types, clicks, presses `u` or Escape, or asks something else in the meantime.
- Is the undo right in each case: a first step, a later step of the same request, and an earlier request that could still be taken back?
- Can an approved step, or an offer, go on although the start before it failed?
- `show_for_guide` in `restore.blood` now keeps `viewport_rules_changed` for the next frame. Is that enough, and does it do any harm?

Tests of the whole editor need a lot of memory, so reading is enough. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Put first what could end the editor, end a program that is still running, or lose text. Say what you only suspect. Leave out matters of taste, and don't change any files.
