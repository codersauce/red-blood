model: astra
effort: high
kind: translate
write: red/system/workspace_paths/
write: red/system/package.blood
write: red/search/walk.blood
write: red/search/package.blood
check: blood check && blood lint red/system && blood lint red/search && blood test red/system -k workspace && blood test red/search

# The files and folders of a project

Port `rust/red/src/workspace_paths.rs` to `red/system/workspace_paths/`, with `discover` (line 1) and `search` (line 355). It lists a project without what Git ignores, for the file picker and the file tree, and finds paths by a few letters. This task includes no improvement.

- `red/search/walk.blood` already walks a project with the same ignore rules, in parallel, and a test of its own compares it with Rust. Use the same rules, and don't write a second copy of them. If `red.search` has to share more for that, make the smallest change there. Its tests have to pass as they are. If `red.system` can't depend on `red.search`, put the folder at `red/search/workspace_paths/` instead and say so.
- `stream_workspace_files` hands out batches of 512, or what there is after 25 ms, from up to eight workers. Cancelling stops the walk soon, no task outlives the call, and an error isn't lost behind batches that came before it.
- `TreePathCache` keeps one root. A walk that's still running when the cache is dropped may finish, but its result must not come back into the cache. Dropping 100,000 names may not hold up a key.
- Ranking uses `pkg/skim`. The order has to be exactly Rust's. Where Rust's own order isn't fixed (`sort_unstable` with equal keys from a `HashMap`), the recording may show either one: say which lines that concerns, and compare those as a set.

The recording is `red/system/fixtures/workspace_paths.jsonl` (60 projects). `git` says whether the folder has an empty `.git`. `lists` has the eight combinations of the three options, `searches` the 14 queries, each without and with `directories_only`. Create the files in a `std.r#test.TempDir`. Rust ran with the ignore rules of a real home, so the test needs an empty one.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **The test plays every line of the recording and compares every value in it.** Count what you compared and assert the count, as `red/ui/recordings_tests.blood` does. Never skip a line or loosen a comparison. If a recording seems wrong, say so in your reply. `tools/recorder/red_parts/everyday.rs` shows how it was made.
- Also port the unit tests of the Rust file by name, where the recording does not cover them.
- The API is `pub` only where the rest of red calls it. Look at the callers in the Rust first.
- Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
