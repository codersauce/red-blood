model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Substitute, with and without confirmation

Fill in the bodies of `red/editor/search/substitute.blood` from `rust/red/src/editor.rs`, and connect them: `:s` with its ranges and flags, the question for each match, and `:s` in a macro and in `:bufdo`. Improvement **7** from `IMPROVEMENTS.md` is in the signatures. Nothing else from there.

Line numbers in `rust/red/src/editor.rs`: `parse_substitute_command` belongs at 15725, `execute_substitute` and `confirm_substitute` at 19577 and 19601, `handle_substitute_confirmation_event` at 14434, for `y`, `n`, `a`, `q`, `l` and Escape. While a macro plays, 12794 decides. The checks for `:bufdo` are in `editor/buffer_do.rs:200` to 229 and at 269.

The recordings are all 12 in `red/fixtures/editing.jsonl` with `substitut` in their name. Regular expressions come from the package that `red/editor/search/` already uses.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and another session changes `file_vim/` and `actions/` too. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

Play the recordings through `red/editor/recordings/suite.blood`, the way `suite_tests.blood` does, in a test file of your own. That test goes by name or by file and fails if a name is missing.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **Compare every value in the recordings named above.** Count what you compared and assert the count. Never skip a step or loosen a comparison, and never change a recording. If one seems wrong, say so in your reply.
- Also port the unit tests of the Rust by name, where the recordings don't cover them.
- Files stay under 500 lines, functions at about 60. Do not touch files that aren't listed.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
