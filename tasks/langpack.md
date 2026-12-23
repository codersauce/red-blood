model: ada
effort: xhigh
kind: translate
write: pkg/langpack/
check: blood check && blood lint pkg/langpack && blood test pkg/langpack && pkg/langpack/check-memory

# Parse programs and find things in them

Write the bodies of `pkg/langpack`, in Blood and C. The design is yours, reviewed and merged. `recordings_tests.blood` must pass: 5 trees, 300 edits with 1,200 lookups, and 139 queries.

**Changes to the design**

- **The runtime is in `pkg/langpack/vendor/tree-sitter`** now, unchanged and locked, so the forwarding headers are gone. The grammars stay in `third_party/grammars`, because a later package links them.
- **Nobody resumes a cancelled parse.** red doesn't, and resuming with another text would give a wrong tree. So `parse` resets the parser itself when it's cancelled, and `Parser.reset` goes away. Check that no pointer into the text stays behind in the parser.
- **`lp_linked` needs a weak definition** that returns NULL, not a weak import, because macOS refuses to link an undefined symbol. Test `Language.bundled` with one grammar. If the test can't link a grammar, say how you made sure that it works.

**Rust's behavior stays,** also where it's odd: `#any-eq?` and its relatives let everything through if nothing fits. The recordings have it.

**The memory check**

`pkg/langpack/check-memory` builds a C program with your C layer, the runtime, the JSON and Rust grammars, and `-fsanitize=address,undefined`, and runs it. It has to finish within 30 seconds, and to fail if anything is wrong. It covers at least:

- parsing from one chunk, from many small ones that split characters, and from none, with an old tree and without
- a parse and a query that get cancelled at the first question and after some work, and then the same parser and query used again
- batches with room for one match, with too little room for the captures of one match, and stopping early
- trees that get copied, edited and freed in another order than they were made, while a query and a cursor on a copy are open
- two threads that read copies of one tree with one query, once more with `-fsanitize=thread`
- a missing file, a file that isn't a library, a missing function, and a grammar with a wrong version
- many edits and queries in a row, with `leaks` or a counting allocator (`ts_set_allocator`) showing that everything gets freed

**Speed**

The Rust crate on this kind of computer (`show_speed` in `tools/recorder/crates/src/syntax.rs`), with `fixtures/texts/sample.rs` 600 times in a row, 660 KB, and `third_party/grammars/rust/queries/highlights.scm`:

| | Rust |
|---|---|
| Parse | 52 ms |
| Parse again after typing a letter | 18.8 ms |
| Color all of it, 165,600 captures | 25 ms |
| Color 50 rows in the middle, 330 captures | 0.39 ms |

Ours may take 1.2 times as long for parsing and 1.5 times for coloring. Add a `bench.blood` with the same four, like the one in `pkg/skim`, once with the text in one piece and once in chunks of 1,000 bytes. If the regexes are what takes long, say how much, and don't replace them with special cases for this query.

**Also**

- Split the C into files that each do one thing (for example loading, parsing, nodes, queries), and keep it as small as it can be.
- `README.md`, with an example that loads a language, parses, edits, parses again and runs a query, how to add a language, who may use what from which thread, and the licences. `pkg/skim/README.md` shows the form.
- If a recording can't be matched, stop there and say why. Don't change the recordings.
