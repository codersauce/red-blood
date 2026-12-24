model: astra
effort: high
kind: translate
write: red/editor/state/prompt.blood
write: red/editor/prompt/history.blood
write: red/editor/prompt/preferences_tests.blood
write: red/editor/actions/app.blood
write: red/editor/actions/search.blood
write: red/editor/construct.blood
write: red/editor/run_loop.blood
write: red/startup.blood
write: red/program.blood
write: red/preferences_writer.blood
check: blood check && blood lint red/editor red/startup.blood red/program.blood red/preferences_writer.blood && blood test red/editor -k history

# Remember commands and searches in preferences.json

`red/onboarding/preferences/` holds red's preferences, finished and tested, but the editor doesn't use it. The editor reads the two histories at startup into its own small `Preferences` struct and never saves them. Connect the two. The Rust: `src/editor.rs` 16821 to 16890 and 20190 to 20210, `src/preferences.rs`, and `src/main.rs` where it loads the store. **Improvement 4** (one worker saves, in order) belongs here.

- **Replace the struct** `red.editor.Preferences` with `red.onboarding.preferences.PreferencesStore`, one per editor, in memory for tests and recordings. `startup.blood` loads it with `PreferencesStore.load` inside the `Fs.PrivateRecords` layer, instead of its own `read_preferences`. A load error goes to the log, as in Rust, and the editor starts anyway.
- **Saving.** The editor never writes. Give it `Editor.take_preferences_job`, like `take_file_watch_request` in `file_watch/watcher.blood`. The main loop hands the job to the host, next to `Workers.submit_file_watch`. `red/preferences_writer.blood` runs `red.system.save.Worker.run` in a worker of its own, forked in `run_with_workers` like the others, inside `Fs.PrivateRecords`.
- **`record_command_deferred`** adds without asking for a save. `flush_command_history` asks for it. Keep the Rust's rule for when `:q` flushes. After the terminal is restored at the end, the last job is submitted, and `Saver.finish` waits for it. An error is logged as "failed to save command history: …" or "failed to save search history: …", and never ends the editor.
- **Two editors at once** each keep the entries of the other. `take_job` holds edits rather than a whole file, so this already works. Test it with two stores and one file.
- Remove the `todo.port` in `flush_command_history`, and the check of `red.config.disabled(.Sessions)` there.

Test, with names that contain "history": commands and searches come back after a restart, in order and limited to the Rust's number, a rejected `:q` saves, a preferences file that's damaged or readable by others behaves as in Rust, and recordings save nothing.

**Rules**

- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules. Leave out what's only for Windows, Helix, Husk or a detached session.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- Expected values come from the Rust or from running it, never from what your code returns.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change other tests, fixtures or `package.blood`. `tools/play-recordings` has to stay at 283 passed. Elsewhere, `red.config.disabled(.Sessions)` stays as it is. Reply with what a reviewer should look at first.
