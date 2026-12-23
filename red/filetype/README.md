# red.filetype

Red uses this package to identify a document from its path, contents and
Vim modelines. It works without a parser, theme or running Neovim process.

```blood
let env = red.filetype.Environment { cwd: "/example" }
let detector = red.filetype.Detector.new(red.filetype.Options {}, move env)?
let work = red.filetype.Work.new()
let found = detector.detect(mut work, .Some("job"), "#!/usr/bin/env python3\n")
assert found.origin == .Shebang
assert found.syntax_name() is .Some(id) && id == "python"
```

Use `Detector.default()` under `std.sys.Host` for process defaults.
`Detector.new` validates options and takes an explicit environment. Keep
one mutable `Work` per detecting thread and reuse it across documents and
settings changes. It caches built-in regexes. A `Detection` owns its result.

`detect` accepts a complete string and an optional name. For editor snapshots
use `resolve` with `.Rope(slice)` or `.String(text)` starting at the beginning
of the document. Pass the path as spelled so symlinks keep their names.

| Input | When to use it |
| --- | --- |
| `.Name` | Look up a name. Conditional name rules can still read supplied text. Pass empty text for a name alone. |
| `.Prefix` | Preview the beginning of a file. Its last line cannot stand in for the end of the file. |
| `.Complete` | Detect from full text without callbacks or filesystem checks. |
| `.Foreground` | Get a bounded, I/O-free first answer. If `pending` is set, retry on the same snapshot. |
| `.Background` | Retry with full text and callbacks. |
| `.Local` | Allow callbacks and checks on neighbouring files. |

Supply `FileFacts.Unavailable` and `Callback.Disabled` to `resolve` when
neither service is needed. For local checks provide `FileFacts.LocalFiles`
with `std.sys.Fs`. For callback rules use `Detector.with_callbacks` and the
same `Callback` implementation when resolving. Discard stale replies after
a document or settings change.

Configure name, extension and interpreter associations before sharing the
detector. `replace` overrides a language's selectors. `add_default` fills gaps.
Use lowercase ASCII for extension keys. `resolve_with_aliases` consults the
provider mapping only when checking replacements and keeps the original ID.
Set `extended_env` to support extra shebang options such as `env -u`, `-C`
and `--`. The standalone `interpreter` helper always accepts these options.

Name rules precede content signatures. Modelines can override the result.
`filetype` may be absent, `origin` identifies the winning rule, and `dialect`
carries language-specific metadata. A `fallback` result is weak. For highlighting
use `syntax_name()` so an explicit syntax hint takes precedence.

## Tables and measurements

Ported from `rust/red/crates/red-filetype/src`. The registry and rules follow
Neovim v0.12.6, copyright Neovim contributors. See `licenses/neovim.txt` in
the Rust red repository. To regenerate `tables/` from the pinned Rust registry,
run this from the worktree root.

```sh
tools/limited --gb 4 --seconds 60 -- red/filetype/make-tables ../../rust/red/crates/red-filetype/src/generated.rs
```

Run the recorder's speed cases with the command below. Each document time
averages 2,000 warm foreground resolutions of a 3,000-line rope. The limits
are 50 µs per document and 5 ms to create a default detector.

```sh
tools/limited --gb 4 --seconds 60 -- blood test red/filetype/bench.blood --release --show-output
```
