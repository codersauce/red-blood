model: ada
effort: high
kind: translate
write: red/editor/input/macros.blood
write: red/editor/input/macro_play.blood
write: red/editor/input/macros_tests.blood
write: red/editor/state/input.blood
write: red/editor/actions/edits.blood
write: red/editor/events/batches.blood
write: red/editor/events/process.blood
write: red/editor/run_loop.blood
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --timeout 120

# Play macros in the editor

Port playing recorded macros from `rust/red/src/editor.rs`: `FileMacroPlayback`, `play_macro`, `drain_macro_replay`, `macro_events_from_notation`, `single_macro_token_character`, `normalize_macro_register`, and the `PlayMacro` arm. Recording them is in `red/editor/input/macros.blood` already. "`macros/record`" and "`macros/play`" in `PLAN.md` describe the split; here both sit in `red/editor/input/`. Improvement **7** from `IMPROVEMENTS.md` applies to how a macro's edits get published and painted. Nothing else from there.

**What has to hold**

- vimlet owns the recorded keys and the limits. Red turns them into events and sends each through the same path as typed ones, so mappings, pending keys, counts, dot, undo and nested macros behave as in Rust red.
- A long macro shows progress and stops on Ctrl-C, as `edit_batch.rs:302` describes. Keys typed in the meantime aren't lost. After a stop or an error, the undo step is closed, nothing keeps playing, and the next key works normally.
- A macro that calls itself ends with Rust red's message at the same depth and the same number of keys.
- A macro in Insert mode, one that switches buffers, and one that quits the editor all have to work.
- `counted_macro_playback_runs_the_register_repeatedly` in `red/fixtures/editing.jsonl` passes. Play it in your test the way `red/editor/recordings/suite_tests.blood` does.
- Rust red has tests with macros in `src/editor.rs` and in `src/editor/edit_batch.rs`. Port them by name, unless they need something that isn't ported.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Another session changes the arms for text objects in `edits.blood` right now, so keep your change there small.
- Files stay under 500 lines, functions at about 60. Do not touch other files. Never skip or loosen a check.

Reply with how a macro moves through the main loop, what a reviewer should look at first, and anything that you couldn't express or test.
