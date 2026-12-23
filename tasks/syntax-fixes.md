model: astra
effort: high
kind: translate
write: red/syntax/matchit/
write: red/language/language.blood
write: red/language/detection.blood
write: red/language/language_tests.blood
write: red/syntax/matchit_memory_tests.blood
check: blood check && blood lint red/syntax red/language && blood test red/syntax && blood test red/language

# Fix what a review found in brackets and languages

A review compared these packages with the Rust (`src/matchit.rs`, `src/language.rs`, `src/language/detection.rs`, `src/language_tools/store.rs`). Fix these. No improvement is included beyond those that are already in.

1. **Memory of a bracket search.** With a file of nothing but `(`, the search keeps a record of 32 bytes and a stack entry for each, so 100 MB would take 4 GB. Rust drops what it no longer needs. Keep only what can still change the answer, and keep the speed that improvement 9 or the comments promise. Add a test in `red/syntax/matchit_memory_tests.blood` with a million brackets and a limit on the memory. If the recorded bytes of every bracket serve a cache, say which, and give it a limit.
2. **A damaged `language-tools.json`** must be ignored, as in `src/language_tools/store.rs:133`, whose types refuse unknown fields and wrong types. Rust decides about the servers after it has read the file. A valid file with choices still fails loudly, because that part comes later. Rust's `private_storage` may also move a damaged file away, so read what it does.
3. **`Filetypes.default()` in place of `clear()`** lets a late answer win, because tickets start again. Make that impossible: for example with tickets that never repeat in one process, or without a public way to replace the cache. Rust's reload at `src/editor.rs:3449` replaces it.
4. **A stale comment** at `red/language/language.blood:117` says the overlay for indentation is missing, but `red/config/schema/editing.blood:153` has it. Use the shared one, as Rust does at `src/language.rs:54`.

Leave the limits of `%` groups alone, and say in your reply which patterns Rust and the port treat differently.

**Rules**

- The Rust is at the file and line that each stub names, in `rust/red/src`. The comment above a stub says what it has to do, also where that differs from the Rust.
- Port bugs as they are, and name them in your reply. Keep the Rust's names, order and rules.
- Use the signatures. If one is clumsy, keep it and report it. If a file next to yours has to change so that yours can work, stop and say so. A private helper is yours to choose.
- A stub that belongs to a later step or phase stays, and has to fail loudly. List those that remain and why.
- Other workers fill in the files next to yours at the same time, so code of theirs that you call may still say `todo.port`. Test what you can in a scratch folder, and say what you couldn't run. Red's recordings test the rest once everything is merged.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Don't change tests, fixtures or `package.blood`. Reply with what a reviewer should look at first.
