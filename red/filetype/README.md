# Filetype detection

This is the signature handoff for `rust/red/crates/red-filetype/src`. The
production bodies stop at `todo.port`. A few show the calls that require a
service or propagate a failure so Blood can check their effect declarations.
Replace the whole marked body, including those fragments. The fixture reader
and host are executable. Keep the recordings unchanged.

## Who owns what

All files use `namespace red.filetype`. Use private free functions across
files. Blood limits private companion methods to their defining file.

| Job | Blood files | Rust file and lines |
|---|---|---|
| Detector | `filetype`, `detector` | lib.rs 11–26, 41–236, public results, selectors, cache and retries |
| Detector | `matching`, `document` | lib.rs 238–461 and 463–541, selection and bounded document access |
| Detector | `context`, `config`, `modeline` | context.rs 1–164, config.rs 1–256, modeline.rs 1–85 |
| Tables | `make-tables`, `tables/*` | generated.rs 1–123 handlers, 124–335 names, 336–1026 extensions, 1027–1779 paths, 1780–1876 interpreters and text |
| Handlers | `handlers/dispatch` | handlers.rs 1–256, document scans, dispatch and preference keys |
| Handlers | `handlers/a_to_h`, `handlers/i_to_z` | handlers.rs 302–445 and 446–720 respectively. Shared line tests and log names at 257–300 go in i_to_z |
| Handlers | `contents` | contents.rs 1–216 signatures and shells, 217–237 Tcl, 238–295 interpreter, 296–317 zone and diff |

Split long dispatch arms and generated pages into siblings as needed. Keep the
shared vocabulary in `matching` and the generated Handler enum in `tables`.
The detector job owns `prefix` in config.rs and `ignored` combines the
forwarder at lib.rs 458 with config.rs 176. The handlers job owns `any_line`
and `joined`. The jobs can replace bodies independently.

## Host and lifetime contract

* Create a detector with an explicit Environment, or use `Detector.default()`
  for process defaults. Capture the working directory with `Fs.resolve(".")`.
  Direct `std.sys.cwd` requires FFI. Resolve no part of the document path.
  Replace backslashes, expand even a bare leading tilde, preserve doubled
  separators and dot components. A colon in byte position 1 suffices for
  an absolute name. Borrow unchanged names, tails and extensions.
* Configure selectors before publishing the registry. The highlighter enables
  extended env flags, normalizes names and supplies `Aliases.language_for`
  via `provider_for` (red/src/highlighter.rs 418, 473–509). Consult aliases
  only for replacement checks. The reported ID remains the original one.
* `Detector.resolve` and `resolve_with_aliases` borrow the snapshot. The
  editor keeps a foreground result and queues a local or background pass
  when pending (src/language/detection.rs 38–79). Keep the old registry
  alive for in-flight work and discard obsolete replies on reload. Each
  detecting thread owns one mutable Work across revisions. No lock is held
  across a callback or filesystem operation. Never clone Work per document.
* `Text.Rope` accepts a slice, including a slice starting inside a larger
  document. `Text.String` accepts picker previews and empty name-only input
  (src/ui/picker.rs 193, src/explore/index.rs 358). Use `StringValue.Borrowed`
  for contiguous lines and unchanged IDs. Own a split line, synthesized
  assembly name or rewritten path only when necessary. Only the final
  Detection outlives the document, work buffers and settings.
* Wire `FileFacts.LocalFiles` with `std.sys.Fs` or provide remote facts.
  Gate every operation through `facts`. For metadata use `stat_follow_os` +
  `OsPath.from_str`. Blood's `exists` and `stat` see dangling symlinks.
  Hare tests the entry name before its kind and descends only into directories,
  up to depth 32. Udev reads its configuration only on Linux.
* Wire the same Callback implementation at load and resolution. The service
  validates source at load and accepts that source again on invocation.
  Red's Lua host makes a fresh limited state each time (src/plugin/lua/mod.rs
  145–173). No stored closure, Lua dependency or revision-sensitive handle
  is needed. Wire `Callback.Disabled` and `FileFacts.Unavailable` for
  `detect`. A disabled compiler rejects callback rules.

## Detector

* Built-ins use `builtin_index` keyed by exact trusted expression. On a miss
  compile with `regex.pike_unicode`, make `pattern.work()`, append both to
  Work.entries and save the index. A refused built-in is an error in the
  port. Use `regex.find_first_bytes(pattern, mut scratch, value, 0)` and
  `regex.captures_bytes` for leftmost-first semantics. Hoist the index in
  repeated line searches. User rules and ignore patterns compile eagerly
  into the immutable Compiled, with scratch local to their application.
  Never index them by rule position in Work. Reloading settings cannot
  reuse a stale program or grow a cache of discarded user expressions.
* Try absolute path then tail, each with replacement, built-in and default.
  Then early user rules, early groups, extension, late user rules, late
  groups, contents, fallback user rules and weak conf. Name stops before
  contents. Conditional name handlers can still read supplied text in Name
  mode. Lowercase only user/default extensions, using ASCII. A built-in
  extension that declines still suppresses the default.
* Retry on the shortened **absolute** path only when the name shrinks.
  Preserve pending across retries. A successful retry changes origin to
  Backup and clears fallback. Apply modelines once afterward, then publish
  pending. Late groups clear dialect and honor ignore except the Git check.
  Or discards handler dialects. The final conf rule uses only custom ignore.
* Sort priorities descending with stable ties, even at the extremes of i32.
  Anchor user names with `\A(?:...)\z`. A slash selects relative name first,
  then absolute path. Fallback-only beats priority. Validate IDs and modeline
  count on load. Keep boolean, numeric and string preferences distinct.
  The host config reader must reject unknown fields in options and rules.
* Test contents before scheduling a callback. Only Local and Background run
  callbacks. Foreground sets pending and continues. Capture groups 1–16
  include empty slots for missing groups. Slice the matched name by byte
  spans and pass the absolute path separately. Construct the prefix once per
  rule stage, joining at most 100 lines with LF, at most 16 KiB including
  separators, cut on a scalar boundary. Ignore invalid callback IDs.
* Match rope line breaks on strings, including CRLF, VT, FF, NEL, LS and PS.
  Drop only the extra empty terminal line. Keep one line for empty text.
  Trim CR and LF only. For foreground lines over 8192 **bytes**, take up to
  2048 **scalars** before trimming and set pending. Cap scans at 100 lines
  and set pending only on requesting the next item of a truncated scan.
  Direct indexed reads have no 100-line cap. Name and Prefix have no last
  line. Reset Work.pending once at entry, never between rules.
* For a rope scan, store one cursor in a Vec. The indexed slot supports
  mutation and lending with one allocation per scan. Consume the item before
  advancing. To retain a line after a scan, remember its index and lend from
  the document again. For a sample, contiguous chunks can lend slices by
  offset from the original text. Avoid flattening the rope.
* Modelines visit head then nonoverlapping tail, head only for Prefix.
  Match the first marker, use compatibility version 801 and preserve the
  special cases for `Vim`, `ex:`, `se` and escaped colons. Filetype resets
  the whole answer, including earlier syntax. Disable takes effect after
  processing the rest of that line.

## Tables

Run from the worktree root. Today the script writes the enum and accessor
signatures. Extend it to emit the rows and check that every Rust arm and
group was consumed. Keep the Neovim attribution in each output.

```sh
tools/limited --gb 4 --seconds 60 -- red/filetype/make-tables ../../rust/red/crates/red-filetype/src/generated.rs
```

* Dispatch exact keys by first byte, then match the entire spelling. Handle
  empty input before indexing and subdivide large buckets. Preserve aliases
  and case. No runtime map initialization. There are 491 filename keys and
  1298 extension keys in this source.
* Generate numbered match arms returning literal descriptors, in small pages
  of about 32 rows. Keep patterns, required literals and actions readable
  together. Blood 0.0.19 rejects const arrays with `view str` enum fields.
  Indexed functions can return static views, including long regex strings.
  No vector or table of owners needs to be built. Escape Blood interpolation
  or use raw strings with a safe delimiter.
* `early_group` and `late_group` each start at index zero. Each parent
  addresses a half-open range in a single sequence of `path_rule` children.
  End a group, interpreter or text sequence with None. An invalid child
  index must trap. Preserve the order of all 22 early and 15 late groups and
  their 673 children. Reject an Or with more than two alternatives.
* Skip whole groups on a parent miss. Compare the literal directly for
  Equal, Prefix, Suffix and Contains. For Regex check the required substring
  **before** looking in Work. Empty requirements always pass. When absolute
  and name are the same, one comparison suffices. Under strips the specified
  environment value literally. Preserve signed, one-based inclusive TEXT
  ranges and −1 for the final line.

## Handlers and contents

Read the first line before applying the preference key, even for a handler
that ignores the text. That read can set pending. Keep early exits and
iterator consumption, including Foam's two successive searches. Joined
inserts no separators. Sample the first 100 lines plus the last when
available. The BOM is stripped for the initial shebang and colon checks.
An unrecognized shebang bypasses text signatures. Retain the third-line
`exec wish` override, shell dialect boundaries, Tcl continuation state and
the extension fallback for interpreters.

The public interpreter enables extended env flags regardless of detector
settings. Use Rust ASCII whitespace for words (excludes vertical tab) and
`unicode.is_alphanumeric` when trimming a bare command. An empty basename
differs from None. A numeric suffix may contain periods. No digits means
no versionless answer.

## Checks and measurements

Run `blood check && blood lint red/filetype`. Run the following from the
worktree root for comparisons.

```sh
tools/limited --gb 4 --seconds 60 -- blood test red/filetype --show-output
FILETYPE_FIRST=extension tools/limited --gb 4 --seconds 60 -- blood test red/filetype -k 'document recordings' --show-output
```

The document test compares all six result fields on **both** text sources
for 10,352 rows. It counts differing rows once and reports by expected
origin and input. FILETYPE_FIRST moves one group to the front and prints
its counts before continuing. Use any recorded label, such as `foreground`.
The interpreter test compares both optional answers on 3,000 lines.
Each test prints the first five differences with original row numbers.
A trap stops that test. The reader and host tests run independently of
the unported bodies. A preference override rebuilds the detector without
selectors or extended env, as in the recorder's `show`.

Temporary native release probes on this Mac used the recorder's paths and
3,000-line ropes. Warm timings are averages over 2,000 iterations. These
measure components. Repeat the full `show_speed` scenarios in
tools/recorder/crates/src/filetype.rs after integration. The goals are
50 µs warm per resolution and 5 ms for a fresh detector.

| Probe | Time |
|---|---:|
| Empty config and selectors, environment reads and working directory | 86 µs |
| All distinct built-ins, compile plus scratch, two runs | 10.1–11.0 ms |
| Individual built-in, median / p95 / maximum across runs | 7.3–7.6 / 72–96 / 255–314 µs |
| 11 TEXT regexes with empty required literals, cold / warm misses | 0.78–1.03 ms / 0.50 µs |
| All 710 path predicates without grouping, literal checks only | 14–16 µs |
| Grouped literal misses for main.rs, early only / notes, both stages | 1.27 / 1.99 µs |
| 100 rope line lengths by index / cursor | 33.6 / 1.43 µs |
| Header regex with one cache lookup and 100 rope cursor reads | 4.68 µs |

The grouped probe used identical absolute and original names, without
environment prefixes. A deep copy of the fully populated cache before
search allocated 5.9 MB. Scratch can grow during use. Keeping a lazy cache
per thread trades repeated cold compilation for lock-free warm searches.
Eager compilation alone exceeds the construction budget.

The probes found **522** distinct expressions. Excluding the four
hash-delimited Rust raw strings in Idl, Nroff, Scd and Vba gives 518.
All compiled. Check these four against Rust before relying on the previous
518-pattern parity run.
