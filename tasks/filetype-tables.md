model: astra
write: red/filetype/make-tables
write: red/filetype/tables/
check: blood check && blood lint red/filetype && blood test 'red.filetype.file names and extensions select the same actions as in Rust' && blood test 'red.filetype.path rules, interpreters and text rules have the same rows in the same order'

# Generate the file type tables

`red/filetype/make-tables` writes `tables/registry.blood` from the Rust `rust/red/crates/red-filetype/src/generated.rs`. Today it writes signatures only. Let it write the rows as well, and run it.

Read `red/filetype/README.md`, section "Tables", first: it has the command, the shape of the generated code and the counts. `matching.blood` has the types. `tables_tests.blood` compares each row with what the Rust compiler makes of them.

- Looking something up builds no table and allocates nothing. For exact keys, branch on the first byte or the length first, so that few strings get compared.
- One row per line, in the Rust's order, so that a diff between two versions of the Rust file stays easy to follow.
- Generated files stay under 500 lines each: `tables/names.blood`, `extensions.blood` and so on, with letters where one isn't enough. `registry.blood` keeps the `Handler` enum and what joins the parts.
- The script stops with the line's number when it meets a line it doesn't understand, and when a table is missing. It never skips one silently. Running it twice gives the same files.
- `.regex` patterns contain `$`, `\` and quotes. Blood interpolates `$name` and `${…}` in normal strings.
- `tools/recorder/crates/src/filetype_tables.rs` shows how the tables are read by the test's recording. Don't use that recording as input.
