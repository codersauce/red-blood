model: astra
effort: high
kind: tests
write: red/syntax/recordings_tests.blood
write: red/syntax/matchit/matchit_tests.blood
write: red/syntax/matchit/recordings_tests.blood
write: red/syntax/highlighter/registry_tests.blood
write: red/syntax/highlighter/recordings_tests.blood
write: red/language/language_tests.blood
write: red/language/detection_tests.blood
check: blood check && blood lint red/syntax && blood lint red/language

# Translate the tests for brackets and languages

The signatures of `red.syntax` and `red.language` are declared, but most bodies still call `todo.port`. Write the tests that the bodies will have to pass. They compile now and fail when they run.

**Translate** every test in `rust/red/src/matchit.rs` and `language.rs`, those in `language/detection.rs`, and those in `highlighter.rs` that only ask which language a file, name or first line belongs to, how languages get registered, and which queries they have. Keep a test's name as a sentence, its inputs and its expected values. Leave out what parses or highlights text, what loads a grammar, what installs a package, and Husk. That comes in phases 5 and 6. List what you left out in your reply.

**Compare with the recordings** in `red/syntax/fixtures`. `tools/recorder/red_parts/syntax.rs` shows how each file was recorded, with the inputs and what each field means. The tests make the same calls in Blood:

- `pairs.jsonl` (36 texts and 2,208 positions) and `random_pairs.jsonl` (200 and 8,804): at every position, `find_motion` and `find_unmatched_group` in both directions, `select_around`, and the two questions about brackets.
- `languages.jsonl` (77): every language id, 27 names and prefixes, 38 files with first lines, and first lines alone. Rust's list also has `husk` and `a.hk`, which the port leaves out. Skip exactly these, by name and in one place, and check that nothing else is missing.
- Every test checks how many lines and answers it has compared, so that an empty file can't pass. A comparison that fails says which line, position and field differ.

**Without a Rust test:** in `red.language.detection`, a worker's answer to an old ticket is ignored after an edit, a rename and `clear`. Write a test for each.

**Rules**

- Expected values come from the Rust tests or the recordings, never worked out by hand.
- Use `red/text/buffer/recordings_tests.blood` as a model, and put shared helpers in one place. Test files should read well, too, and stay under 500 lines.
- If a signature makes a test impossible, don't change it. Say so in your reply.
