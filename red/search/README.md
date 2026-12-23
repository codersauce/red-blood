# Workspace search

This is the contract for the port of `crates/red-workspace-search`. Search bodies deliberately trap in `todo.port`. Where a signature has effects, the stub also connects the relevant calls so Blood checks the service, failure and worker boundaries. The single job, read and row in those stubs still need their loops.

## Implementation jobs

Rust line numbers below are in `src/lib.rs` unless otherwise indicated. Keep the private entry points shared between files as free functions. Blood limits private companion methods to their defining file.

| Job | Files | Rust | Boundary |
| --- | --- | --- | --- |
| 1. Pattern and row | `pattern.blood`, `detail.blood` | 20–22, 96–102, 205–246 | Compile once, find ordered spans, project onto the display window. Test these on byte slices. |
| 2. Streaming reader | `reader.blood` | 120–123, 146–158, 175–207 | Own the descriptor and reusable buffers. Deliver complete candidate lines to job 1 and accepted rows to job 3. |
| 3. Search lifetime | `search.blood`, `collect.blood` | 24–30, 49–115, 125–143, 160–173, 247–262 | Own the run, preview and outcome. Join all workers on every exit. |
| 4. Traversal | `walk.blood` | 32–47, 116–138, 175–188 | Schedule directories and files, resolve ignore rules, preserve relative paths and the first error. |
| Integration | `recordings_tests.blood`, `freshness_tests.blood` | `tests/freshness.rs` 8, 61, 96 and `tools/recorder/crates/src/search.rs` | Run all tests and time the whole request on the same machine as unindexed Rust. |

The optional letter-pair index would belong to `WorkspaceSearch`. Rust looks it up after compiling (103–107) and checks candidates after the file-type test, before opening (178–186). Any future skip must be safe after replacement or an ignore-rule change. No part of this API depends on it.

## Caller and workers

- `src/plugin/host.rs` 23–32 and `src/plugin/runtime.rs` 1870–1888, 2548–2553 deserialize a flat request. Require `pattern` and `regex`. Default the three visibility flags to false. Generation, request ID and the picker preview switch belong to the caller.
- Follow `src/editor/workspace_search.rs` 18–80 with one request worker in the editor's long-lived task scope. Capture the cwd and environment before dispatch. `from_env` should follow `walk.resolve_global_ignore_env` for empty HOME and USERPROFILE. Only the two environment paths are retained. Resolve the root for the request and reload the config and ignore files each time.
- The editor keeps a `CancelSource` in the pending entry. Enqueue an owned root, query, request metadata and `source.share()` for the worker. On removal cancel and close the editor's handle immediately. The worker closes its share even for a refused or abandoned request. Closing alone does not cancel. Close the input and drain any unconsumed handles on shutdown. This lets the editor forget an individual request without detaching threads or retaining a borrowed scope token.
- The request worker provides a `FirstRow` layer that forwards an owned picker event by request ID to the editor's existing event queue. Publish synchronously under the outcome lock, before pushing the first row. Never block on the UI or take this lock again. A stored closure cannot cross this boundary. A separate preview channel would require draining it and ordering it against completion. A layer can borrow the row and the tests can cancel at precisely this point. Always offer the first row, even with picker preview disabled.
- The worker sends completion after the search returns. Discard stale events by request ID/generation. Keep the 2 MiB payload cap, non-UTF-8 path handling and location conversion in the editor (87–132). The preview row equals the first result in arrival order. Only the recording test sorts.
- An empty pattern succeeds before any filesystem access. Otherwise compile even if already cancelled. Only pattern refusal fails the call. Retain the first walk/open/read error under the same mutex as the rows. Keep earlier rows on cancellation. The **501st** row sets both `truncated` and `full`. The **257th** span sets only `truncated`. A preview that cancels the search still gets its row inserted.

## Traversal

Use `std.tasks.par_for` over at most eight worker slots, bounded by pool width. Each borrows the same run and walker and constructs one reusable searcher. In Blood 0.0.19 a direct `fork` over these two aggregates failed the worker check. The parallel callback passed and ran with the shared mutex, channel, cancellation source and preview layer.

Queue child directories, share batches of files from wide directories and scan the short remainder locally. Count queued **and active** jobs. Increment before publishing, decrement on retirement, close on the last retirement. On stop, close the queue to wake receivers and let workers exit without draining all files. A token alone cannot wake `recv`. Release the channel after joining. Avoid blocking producers on a full queue with no free worker. A single worker must make progress.

Use `walk.Ignore`'s tiered byte rules and repository boundaries with the policy of `walk.GitIgnorePolicy.Always`. Start with rules above the explicit root. Preserve nested repository resets, negations, global rules, `.git/info/exclude`, `.gitignore`, `.ignore` and `.rgignore`. An explicit root is exempt from entry filtering. Never descend into or return nested `.git` or `.bare`, even when hidden and ignored entries are enabled. Test hidden independently of ignored. Malformed ignore rules in the recordings do not become file errors.

Keep the Rust compatibility exception in `global_ignore` alone. Use `walk.resolve_global_ignore(home, xdg_config_home)` except when the configured `excludesFile` value itself contains a space. Then use the default Git ignore location (XDG or `~/.config/git/ignore`). Spaces introduced by expanding HOME do not count. A quoted path without a space still works. Delete this exception if Rust fixes the bug.

`walk.Walk` is serial and does not follow links. The descriptor-based helpers in `walk/par_walk.blood` require direct libc access, which this package cannot provide. Use `Fs.list_lossless`, `stat_follow_os` and the directory's ancestor file IDs. Compare ancestors only, so two names for the same file or subtree both survive. Keep the original spelling, including the root's trailing slash in loop errors. Preserve OS error numbers and do not turn dangling links into silent misses. Carry `OsPath` all the way to the picker. One open portability issue is that `list_lossless` returns raw leaf names but takes a UTF-8 directory name. Descending through a non-UTF-8 directory needs descriptor access or a lossless listing API. Do not substitute a lossy path.

## Pattern and reader

1. Escape metacharacters for fixed strings. For regex input, use a scoped wrapper like Rust's `(?:...)`. The closing parenthesis matters for an extended-mode trailing comment. Parse with `regex.parse_runtime_bytes("(?um:...)")`, inspect `Parsed.info()`, and reparse with `(?uim:...)` when smart case calls for folding. Smart case needs a literal and no uppercase literal. Ignore uppercase letters in escape names. The recorded `[[:upper:]]` alone stays exact. `has_upper_literal` is only half the test, and an empty required-literal list does not imply an absence of literals. The recorded `\x4B` is a literal capital K. Honor local flag overrides. Reject explicit LF, NUL and lookaround, including the negative lookahead Blood accepts. A class that can consume LF is not grounds for refusal. Runtime budgets admit the recorded `a{100000}`.
2. Compile the final tree with `regex.pike_from_parsed`. Use the longest useful `info().required_literals` entry from that same tree. For exact bytes use `std.bytes.find`. For a folded pair use `regex.fast_icase_pair_new` once and `fast_icase_find_from` with an exclusive bound of `len - needle.len() + 1` after checking the lengths. Fall back to every line when there is no safe filter. A folded ASCII word containing s or k may match ſ or K. Never infer a required ASCII substring from the original query.
3. Open the file and read bounded chunks, without mmap or assuming a stable size. Reuse capacity, reset decoder and counters for each file, retain the unfinished suffix and grow for oversized lines. Scan only newly appended bytes for delimiters while growing. Short reads need not be EOF. Check stop before reads, during candidate iteration and between span searches. A single Pike call on a huge unbroken line has no cancellation hook. Do not split an arbitrary regex at a buffer boundary to shorten it.
4. Detect and strip a leading UTF-8 or UTF-16 BOM, including across short reads. Transcode UTF-16 in the indicated order, carrying an odd byte or surrogate across reads. Without a BOM keep raw bytes for matching. Check for NUL **after** decoding and **before** delivering lines from a refill. Discard that refill and stop the file. Earlier delivered buffers survive. In the binary tree neither of the early lines in `later line` survives, `far` fills the result, and the lone hit just before NUL in `farther` is absent. The exact refill boundary deserves its own regression test when the reader is implemented.
5. Search complete buffered lines for the filter. Locate the enclosing LF boundaries, count skipped LFs with `std.bytes.count_byte` and verify the entire candidate line without LF. Keep CR. Advance past that line even on a false positive. Do not invent a final empty line after LF. This keeps `$`, `\s`, `[^a]`, `(?s).` and `\r` line-local.
6. Call `regex.find_first_bytes` with reusable `PikeWork` and offsets into the original line. Suppress an empty match at the end of the previous match and advance one **byte** after an empty match. Plain `pike_unicode` rounds a continuation-byte offset up. The scoped Unicode flag inside a byte-mode parse preserves all four empty-match positions in `世`. Avoid collecting unbounded matches and avoid the default matcher's different alternative ordering.
7. Subtract one from the sink line number. Keep all retained byte spans. Start the display up to 1,024 bytes before the first span, back up over continuation bytes, then similarly round down the end at most 2,048 bytes later. Use `std.text.from_utf8_lossy` on the window and trim all trailing CRs. Count scalars of each independently decoded, clamped prefix **before** trimming. A raw-byte match can end inside a scalar. Include highlights only for `lo < end && hi > start`, including interior empty spans.

## Measurements

Local Blood 0.0.19 release probes on `rust/red`, eight workers, 1,429 files, 53,231,647 bytes. Quitting at binary refills reduced reads to 42,594,364 bytes for the three exhaustive scans. Times are warm medians in milliseconds. No local ripgrep crates were available for a same-machine comparison.

| Query | Every line, prelisted | Required literal, prelisted | Parallel listing and filtered scan |
| --- | ---: | ---: | ---: |
| `scroll_offset` | 34.3 | 19.1 | 20.5 |
| `nowhere to be found` | 30.2 | 18.4 | 20.7 |
| `fn \w+_line\(` | 33.5 | 21.3 | 21.4 |
| `self` | 1.8 | 1.6 | 2.2 |

The first two columns used Unicode Pike, five timed runs after one warmup, 64 KiB reads and an atomic hit counter. A separate unsorted serial `Walk` took 20.7 ms. The last column used the scoped byte-mode parse, eleven timed runs after one warmup, live directory listings, batches of eight and local remainders, LF counting, a locked hit count and one preview notification. It used an allowed-path set from a prior walk instead of loading ignore rules during timing. The exhaustive scans found 6, 0 and 164 matching lines. The common query stopped on overflow.

These probes exclude full span enumeration, display construction, transcoding and pattern setup. They establish the cost of the scan strategy only. The 20% target is **unverified and at risk** for exhaustive searches. The serial walk plus per-line design already exceeds the supplied timings. Benchmark the finished parallel search against unindexed Rust before claiming parity.

## Tests

Run from the checkout root as a non-root user with `tools/limited --gb 4 --seconds 60 -- blood test red/search --show-output`. The recordings test uses a private home per tree and `/bin/chmod` for the permission cases. It compares every field, normalizes the temporary directory to `PLACE` in errors and allows different nonempty refusal messages. A Blood trap skips deferred cleanup. Temporary test folders are under `red/search`.
