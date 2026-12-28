model: ada
effort: high
kind: review

# Review: Flare together with red's terminals, what it tells the model and who gets the keys

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes. red can also show terminals in its windows, some of the user's own and some of an agent. Both were ported apart, and this change makes them know each other. It is an ordinary code review for correctness: find differences in behavior between the Rust and the Blood.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Rust:** `rust/red/src/editor/guide/{sight,requests,keys,motion,places}.rs` with their tests, `rust/red/src/editor/shared_terminals.rs` (`replace_mentions`), `rust/red/src/editor/terminal_windows.rs` (`own_terminals`, `active_live_terminal`, `focused_terminal`, `active_window_has_keyboard`, `default_shell`), `rust/red/src/editor/rendering.rs` (the mode in the status line).

**Blood:** `red/editor/guide/{sight,handover,terminals,keys,motion,goto,places,changes,state}.blood`, `red/editor/terminals/keys.blood`, `red/editor/rendering/statusline/bar.blood`, `red/shared_terminals/mentions.blood`.

**What's intended.** `CATCHUP.md`, "W34e", lists the places in the Rust. `IMPROVEMENTS.md` lists the planned changes of the design; nothing waits in the editor's loop (improvement 3). Where Rust red hangs because Flare no longer needs a search, the port follows red's later fix. 113 sessions recorded from the Rust (`red/fixtures/flare_terminals.jsonl`) all pass, so look above all for what they can't show: rare orders of events, a program that ends in the middle of a step, terminals of the agent, frozen output, several windows with the same terminal, limits, errors.

Questions:

- What does the model or the agent get to see that it shouldn't, such as an agent's terminal, a terminal's title or output, or a mention that shares a terminal which the user didn't name in the current question?
- Which keys, pastes or mouse events end up somewhere else than in the Rust while a terminal has the focus, with Flare open, closing or closed, with a dialog or panel open, and with `disable_ai`?
- Does `replace_mentions` treat every text as the Rust does: a trailing `-`, `@shell/tools`, an email address, other scripts, `@` at the end, two mentions side by side?
- Can a step that needs a file act on a terminal, or the light and arrows point at a wrong place in one?

Tests of the whole editor need a lot of memory, so reading is enough. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Put first what could end the editor, end a program that is still running, or lose text. Say what you only suspect. Leave out matters of taste, and don't change any files.
