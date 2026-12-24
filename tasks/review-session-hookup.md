model: ada
effort: high
kind: review

# Look for lost edits where sessions meet the editor

Commit `d0a5b38` connects saved sessions and the journal to the running editor. Review that commit and the code it calls: `red/editor/session/{journal,panes,restart,revisions,snapshot,restore}.blood`, `red/editor/run_loop.blood`, `red/editor/service_background.blood`, `red/editor/events/process.blood`, `red/editor/actions/{app,execute}.blood`, `red/editor/state/sessions.blood`, `red/program.blood`, `red/startup.blood` and `red/session_writer.blood`. "Crash safety" in `PLAN.md` says what has to hold, and improvement 28 in `IMPROVEMENTS.md` what's saved when. The main session wrote it.

It has passed 800 random runs in which the editor got killed or trapped while someone typed, with everything typed brought back. So look at what those don't reach:

- Edits that don't come from a key: a reload after a change on disk, a paste, undo and redo, saving, and a macro.
- Several buffers and windows, a buffer without a name, one that gets closed, and `:cd`.
- The order at the end of an action, at a snapshot and when quitting: can an edit be in neither the snapshot nor the journal, or in both?
- A disk that refuses a write, for the snapshot, the journal and the workspace: does the editor keep going, does it say so, and does the next snapshot hold everything?
- The first screen after `--resume`: when does the old journal go away, and what if red ends before that?

**How to review**

- Prove each finding with a small test or program in a scratch folder, and give the shortest way to get there. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments.
- Reply with the findings, the worst first, each with file and line. Leave out matters of taste. If a part is fine, say so in one line.
