model: astra
effort: high
kind: tests
write: red/plugin/author/
write: red/plugin/lua/check_tests.blood
write: red/assets/lua_catalog_tests.blood
check: blood check && blood lint red/assets red/plugin && blood build red -o /tmp/plugins-author-tests-red

# Test red's tools for plugin authors

`red plugin new`, `check`, `test`, `try`, `api`, `example`, `sdk` and `skill` are declared in `red/plugin/author/`, `red/plugin/lua/check.blood` and `red/assets/lua_catalog.blood`, but their bodies still call `todo.port`. Write the tests for them. They compile now and fail when they run. Improvement 20 in `IMPROVEMENTS.md` is included, and no other one.

**Replay `red/plugin/fixtures/author.jsonl`:** 58 cases with 2,017 commands of Rust red. `tools/recorder/record-author` shows how they were recorded and what `{home}`, `{sdk}`, `table: {address}`, a number as a file's text, `-> x` and a name ending in `/` mean.

- Run the commands inside the test, without starting red: read the arguments with `parse_author_command`, then call what the program will call, and compare the output, the exit status and the files afterwards. Give every case a temporary folder of its own as its home. Lua cuts paths to 60 characters in its messages, so think about how a test can compare those with paths of another length, and explain it in a comment. Never compare less than the whole text because of that.
- `check` starts a second process in the real program. In the test, run the same job in the same process through a test layer of the programs or a function that the declarations offer. One more test starts the real process, if there's a way without the finished program. If not, say so in your reply.
- The cases `run …` need the detached editor, which comes later. Count them in a test of their own that says what's missing, and make sure that they can't be forgotten: it has to fail as long as they don't run.
- What the command line itself prints (help and wrong arguments, in the case `arguments`) belongs to `red/cli`, which another session owns. Compare it if `red/cli/plugins_tests.blood` shows how, and otherwise count it separately and say so.
- Split the replay into about eight tests, so that they run at the same time and each covers one command. Each checks how many commands it compared. A failure prints the case, the command and the first line that differs.

**Translate** the tests in `rust/red/tests/lua_plugins.rs`, `rust/red/src/assets/lua_catalog.rs`, `src/plugin/author/` and `src/plugin/lua/check.rs`, if a recorded command doesn't show the same already.

**Nothing may reach the real home folder:** `skill` and `sdk path` write below it, so every test passes its own environment.

**Rules**

- Expected values come from the Rust tests or the recording, never worked out by hand. Each test keeps its name as a sentence, its inputs and its expected values.
- Test files read well and stay under 500 lines. All files that are only for tests end in `_tests.blood`, also shared helpers. If a signature makes a test impossible, don't change it, and say so in your reply. You may only add test files.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
