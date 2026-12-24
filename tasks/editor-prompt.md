model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Completing commands in the prompt, and the history of pickers

Fill in the bodies of `red/editor/prompt/completion.blood` and `red/editor/prompt/picker_history.blood` from `rust/red/src/editor.rs`, and connect them. What completes a line is finished in `red/commands/` and `red/ui/`.

Line numbers are in `rust/red/src/editor.rs`: Tab and Shift-Tab call `complete_command_line` at 16981. The choice gets reset at 16961 to 16996, 18371 and 31100. The history of pickers comes back at 21886 to 21908 and gets recorded at 21929. Another job connects the pickers right now, so for their history write the functions and their unit tests, and connect only `RecordPickerHistory`.

The recordings are all 54 in `red/fixtures/prompt.jsonl`, with 1635 steps, and the ones in `lib.jsonl` whose name has `history` or `complet` without `lsp`. Play them with `play_recordings` from `red/editor/recordings/suite.blood`, as `red/editor/panes/resize_tests.blood` does. Some runs in `prompt.jsonl` press Enter on `help`, `messages`, `commands` or `syntax`, which other jobs bring. If only that keeps a recording from passing, list its name, step and reason in your reply, and leave it out of your test by name.

File names are completed too, but no recording has them. Compare them with the Rust's unit tests, in a folder that the test makes itself.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
