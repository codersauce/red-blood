model: astra
effort: high
kind: translate
write: red/syntax/highlighter/highlight.blood
write: red/syntax/highlighter/injections.blood
write: red/syntax/highlighter/captures.blood
write: red/syntax/highlighter/markdown_inline.blood
write: red/syntax/highlighter/markdown_lists.blood
check: blood check && blood lint red/syntax && tools/limited --gb 6 --seconds 300 -- blood test red/syntax -k red.syntax.highlighter

# Port the highlighter

Fill in the bodies of the files above. The Rust is `rust/red/src/highlighter.rs` 1239 to 1680 and 2355 to 2670, `highlighter/markdown_inline.rs` and `highlighter/markdown_lists.rs`. `captures.blood` is there for you to split `highlight.blood` if it gets too long.

- Improvement 14 in `IMPROVEMENTS.md` belongs to this task, as far as the highlighter is concerned: it keeps nothing about the text. The functions that `PLAN.md` marks with † (`stable_tokens`, `stable_identifiers`, `reuse`) aren't ported, and Rust's caches of spans aren't either. Styles of captures get looked up in the theme once per language.
- `visible` limits the query to some bytes. The answer for them is the same as if the whole text had been asked, also for injections, for captures that begin before the first byte, and where two captures compete.
- The order of the spans and of equal ranges decides which color wins. Keep the Rust's rules.
- An injected text gets parsed from its own bytes, with the same ranges as in the Rust, also when it consists of parts.

The tests are in `red/syntax/recorded/` and `red/syntax/highlighter/*_tests.blood`, and the recordings in `red/syntax/fixtures`. The viewport is another job, so its tests still fail. All others of the highlighter pass at the end.

Measure `fixtures/real/main.rs` and `guide.md` as a whole and for 50 visible lines, and say what takes the time.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
