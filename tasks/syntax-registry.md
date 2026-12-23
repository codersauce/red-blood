model: astra
effort: high
kind: translate
write: red/syntax/highlighter/registry.blood
write: red/syntax/highlighter/registry_lookup.blood
write: red/syntax/highlighter/definitions.blood
write: red/syntax/highlighter/queries.blood
write: red/syntax/highlighter/types.blood
write: red/language/detection.blood
write: red/language/language.blood
check: blood check && blood lint red/syntax && blood lint red/language && blood test red/syntax -k red.syntax.highlighter && blood test red/language

# Port what red knows about languages

Replace every `todo.port` in the files above with the code of the Rust lines it names, in `rust/red/src/highlighter.rs`, `language.rs` and `language/detection.rs`. The signatures and tests are finished.

- **Grammars and queries aren't loaded yet.** That's phase 5. A language keeps the names of its sources, as the signatures say. Rust compiles a configured query while it registers a language, and refuses the language if that fails. Leave a `todo.port` comment-free note in your reply for each check that's missing until then, with file and line.
- **`detection`** gets called on every frame, and answers from its cache without an allocation. A worker's answer only counts while its ticket is current.
- **`finalize_language_configuration`** needs parts of the config loader, which another job is writing. If a test can't pass because of that, list it in your reply, and make sure that all others do.
- Matching brackets are another job. Their tests still fail.
- Don't change a test, a fixture or `package.blood`. If one seems wrong, stop there and say why.
- Keep the Rust's names, order and rules. There are no improvements in this task. What looks like a bug gets ported as it is and named in your reply, with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
