on: editor-children
model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Shell commands and filters

Fill in the bodies of `red/editor/shell_command/{job,run}.blood` from `rust/red/src/editor/shell_command.rs` and `editor.rs`, and connect them: `:!cmd`, filters over a range such as `:%!sort`, `:jobs`, and stopping a command. `red/editor/state/children.blood` owns the service that starts programs, and it's finished. `red/editor/state/children_tests.blood` shows how to use it in a test.

Line numbers are in `rust/red/src/editor.rs`, unless another file is named:

- `15653` and `15668` call `parse_shell_command`, after resolving a filter's range. `21724` to `21746` start commands and filters and stop the selected one. Secrets stay hidden, as at `15642`, `20076` and `20184`.
- `editor/notifications.rs:805` uses `has_notification` for Ctrl-C in the message list (`ui/messages.rs:419`). Another job brings that list, so connect only the action.
- A filter keeps the raw output apart from the 60 KiB that the notification shows. If the document has changed or closed meanwhile, it changes nothing. Otherwise it edits by the document's ID and keeps the focus. A failed filter must never change the text.

What must not happen: a command that writes without end, ignores Ctrl-C or leaves a grandchild behind must not freeze the editor, fill the memory or keep red from closing. Test each of these three with a real `/bin/sh`, with a time limit, and leave nothing running.

The Rust's tests are in `editor/shell_command.rs` 710 to 795, `tests/editing.rs` 3538 to 4271 and `tests/detach.rs` 518 to 545. The recordings are those in `red/fixtures/editing.jsonl` and `lib.jsonl` whose name has `shell`. Play them with `play_recordings` from `red/editor/recordings/suite.blood`, as `red/editor/panes/resize_tests.blood` does.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
