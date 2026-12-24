model: ada
effort: high
kind: signatures
write: red/syntax/
write: red/lsp/grammar.blood
check: blood check && blood lint red/syntax red/lsp && blood test red/syntax

# Declare highlighting, text objects, indentation, exploring and the formatter

Write the type and function signatures of what phase 5 adds to `red.syntax`, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. The tables in `PLAN.md` ("File types, syntax and exploring", "Small files", "What the improvements change") decide the files. Improvements 6, 14 and 15 in `IMPROVEMENTS.md` belong to this task. Read them first, and improvement 1.

**What's there**

- `red/syntax/highlighter/` knows the languages: names, selectors, grammar sources and query sources. Bracket matching in `red/syntax/matchit/` is finished. Don't change what callers of either use, except where this task says so.
- `pkg/langpack` is C tree-sitter: `Language`, `Parser`, `Tree`, `Query`, `QueryCursor`. Its README says who has to close what. `pkg/grammars` links all bundled grammars, under names such as `tree_sitter_rust`.
- `red.assets.bundled_query` lends a query by path. A `.Bundled("queries/textobjects/rust.scm")` of the registry is the path after `queries/`, and `.Grammar("tree_sitter_rust::HIGHLIGHTS_QUERY")` is in `grammars/rust.scm` (`grammars/jsx.scm` for `JSX_HIGHLIGHT_QUERY`, `grammars/toml.scm` for `toml_ng`).
- `red/text/buffer/` has `edits_since(revision)`, the list of improvement 1. `pkg/cmark` is the Markdown parser.

**Files**

- `language_store`: improvement 6. One store for the whole editor owns the registry, opens grammars and compiles each query once, on first use. Highlighters, text objects, indentation and exploring borrow it. Reloading languages replaces it. It also does the checks that `LanguageRegistry.install` leaves out today: `src/highlighter.rs` 317, 358, 366, 372, 376 to 400 and 625 to 658. Keep the order in which they fail and their messages. Compiling the first language on a worker (`highlighter.rs:1059`) has to stay possible.
- `red/lsp/grammar.blood`: `src/grammar.rs`, with the approvals, their lock and the staged copy. Loading native code that wasn't approved must be impossible through these types.
- `highlighter/highlight`, `injections`, `git_commit`, `configuration`, `markdown_inline`, `markdown_lists`, `query`: `src/highlighter.rs` 1239 to 1680 and 2355 to 2830, and the files in `src/highlighter/`. A theme only maps capture names to styles.
- `highlighter/viewport`: the part of `src/editor.rs:6132` to `:6290` that decides which lines get parsed and turns the result into spans for the window. It gets the buffer, the first row and the height as arguments, and no editor type. Improvement 14: each window keeps the tree of its part of the file, updates it from the edit list, and runs the query again. The files that `PLAN.md` marks with † (`stable_tokens`, `stable_identifiers`, `reuse`) don't get ported. Which part of the file gets parsed must not change, because it decides the colors at its edges.
- `document`: improvement 15. One tree per buffer, updated from the edit list, for text objects, indentation, task lists and exploring. Keep the limits: 2 MB, the time budgets for parsing (1,500 ms for text objects, 25 ms for indentation) and for queries, 16 buffers. A parse that ran out of time for one caller must not spoil the tree for the next.
- `textobjects/service`, `textobjects/patterns`; `syntax_indent/indentation`, `syntax_indent/events`
- `explore/views`, `session`, `index_run`, `definitions`, `spans`, `explore/analyze/types`, `walk`, `names`, `explore/index/index`, `scan`, `files`
- `formatter`, `markdown_fence`, `markdown_outline`

**Rules**

- Every type with its fields, variants and doc comments. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. Each body calls `todo.port("FILE:LINE NAME")`. Bodies of up to three lines can be ported right away. The existing tests have to keep passing.
- **Ownership is the hard part here.** Trees, parsers and queries are linear, and a node borrows its tree. Decide for each who owns it, who closes it, and what happens on a reload, when a buffer closes and when a step fails halfway. Say it in the type's doc comment.
- **Text is a rope.** Give tree-sitter the rope's chunks through `langpack.TextSource` instead of copying the file. Where the Rust copies text only to compare it later, the port has the buffer's revision.
- Find out who uses each function in the rest of red before you decide what's public. Leave out what only Helix, Husk or Rust itself needs.
- A worker thread must be able to analyze a file for exploring, and to compile a language, while the main thread goes on.
- Only `\n` ends a line (improvement 32).
- `formatter`, and `git` in `explore/index`, run short programs. Use Blood's own calls, behind one private function each, because improvement 3 replaces them in phase 4.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, the order in which the files can be filled in and which can be done at the same time, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
