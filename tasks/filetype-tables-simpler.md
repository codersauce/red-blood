model: astra
write: red/filetype/make-tables
write: red/filetype/tables/
check: blood check && blood lint red/filetype && blood test 'red.filetype.file names and extensions select the same actions as in Rust' && blood test 'red.filetype.path rules, interpreters and text rules have the same rows in the same order' && blood test 'red.filetype.registry lookups borrow even long literals'

# Simpler file type tables

`red/filetype/make-tables` gives each file name and extension a row number, and generates an index that finds the row by first byte and length. Blood doesn't need that. One `match key { "a" => …, … }` with all 1,298 extensions takes 2 to 4 ns, for hits and misses, and compiles in a second.

- Write the names and extensions as plain `match key` functions, one arm per Rust arm, with its aliases together: `"apt.conf" | "/.aptitude/config" => .Some(.Fixed("aptconf")),`. A generated file then reads like the Rust it comes from.
- Remove the index files, the row numbers, `…_row`, `…_find` and everything in the script that only served them.
- The numbered tables (path rules, groups, interpreters, text) can use one `match index` per file instead of pages of 32 rows.
- Where one file isn't enough for 500 lines, continue in a second one with a second function. The accessor in `registry.blood` asks one after the other.
- Keep what's good: reading strictly in order, errors with the line's number, and the two suspicious rows from the Rust as they are.
- The functions in `registry.blood` that other files call keep their names and signatures.
