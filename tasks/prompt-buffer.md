on: text-area
model: astra
effort: high
kind: translate
write: red/ui/prompt_buffer/
write: red/ui/selection_tests.blood
write: red/ui/package.blood
write: red/editing/textarea/
check: blood check && blood lint red/ui red/editing && blood test red/ui --all-reaching && blood test red/editing --all-reaching

# The prompt field

Fill in the bodies in `red/ui/prompt_buffer/`: `buffer.blood`, `events.blood` and `history_search.blood`. The Rust is `rust/red/src/ui/prompt_buffer.rs`. It's the multi-line field in which people write to an agent, with a history, a search in it, and three rules for what Enter does. It builds on `red/editing/textarea/`, which a job before this one filled in. This task includes improvement **13** (`red.editing.LineField` holds the search text) and nothing else from `IMPROVEMENTS.md`.

The recording is `red/ui/fixtures/prompts.jsonl`: 200 sessions with random keys. `tools/recorder/red_parts/dialogs.rs`, function `prompt`, shows how each was played and what every value means.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **The test plays every session of the recording and compares every value of every step.** Count what you compared and assert the count, as `red/ui/recordings_tests.blood` does. Never skip a step or loosen a comparison. If a recording seems wrong, say so in your reply.
- If a session differs because of `red/editing/textarea/`, fix it there and add a test next to it. Say in your reply what was wrong.
- Port the unit tests of the Rust file by name, where the recording doesn't cover them. Also port the unit tests of `rust/red/src/ui/selection.rs` into `selection_tests.blood`, for `FollowTailViewport`.
- Keep the signatures. The plugin composers of phase 7 are being written against them right now.
- Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
