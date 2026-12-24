# Ideas from the port

Simpler designs that came up while porting, for the port, red or vimlet. **None of them is approved.** Nothing here gets built until the user says so. An approved idea moves to `IMPROVEMENTS.md` and `PLAN.md`, with a number and a check of its own.

Bugs go in `BUGS.md`. Line numbers are those of the commits pinned in `PLAN.md`.

## One test program instead of 16

- **Where:** red. The port doesn't have this problem.
- **Today:** 16 files in red's `tests/` contain `mod common`. Each becomes a program of its own, with its own copy of the 28 tests in `tests/common/editor_harness.rs`.
- **Simpler:** one `tests/main.rs` with the 16 files as modules.
- **Saves:** linking 15 programs, and running the same 28 tests 15 more times.
- **Could break:** tests that change something for the whole process, such as an environment variable, would share it. The CI commands that name a test file (`--test editing`) need a filter instead.
- **Effort:** small.

## Workspace search without an index

- **Where:** red's crate `red-workspace-search`, and the port
- **Today:** red keeps a filter over the letter pairs of up to 8,192 files (`src/index.rs`, `src/stamp.rs`), builds it on a thread of its own, and checks each file's length, inode and time before it trusts it. It needs the crate `fff-search`.
- **Simpler:** no index. Every search reads the files, which it does today anyway until the index is ready, and for every regex.
- **Saves:** 248 of 479 lines, a crate, a background thread and memory. In the port, a library that we'd have to write.
- **Could break:** nothing in what's found, since 125 recorded searches gave the same with and without it. Searches get slower in big folders: the port is about level with Rust in red's source, but takes two to three times as long for a rare word in 7,800 files with 60 MB (question 3 in `QUESTIONS.md` has the numbers, with files already in memory). A disk that's slow or not cached would show more.
- **Effort:** none in the port, small in red.

## Limit the scroll margins to half the window

- **Where:** red (`src/editor.rs:5860` and `:7874`) and the port
- **Today:** with a `scrolloff` of half the window's height or more, the view jumps up and down with every key. `sidescrolloff` does the same sideways. Small splits are enough for that.
- **Simpler:** `min(margin, (size - 1) / 2)` in both places, as Vim does and as red already does in two others.
- **Could break:** nothing that works today. In such small windows, the cursor's line stays in the middle.
- **Effort:** two lines in each.

## Preview a search without collecting every match

- **Where:** red (`search_match_from_origin` in `src/editor.rs`) and the port
- **Today:** each letter of a search finds all matches in the file, although the preview shows only the next one, and the highlights only those on the screen.
- **Simpler:** search forward from the cursor and stop at the first match. Collect the rest once the search ends.
- **Saves:** most of the time of the slowest keys, 4 ms in Rust red and 8 ms in the port for a file of 2 MB, and more in bigger files.
- **Could break:** an error in a pattern has to show up as before. Searches without a match still read the whole file.
- **Effort:** small.

## Compare random keys in red's own tests

- **Where:** red
- **Today:** red's tests press keys that someone thought of. None of them shows the jumping view above, or the empty row after `0` in `BUGS.md`.
- **Simpler:** a test that presses random keys, and checks rules that always hold: the cursor is visible, a key that does nothing changes nothing, and a full paint gives the same screen as the partial ones.
- **Could break:** nothing, since it only adds a test.
- **Effort:** small. `tools/compare-keys` has the generator.
