model: astra
effort: high
kind: translate
write: red/ui/list_filter.blood
write: red/ui/list_filter_tests.blood
write: red/ui/picker/items.blood
write: red/ui/picker/matching.blood
write: red/ui/picker/filter.blood
write: red/ui/picker/matching_tests.blood
write: red/ui/picker/filter_tests.blood
check: blood check && blood lint red/ui && blood test red/ui --all-reaching

# The picker: ranking

Fill in the bodies of `red/ui/list_filter.blood` and of `items`, `matching` and `filter` in `red/ui/picker/`. The Rust is `rust/red/src/ui/picker_matching.rs`, `ui/picker_items.rs` and the filter in `ui/picker.rs` from line 74 and 761. `pkg/skim` is the port of the matcher. Improvement **13** from `IMPROVEMENTS.md` applies to `list_filter`, and nothing else in there.

**The same results in the same order as Rust red, always.** That includes ties, custom scorers, queries that go back to an earlier one, and lists of more than 1,024 entries, which get scored on several threads. Write a test that ranks the same 5,000 generated labels once with and once without threads, for queries that grow, shrink and jump back, and compares the orders. An empty query keeps the order of the source.

Typing has to stay fast with 100,000 entries: no copy of the labels per key, and one matcher per chunk, not per row. Measure `refilter` on 100,000 paths with a release build, in a temporary file that you don't leave behind, and give the times for the first key and the following ones in your reply.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the signatures. Other jobs fill in the files next to yours at the same time and call them. If one can't work, change as little as possible and say so in your reply.
- Functions of other files may still call `todo.port`. A test of yours can't go through them yet. The 170 sessions in `red/ui/fixtures/pickers.jsonl` get played by a later job, once all parts of the picker are there. Read how they were made in `tools/recorder/red_parts/dialogs.rs`, because every value and cell in them will be compared.
- Port the unit tests of the Rust file by name if they only need your files, into a `_tests.blood` file next to the code. List the others by name in your reply, with the file they wait for. Never skip one silently or loosen it.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60. Do not touch other files.

Reply with what callers have to do differently from the Rust, and anything that you could not express.
