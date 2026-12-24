model: astra
effort: medium
kind: translate
write: red/syntax/highlighter/git_commit.blood
write: red/syntax/highlighter/configuration.blood
write: red/syntax/highlighter/lines_tests.blood
write: red/syntax/formatter.blood
write: red/syntax/formatter_tests.blood
check: blood check && blood lint red/syntax && blood test red/syntax

# Port the colors without a grammar, and the formatter

**1. Colors.** Fill in `red/syntax/highlighter/git_commit.blood` and `configuration.blood`. The Rust is `rust/red/src/highlighter.rs` 880 to 930 and 2672 to 2830, and `rust/red/src/highlighter/configuration.rs`. They color commit messages, diffs and config files line by line.

`red/syntax/fixtures/colors.jsonl` has what Rust red answers for `samples/gitcommit.txt`, `diff.diff`, `conf.conf`, `dosini.ini` and `gitconfig.gitconfig` with three themes: `distinct` is `fixtures/distinct.json`, `mocha.json` a bundled theme, and `default` the theme without a file. `tools/recorder/red_parts/colors.rs` wrote it and shows the format, and `tools/recorder/theme.rs` has `style`, which writes a style as text. `Highlighter` isn't ported yet, so call the functions of these two files directly and compare every span. `rust/red/src/highlighter.rs` 1251 to 1300 shows which language goes where. Do the same for the first ten steps of these files in `color_edits.jsonl`: apply each edit and compare the number of spans and the hash (`colors.rs`, `spans_hash`).

**2. The formatter.** Fill in `red/syntax/formatter.blood` from `rust/red/src/formatter.rs`. It runs another program with the file on its input and takes the output. Improvement 3 in `IMPROVEMENTS.md` will replace `run_formatter` in phase 4, so keep everything about the child process in there. Both pipes have to be read while the input is written, or a big file hangs. After 30 seconds, after a failed write and after too much output, the child is ended and waited for.

**Tests.** Translate the tests of `highlighter.rs` about commits and `.conf` files, and both tests of `formatter.rs`, with a sentence as name and the same inputs and expected values. Add tests for a formatter that writes before it reads, one that fails with a message, one that writes too much, one that never ends (with a shorter limit, passed in by a private function), and a file of 5 MB.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- The signatures are reviewed. A private helper may be added or dropped. If a signature turns out wrong, use it if you can and say in your reply what you would change.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
