model: ada
effort: xhigh
kind: signatures
write: pkg/langpack/
check: blood check && blood lint pkg/langpack

# Design the package that parses programs with tree-sitter

red colors and indents programs with C tree-sitter 0.25, and finds functions and arguments with it. Its language packs are native libraries that it loads while it runs. Declare our replacement for the crates `tree-sitter` and `libloading`: `pkg/langpack`, with all types and functions, the C layer's functions, and the tests that compare us with the recordings. The bodies come in the next job, which will be yours too.

**What there is**

- `third_party/tree-sitter`: the C runtime, exactly as red builds it. `reference/` has the Rust binding: `lib.rs` shows how queries evaluate their conditions, and the error messages. `third_party/grammars`: four of red's 14 bundled grammars. All of it stays unchanged.
- `probes/tsprobe`: a small test that worked. It loaded a pack, parsed 2 MB in 92 to 179 ms, and again after an edit in 0.2 to 0.5 ms.
- `pkg/langpack/fixtures`: trees after 300 edits, and 139 queries with their results or errors. The README explains them.
- Where red uses it: `rust/red/src/highlighter.rs` and `highlighter/`, `textobjects.rs`, `syntax_indent.rs`, `explore/analyze.rs`, `editor/markdown_lists.rs`, `plugin/lua/check.rs`. Those get ported later, on top of this package.

**What red needs**

- **Languages:** bundled ones (a C function linked into the program) and packs (a library file and the name of its function). The errors for a missing file, a missing function and an incompatible version are told apart. red checks whether it trusts a file before it asks us. A pack stays loaded while anything uses it. Packs are never unloaded in practice, so staying loaded until the program ends is fine if that makes everything simpler and safer.
- **Parsing** a text, with or without the old tree, and with a time limit. The text is a `str` today. Our `pkg/rope` keeps it in chunks, so parsing should be able to read from a rope without copying it first. `langpack` shouldn't depend on `rope` for that.
- **Trees:** edit, walk, and the lookups in the recordings. A node must not outlive its tree. Several threads may read one tree, or each has its own copy.
- **Queries:** compile, with the Rust's error messages and positions. Capture names, settings and other predicates for each pattern. Run over a node with a range of bytes or rows, a match limit and a time limit. The conditions `#eq?`, `#match?`, `#any-of?` and their variants are evaluated by us, with Blood's `regex` package (its ordered mode picks matches as Rust does). A compiled query is used many times and by several threads.

**What matters**

- **Speed.** red colors the visible rows while you type, and a query over a big file gives tens of thousands of captures. Think about what crosses the border to C for each match, and about one call for many matches. Checking a regex or comparing a text shouldn't allocate.
- **Safety.** Blood's compiler can't check C. Handles are owned by linear or private types, a wrong handle can't be made outside the package, and a query, cursor or tree is freed exactly once. Say at each C function who owns what. Keep the C layer small: what Blood can do safely belongs in Blood.
- **Time limits:** tree-sitter asks a C function whether to go on. That function can compare the clock with a deadline by itself, so no Blood function has to be called from C.

**What to write**

- The package file, with the C sources and flags. Find out whether `third_party/` can be reached from `pkg/langpack`, how long the C code takes to compile, and whether Blood compiles it again each time.
- Doc comments on everything public, and a short example at the top of the main file. One topic per file. Bodies call `todo.port("FILE:LINE NAME")`, with `todo` as a dependency (see `pkg/unicode`). For C, a header with the declarations is enough.
- `recordings_tests.blood`: compares all trees, edits, lookups, queries and errors with the recordings. It asserts how many ran, and shows the first five differences. The recordings can't be changed. If one seems wrong, say so.
- The four grammars are only needed by the tests, not by programs that use the package. Find a good place for them. One of them should be loaded as a pack, from a library that the test builds or gets built.

**Reply with** the design decisions and what you rejected, what you tried out, and how you'd test the C layer for memory errors in the next job.
