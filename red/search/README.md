# Workspace search

`red.search` searches a directory tree or a single file for red’s picker.
Each request reads the current files and ignore rules. Results arrive one row
per matching line. There is no index and no guaranteed order across files.

This example runs from the checkout root.

```blood
provide { std.sys.Host, std.tasks.PoolTasks } {
    let engine = red.search.WorkspaceSearch.from_env()
    let cancel = std.tasks.CancelSource.new()
    defer std.tasks.CancelSource.close(move cancel)
    let root = std.path.OsPath.from_str("red/search/search.blood")
    let query = red.search.Query { pattern: "pub struct Query", regex: false }
    let result = engine.search(root, query, cancel)?
    assert result.error.is_none() && result.matches.len() == 1
    assert result.matches[0].spans[0].start == 0
}
```

## Calls and results

Capture the root and call `from_env` before dispatching work. It saves the home
and XDG config paths. Both fixed strings and regexes use smart case. A pattern
with a literal and no uppercase literal ignores case. Local regex flags still
apply. Empty input succeeds without touching the filesystem. Invalid patterns
fail with `Refused`, even if the caller already cancelled. File errors leave
other results intact and set `Outcome.error` to the first diagnostic.

`Query.visibility` defaults to excluding hidden and ignored entries and skipping
symlinks. Set `hidden`, `ignored` and `follow` independently. Negated ignore
rules can admit hidden names. The explicit root is exempt from filtering.
Nested `.git` and `.bare` entries are always excluded. Followed links retain
their spelling. Loop detection compares file IDs along the current ancestry.

- `path` is relative to the root and empty for a single-file root. `line` starts at zero.
- `spans` are half-open byte ranges in the whole line after BOM decoding, without LF.
- `detail` displays up to 2,048 source bytes around the first hit, decoded lossily.
  `detail_matches` counts Unicode scalars from the start of that window **before**
  trailing CRs are trimmed. Clamp highlights to the displayed length when drawing.
- The 501st matching line stops the search. The 257th occurrence on a line
  stops span collection for that line only. Either sets `truncated`.

## Preview and cancellation

Provide a shareable `FirstRow` layer and call `search_with_preview` to receive
the first row. `publish` runs synchronously under the result lock before
insertion. Copy anything needed later. Never wait for the UI or re-enter the
search from the callback.

Share a `CancelSource` with the request worker and close each owned handle.
Call `cancel()` to stop. Closing a handle alone does not cancel. Collected
rows survive, including a preview that cancels its own search. All workers join
before the call returns. The caller must discard stale previews and completions.

## Known limits

Search is line-local. Literal LF, NUL and lookaround are refused. Blood’s
regex syntax, Unicode tables and compile limits can differ from Rust’s.
Unmarked input keeps its raw bytes. UTF-8 and UTF-16 BOMs select decoding.
A decoded NUL discards the current refill and ends that file. Long lines can
grow the buffer. Cancellation cannot interrupt an individual filesystem or
regex call.

Raw file names survive in `OsPath`. Blood’s filesystem service requires a
UTF-8 directory path for listing, so an unlistable directory produces an
error. Ignore sources larger than 4 MiB are skipped by `walk`. For Rust
compatibility a space in Git’s `excludesFile` setting selects the default
global ignore file. Spaces introduced by expanding `~` are allowed.

## Timing

From the checkout root, run

```sh
BENCH_FOLDER=../../rust/red tools/limited --gb 4 --seconds 60 -- blood test red/search -k "benchmark workspace" --release --show-output
```

The benchmark uses a test entry for filesystem and pool access. It reports
the median of nine complete searches after one warmup for each query.
Without `BENCH_FOLDER` it runs one search in a temporary directory.

Ported from `crates/red-workspace-search/src/lib.rs`.
