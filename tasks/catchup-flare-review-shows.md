model: ada
effort: high
kind: review

# Review: Flare in the editor, what it shows and which keys it takes

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes. This is an ordinary code review for correctness: find differences in behavior between the Rust and the Blood.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Rust:** `rust/red/src/editor/guide.rs`, `rust/red/src/editor/guide/{keys,drawing,motion,places,sight}.rs` with their tests, `rust/red/src/guide/sight.rs`, `rust/red/src/ui/{guide,guide_arrows,guide_light}.rs`.

**Blood:** `red/editor/guide/{state,keys,drawing,light,motion,places,targets,sight,menus}.blood`, `red/ui/guide/`, `red/guide/sight.blood`, and where it's connected: `red/editor/rendering/{frame,motion,cursor}.blood`, `red/editor/events/process.blood`, `red/editor/actions/dispatch.blood`.

**What's intended.** `IMPROVEMENTS.md` lists the planned changes of the design; nothing waits in the editor's loop (improvement 3). The port has no terminals yet, so it leaves out what the Rust does with them. The recordings in `red/fixtures/flare.jsonl` and `flare_commands.jsonl` come from the Rust, and `red/editor/flare_recordings/` plays them. Most of them pass, so look above all for what they can't show: rare orders of events, limits, errors, a session that ends in the middle, text or files that change meanwhile.

Questions:

- Which keys, pastes, mouse events or resizes end up somewhere else than in the Rust, in any mode and with any dialog or panel open?
- What does the model get to see that it shouldn't, such as a file outside the project or a value that looks like a secret?
- Is something left on the screen, painted too often, or not painted at all?
- Can a very small screen, wide characters or a long answer end the editor?

A small test that shows a finding helps. Tests of the whole editor need `--dev` to stay within the memory limit. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Say what you only suspect. Leave out matters of taste, and don't change any files.
