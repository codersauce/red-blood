model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Folder listings, watching folders, Git status and opening links

Fill in the bodies of `red/editor/directory/{listing,watchers,git_status}.blood` and `red/editor/external_url.blood` from `rust/red/src/editor.rs` and `editor/rendering.rs`. The service that starts programs is finished in `red/system/`. Another job writes the bodies of `red/editor/state/children.blood`, which owns that service, right now. So give your code the events it would deliver, and test Git and the link opener with a fake child.

Line numbers are in `rust/red/src/editor.rs`, unless another file is named:

- Listings: 11547 to 11559, with a path that's fixed before the scan. Watching: 11784 to 11804, polled at 9894, which emits `filesystem:changed:{id}`. Keep the 250 ms default, the 100 ms minimum, the flat signatures from metadata and the limit of 50,000 entries.
- Git for plugins: 11623 to 11647. Git for the status line: `editor/rendering.rs:4174` and 4410 to 4442, only for `GitChanges` and never while drawing. A reply counts only for the current program and folder.
- Links: 15150 and `editor/markdown_links.rs:387`. The check of the scheme at 20581 to 20592 stays before `open_external_url`.

Watching here means polling, as in the Rust. It has nothing to do with `file_watch/`. Connect the status line and the links. The requests of plugins stay unconnected, because their host comes in phase 7.

Tests in the Rust: `editor.rs` 41716 to 42177, 49556 and 51023 to 51215, `editor/rendering.rs:5781`. `git status` may be started in a test, in a repository that the test makes itself with an empty home and `GIT_CONFIG_GLOBAL=/dev/null`. No test may start `open` or `xdg-open`.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and two other sessions work on language servers and plugins. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the recordings or the Rust, never from your own port.** Where a test uses recordings, count what you compared and assert the count. Never skip a step, loosen a comparison or change a recording. If a recording needs something of a later area, name it in your reply with the exact reason.
- Also port the Rust's unit tests by name, where the recordings don't cover them.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Don't touch anything outside of `red/editor/`, unless this task names it.
- `red/editor/file_watch.blood` and `file_watch/` are finished. Don't build a second file watcher.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
