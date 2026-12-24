model: ada
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# The one owner of all child programs

Fill in the bodies of `red/editor/state/children.blood` from `rust/red/src/editor.rs`, and connect them to the main loop. The service itself is finished in `red/system/`, with its own thread. One host owns it and lends it to shell commands, Git and later language servers through `Services`.

Line numbers are in `rust/red/src/editor.rs`: 11809 calls `service_children`. `child_events_pending` and `directory_watch_deadline` take part in the decision how long to wait. Shutdown happens at 2562 and 9630 to 9636.

What matters:

- A worker puts its reply in the queue before it wakes the loop. The loop takes a limited number each time, asks for another turn if there are more, and draws once. No wake-up may get lost, and an idle editor must not spin.
- A lost terminal leaves the host alive. Stopping red doesn't: it refuses new programs, waits for the workers, reports programs that it couldn't stop, and then closes the service. That mustn't hang if a program ignores signals or a grandchild keeps the pipes open.
- Crash recovery and saving come first. Nothing here may delay them or run before them at shutdown.

Write tests for: many replies with one wake-up, stopping while a program is starting, a lost terminal compared with stopping, and an idle loop that stays idle. Tests start only `/bin/sh`, `/bin/cat` or `/bin/sleep`, and leave nothing running. The bodies of `shell_command/`, `directory/` and `external_url.blood` belong to other jobs.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
