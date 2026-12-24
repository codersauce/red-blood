model: ada
effort: high
kind: translate
write: red/syntax/language_store.blood
write: red/syntax/language_store_tests.blood
write: red/syntax/highlighter/query.blood
write: red/syntax/highlighter/registry.blood
check: blood check && blood lint red/syntax && blood test red/syntax

# Port the store of languages and queries

Fill in the bodies of `red/syntax/language_store.blood` and `red/syntax/highlighter/query.blood`. The Rust is `rust/red/src/highlighter.rs` (lines 241 to 760, 990 to 1100 and 1490 to 1530) and `rust/red/src/highlighter/query.rs`. This is improvement 6 in `IMPROVEMENTS.md`: one store for the whole editor, which opens each grammar and compiles each query once, on first use.

- `pkg/langpack` is C tree-sitter, `pkg/grammars` links the bundled grammars, and `red.assets.bundled_query` lends the query texts. `red/lsp/grammar.blood`, which approves grammars from disk, is another job at the same time. Its signatures are final, and its bodies still trap. So test everything except loading a grammar from disk, and check in the code that no other way leads to `langpack.Language.load`.
- An installation that fails leaves the definition, its slot and its queries as they were. The checks run in the Rust's order and fail with its messages.
- Two threads may ask for the same cold language. One compiles, the other waits, and a third thread with another language doesn't. No lock is held while an unrelated query compiles. Test that with threads.
- Every native query and language that gets opened is closed once, also after a failure halfway. Test it by opening, installing, failing and closing in a loop, and compare the counts if `pkg/langpack` has them, or the memory of the process.
- Say in your reply how long the first use of each bundled language takes, and how long all 16 take together.

**Tests.** Translate these tests of `highlighter.rs` into `language_store_tests`, with a sentence as name and the same inputs and expected values: those about startup languages, configurable languages and queries, structural fallbacks, a language without a grammar, a failed insertion, and the approval of native grammars (only that an unapproved one is refused, once the other job is merged; write it now and list it as failing). Add one that compiles every query of every bundled language.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
