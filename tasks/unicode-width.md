model: astra
kind: translate
write: pkg/unicode/width.blood
write: pkg/unicode/width_tables.blood
write: pkg/unicode/make-width-tables
check: blood test pkg/unicode

# Port the character widths of unicode-width 0.2.1

Fill in `char_width` and `text_width` in `pkg/unicode/width.blood`, so that they answer like `single_char_width` and `str_width` in `third_party/unicode-width/tables.rs`. red draws every line of text with these numbers. The `_cjk` functions aren't needed.

- Port the state machine of `width_in_str` as it is, split into named steps where it helps the reader.
- Don't type the tables. Write `pkg/unicode/make-width-tables`, a small Python 3 script without dependencies. It reads `third_party/unicode-width/tables.rs` and writes `pkg/unicode/width_tables.blood`. Say in that file's first comment which script wrote it. Pick a table format that is quick to search and doesn't bloat the program. Only include the tables that the two functions use.
- `text_width` runs for every visible line on every key press. Text that is all printable ASCII should take a short way through, and neither function should allocate.
- The tests in `pkg/unicode/width_tests.blood` compare every character and 8,433 texts with the Rust crate. Run them in the project's root with `blood test pkg/unicode`.
