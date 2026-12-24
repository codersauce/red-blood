model: astra
effort: high
kind: translate-unproven
write: red/editor/file_watch/
write: red/editor/service_background.blood
write: red/file_watch.blood
write: red/program.blood
check: blood check && blood lint red/editor && blood lint red

# Notice files that change on disk

Replace every `todo.port` in `file_watch/watcher.blood`, `file_watch/conflicts.blood` and the three for file watching in `service_background.blood`. Then start the worker in `red/program.blood`. Its code beyond a few lines goes to a new `red/file_watch.blood`, with the namespace `red.program`. This task includes **improvements 2 and 7** from `IMPROVEMENTS.md`, and nothing else in there.

- Blood's `watch` package reports the changes. Read its source in `third_party/blood-packages`. It watches folders with everything below them, and can't stop watching one, so filter its reports, and build it again when a folder is no longer needed.
- **The system's reports are only hints.** The check every 250 ms stays, also when the watcher fails to start or stops. Only the editor's thread reads files and changes buffers.
- A hidden document gets reloaded without being shown. A modified one is never overwritten.
- Closing the editor ends the worker right away, without waiting for a timeout.
- `red.config.disabled(.FileWatching)` stays as it is. I switch it on when I merge.

Write `file_watch/file_watch_tests.blood` with the 11 tests of `editor/file_watch.rs`, with real files where the Rust uses them. Add one for the worker: it reports a change, a new file and a deleted one, and stops.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. `tools/play-recordings --3c` plays red's recordings, and tests the rest once everything is merged. `tools/play-recordings` has to stay at 274 passed and 0 failed.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
