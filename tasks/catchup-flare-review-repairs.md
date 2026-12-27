model: ada
effort: high
kind: review

# Review: the repairs of Flare after its first review

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes. This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**What to read.** Two commits: `git show dd2677f3 -- red` and `git show dcd15bee -- red`. They repair what an earlier review found. The Rust is in `rust/red/src/editor/guide/` and `rust/red/src/editor.rs`, the rest of the Blood in `red/editor/guide/` and `red/editor/{run_loop,interactive_turns}.blood`. `BUGS.md` describes the endless search of the Rust, which the port must not have.

What each repair is for:

- A search that is over but not needed any more is dropped in `run_guide_command`, before it counts as something to wait for.
- A search that nobody waits for any more ends its worker (`DefinitionSearches.abandon`, `end_dropped_search`).
- After the user agreed to quit, nothing else runs before the editor ends (`finish_guide_answer`, `guide_quits`, `settle_plugin_input` and its callers).
- Questions and late results count their time from when they begin, not from the start of the turn (`guide_time`).
- Keys that a macro or a repeated change plays go to Flare when it has the keyboard (`resolve_replayed_event`).
- After a step, only the texts from before are copied, not those from after (`changes.blood`).

Questions:

- Does each repair do that in every order of events, in the normal loop, in a detached editor and during a macro?
- Has one of them a mistake of its own? Can a quit get lost, run twice, or come from an older answer? Can `abandon` end a search that is still wanted? Can `guide_time` mix two clocks?
- Do the tests in `red/editor/detached/{guide_tests,guide_search_tests}.blood` fail without the repair?

A small test that shows a finding helps. Tests of the whole editor need `--dev` to stay within the memory limit. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say what you only suspect. Leave out matters of taste, and don't change any files.
