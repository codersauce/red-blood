model: ada
effort: high
kind: fix
write: red/syntax/highlighter/
write: red/syntax/language_store.blood
write: red/syntax/language_store_tests.blood
write: pkg/langpack/c/load.c
write: pkg/langpack/
check: blood check && blood lint red/syntax pkg/langpack && tools/limited --gb 6 --seconds 400 -- blood test red/syntax pkg/langpack

# Styles that can't outlive their queries, and the loader's own words

A review compared the language store and the highlighter with `rust/red/src/highlighter.rs`. It found no wrong color, but these points. Improvement 6 in `IMPROVEMENTS.md` belongs to this code.

1. **A `Highlighter` kept across a language reload stops the editor.** `capture_styles` in `highlight.blood` is remembered by language ID only, while the queries come from the store that the caller passes in. With another store whose query has one more capture, `captures.blood:30` reads past the end. With fewer or other captures, colors would be wrong. In Rust a highlighter owns its registry, so the two can't get apart. Make that impossible here too, for example with an ID of the store next to the styles. Don't rely on a comment for callers. It must cost nothing noticeable per line.
2. **The loader's reason gets lost** when a grammar library lacks its entry point. `pkg/langpack/c/load.c:51` returns the symbol's name. Rust gives the text of `dlerror`, such as `dlsym(0x…, tree_sitter_foo): symbol not found`. Return that, also on Linux, where an entry can be null without an error.
3. **Readability.** The scan for fence languages at startup (`startup_injected_language_ids`, `fence_info`) fits better in `highlighter/registry_lookup.blood`. `STRUCTURAL_PREDICATES` belongs where it's used, and `MAX_STARTUP_INJECTION_LANGUAGES` to the constants at the top. The comment on `install` retells its steps. In `captures.blood`, `highlight_captures` nests two closures and a loop. A function that turns one capture into a span would help.

Write a test for 1 and 2 that fails before the change: two stores with different JSON queries and one highlighter, and a small library without the entry point, built the way the tests of `pkg/langpack` build theirs.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
