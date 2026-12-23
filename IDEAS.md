# Ideas from the port

Simpler designs that came up while porting, for the port, red or vimlet. **None of them is approved.** Nothing here gets built until the user says so. An approved idea moves to `IMPROVEMENTS.md` and `PLAN.md`, with a number and a check of its own.

Bugs go in `BUGS.md`. Line numbers are those of the commits pinned in `PLAN.md`.

## One rule for where a line ends

- **Where:** vimlet and the port
- **Today:** about 20 places in vimlet check for `\n` or `\r` themselves, with three different rules. `at_line_end` (`src/motion.rs:242`) counts a `\r` only before a `\n` or at the end, `line_end` (`src/text.rs:101`) drops any `\r` before the end, and `normal_cursor` (`src/motion.rs:289`) stops at every `\r`.
- **Simpler:** one function says whether a line break starts at a position, and all of them ask it.
- **Saves:** repeated conditions, and it fixes both `\r` bugs in `BUGS.md`.
- **Could break:** files with Windows line endings. The recorded cases have a text with them. A lone `\r` would behave as in Neovim, so a few recordings of single functions change, which needs your approval.
- **Effort:** medium, because every place needs a look.

## One test program instead of 16

- **Where:** red. The port doesn't have this problem.
- **Today:** 16 files in red's `tests/` contain `mod common`. Each becomes a program of its own, with its own copy of the 28 tests in `tests/common/editor_harness.rs`.
- **Simpler:** one `tests/main.rs` with the 16 files as modules.
- **Saves:** linking 15 programs, and running the same 28 tests 15 more times.
- **Could break:** tests that change something for the whole process, such as an environment variable, would share it. The CI commands that name a test file (`--test editing`) need a filter instead.
- **Effort:** small.
