model: ada
effort: xhigh
kind: signatures
write: red/filetype/
check: blood check && blood lint red/filetype

# Design file type detection

red finds a document's type from its path and its first lines, as Neovim does. The Rust is the crate `rust/red/crates/red-filetype`, 3,959 lines, nearly half of them tables. Declare our port, `red.filetype`: all types and functions, and the tests that compare us with the recordings. Bodies come in the next jobs.

**What there is**

- `red/filetype/fixtures`: 10,352 documents with what Rust red finds, 3,000 first lines, and the settings for them. The README explains it.
- How red uses it: `rust/red/src/language/detection.rs`, `highlighter.rs`, `plugin/lua/mod.rs` (`compile_filetype_callback`), `ui/picker.rs`, `explore/index.rs`.
- `pkg/rope`: the document. The Rust gets a `RopeSlice`. A `str` has to work too, for the picker's previews and the tests.
- Blood's `regex` package. `pike_unicode` with `find_first_bytes` found the same as Rust's `regex` for all 518 patterns of the crate on 4,077 texts, with the same captures.

**The files,** all under 500 lines, in `red/filetype/`:

| Files | From |
|---|---|
| `filetype` (the public types), `detector`, `matching`, `document` | `lib.rs` |
| `config`, `contents`, `context`, `modeline` | the files with these names |
| `handlers/dispatch`, `handlers/a_to_h`, `handlers/i_to_z` | `handlers.rs` |
| `tables/…` | `generated.rs`, written by a script `make-tables` that reads the Rust, as `pkg/unicode/make-text-tables` does |

Change that where something else reads better, and say why.

**What to decide**

- **The regexes.** Rust compiles each on its first use and keeps it in a static. Blood has no global variables. 518 patterns can't be compiled for each document, nor all at the start. Find out how long compiling takes, and where compiled ones live. red detects types on worker threads too, and changes settings while it runs.
- **Callbacks and files.** A user's rule can have a callback in Lua, and some rules look at files next to the document (`FileFacts`). Blood can't store closures, and this package shouldn't depend on Lua. A trait that the host implements, or a service, is probably right. The tests have callbacks with the four names in the README.
- **The tables.** 1,100 rows of patterns with an order that matters, and lookups by file name and extension. Rows should stay readable, as in the Rust, and looking one up shouldn't build a table first. How do literal checks before a regex stay cheap?
- **Views.** Names, extensions and types are text that exists already. Copy it only for the answer.

**Speed.** Rust needs 2.2 µs for a known extension, 17.7 µs for one that depends on the text, 19.7 µs for an unknown name, and 40.5 µs for a new detector. Ours may take 50 µs for the first three once the regexes in question are compiled, and 5 ms for a new detector. Compiling a regex on first use may take longer, but not so that opening a file gets noticeably slower. Try out what decides this before you settle on a design, and tell me the numbers.

**What to write**

- Doc comments on everything public, with an example at the top of the main file. Bodies call `todo.port("FILE:LINE NAME")`.
- `recordings_tests.blood`: all recordings, how many ran, and the first five differences. It has to be able to show how far each of the later jobs got, so let it report by origin or by input as well.
- `README.md` with what each of the next jobs needs to know: files, Rust lines, and what's easy to get wrong. I think of three: you the detector with its regexes and settings, one the tables with the script, and one the handlers and contents.
- The recordings can't be changed. If one seems wrong, say so.

**Reply with** the design decisions, what you rejected, and the numbers that you measured.
