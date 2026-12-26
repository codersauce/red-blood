model: ada
effort: high
kind: review

# Review: Flare in the editor, what it does

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text, and its lines that begin with `>` are steps that the editor takes. This is an ordinary code review for correctness: find differences in behavior between the Rust and the Blood.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

**Rust:** `rust/red/src/editor/guide/{requests,commands,consent,late,undo}.rs` with their tests, `rust/red/src/guide/{script,reach}.rs`.

**Blood:** `red/editor/guide/{service,session,requests,question,commands,steps,outcome,consent,late,undo,changes,restore,handover,goto}.blood`, `red/guide/{script,reach,catalog}.blood`, and where it's connected: `red/editor/agent/service.blood`, `red/editor/plugins/lifecycle.blood`, `red/editor/detached/turn.blood`, `red/providers/flare/running.blood`.

**What's intended.** `IMPROVEMENTS.md` lists the planned changes of the design; nothing waits in the editor's loop (improvement 3). The port has no terminals yet, so it leaves out what the Rust does with them. The recordings in `red/fixtures/flare.jsonl` and `flare_commands.jsonl` come from the Rust, and `red/editor/flare_recordings/` plays them. Most of them pass, so look above all for what they can't show: rare orders of events, limits, errors, a session that ends in the middle, text or files that change meanwhile.

Questions:

- Can the model do anything that the Rust asks the user about first, or refuses?
- Can an undo of Flare's work take away something else, or leave a part of it?
- Can an answer that belongs to an earlier question, session or file still act?
- Can text get lost, or can the editor stop, hang or stay awake for nothing?

A small test that shows a finding helps. Tests of the whole editor need `--dev` to stay within the memory limit. Reply with the findings, the most serious first, each with the file and line in both versions, what a user would notice, and the repair. Say what you only suspect. Leave out matters of taste, and don't change any files.
