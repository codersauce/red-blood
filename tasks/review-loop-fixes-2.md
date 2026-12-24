model: ada
effort: high
kind: review

# Review: the second round of fixes in the main loop

Compare with the Rust that the comments name, mostly `rust/red/src/editor.rs`. Claude changed these after your last review, some of them because a new tool, `tools/compare-keys`, plays random keys in Rust red and in the port and compares the state after each key:

- `red/editor/events/process.blood`, `process_action_event`: a key without an action now settles the view right away, as Rust does by drawing. And each action notes cursor damage, even a motion that goes nowhere.
- `red/editor/run_loop.blood`, `publish_resize`: clears the last message and `half_page_keeps_screen_row`, and checks the bounds before the view settles, like Rust's `NotifyPlugins` action.
- `red/editor/actions/dispatch.blood`: Vimlet's input no longer resets `half_page_keeps_screen_row`.
- `red/editor/input/key_actions.blood` and `run_loop.blood`: a count continues after a suspend, and a failed stop drops the rest of the binding.
- `red/program.blood`, `parse_args`: `--help` and `--version` win over a later argument that isn't valid UTF-8.

Look for what these break: a paste or a batch of fast keys (time and result), sensitive input in a dialog, a resize while a search, a prompt or a dialog is open, a resize to a tiny or an unchanged size, a message that should survive a resize or a suspend, a count of 65,535 on a binding with Suspend, mouse events, and work that now runs for keys that did nothing before.

Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Reply with the findings, the worst first, each with file and line on both sides, and one line for each part that's fine.
