model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# The message history, notifications that stay, and problems in the settings

Fill in the bodies of `red/editor/actions/messages.blood`, `red/editor/notifications/{browser,persistent}.blood` and `red/editor/config_problems.blood` from `rust/red/src/editor.rs` and `editor/notifications.rs`, and connect them. The widget is finished in `red/ui/messages.blood`.

Line numbers are in `rust/red/src/editor.rs`, unless another file is named:

- `Messages` actions at `21575` and `21688` to `21719` go to `execute_messages`: `:messages`, Space `m`, `:jobs`, copying, dismissing and running a message's action. A click on the bottom row opens the history, `14461`.
- `editor/notifications.rs:495` refreshes only a visible history. Notifications that stay get in step at `editor/notifications.rs:519` to `577`. `editor/shell_command.rs:542` to `547` select a job there.
- Problems in the settings open at `3316`.

A dialog gets its keys in `events/runtime.blood` through `dialog_input` and `dialog_key_action`. Another job extends exactly that for the pickers right now, so use it and don't change it. A third job writes `shell_command/`. Until it's merged, `cancel_selected_shell_command` stops at `todo.port`, so leave tests that need it out and name them in your reply.

The recordings are those named `messages_*` in `red/fixtures/dialogs.jsonl`, 20 of them with 554 steps, and in `lib.jsonl` and `editing.jsonl` those whose name has `message`, `notification` or `config`. Play them with `play_recordings` from `red/editor/recordings/suite.blood`, as `red/editor/panes/resize_tests.blood` does. If only another job's part keeps one from passing, list its name, step and reason in your reply, and leave it out of your test by name.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
