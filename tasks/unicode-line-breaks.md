model: astra
kind: translate
write: pkg/unicode/
check: blood check && blood lint pkg/unicode && blood test pkg/unicode

# Port line breaks and identifier characters

Fill in `pkg/unicode/line_break.blood` and `pkg/unicode/identifier.blood`. The Rust is in `third_party/unicode-linebreak` (`linebreaks`, `break_property`) and `third_party/unicode-ident` (`is_xid_continue`). `split_at_safe` isn't needed.

- Don't type the tables. Write a script like `make-width-tables`, or extend that one if it stays simple. It reads the `tables.rs` files and writes Blood files, whose first comment names the script. Choose a format that is quick to search and doesn't bloat the program.
- Keep the pair table readable: it's the heart of the line breaking rules.
- red breaks lines while it draws, so ASCII text should be fast, and nothing may allocate per character.
- Write `pkg/unicode/README.md` for the whole package, with its widths too: what it does, an example for each part, which Unicode versions the tables have, and where they come from. Put the licence files of all three crates in `pkg/unicode/licenses/`.
