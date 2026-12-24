model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Searching the workspace from the editor

Fill in the bodies of `red/editor/workspace_search.blood` and `red/editor/state/workspace_search.blood` from `rust/red/src/editor.rs` 11591 to 11621 and the functions called there. The search itself is finished in `red/search/`.

Start a search, take over the first matches while it runs, remove it before its final result counts, and cancel it by the request's number. A late reply of a cancelled or replaced search changes nothing. Its worker gets told to stop before anything waits for it, also when red closes. The requests come from plugins, whose host arrives in phase 7. So connect the main loop's side and the shutdown, and keep the dispatch behind `unported_action`.

No recording of the editor covers this. Port the Rust's unit tests by name, and add tests for: the order of first matches and the final result, cancelling before, during and after the search, two searches at once, a folder that doesn't exist, and closing red while a search runs. Each test makes its own small folder.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
