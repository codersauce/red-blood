model: astra
write: pkg/cmark/scan_entities.blood
write: pkg/cmark/scan_tables.blood
write: pkg/cmark/entity_table.blood
write: pkg/cmark/entity_table_more.blood
write: pkg/cmark/punctuation_table.blood
write: pkg/cmark/fold.blood
write: pkg/cmark/fold_table.blood
write: pkg/cmark/make-tables
check: blood check && blood lint pkg/cmark && blood test pkg/cmark/scan_words_tests.blood && python3 -B pkg/cmark/make-tables --check

# Decode entities and escapes, and the tables for it

Write the bodies of `scan_entities.blood`, `scan_tables.blood` and `fold.blood` in `pkg/cmark`, from `third_party/pulldown-cmark/scanners.rs` lines 846–934 and 1159–1206, `entities.rs`, `puncttable.rs` and `third_party/unicase`.

Read the README of the package first, sections "Scanners" and "Caller contract". The design, the byte helpers in `scan_bytes.blood` and `is_ascii_punctuation` are done. Two other workers write the other scanners at the same time, so change only your own files, and tell me if you need something from theirs.

- Keep the Rust's order of operations, so that both can be compared, and its odd limits. Extensions that we leave out (`README.md`) stay out.
- The tests are done and have to pass as they are. If a recorded answer seems wrong, stop there and say why.
- Everything here runs for every line of a text. So no copies of text that stays as it is, no allocations where the Rust has none, and never more than one pass over the same bytes.
- `make-tables` writes the data files from the Rust sources, as `pkg/unicode/make-text-tables` does. With `--check` it changes nothing, and fails if a file isn't what it would write.
- Find a compact form for each table (the entities may take one file or both): files under 500 lines, no line over 160 characters, and lookups that don't allocate except for the answer. Blood has no globals that get computed at the start, so a table that needs preparing would be prepared again on each call.
- `fold_label` runs for each link with a reference. ASCII letters are by far the most common, so they shouldn't search a table.
