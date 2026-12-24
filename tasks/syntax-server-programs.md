model: ada
effort: high
kind: translation
write: red/lsp/client/programs.blood
write: red/lsp/client/programs_tests.blood
write: red/system/json_rpc/decoder.blood
write: red/system/json_rpc/decoder_tests.blood
check: blood check && blood lint red/lsp && blood lint red/system && blood test red/lsp/client/programs_tests.blood red/system/json_rpc/decoder_tests.blood

# Decode large messages of servers away from the editor's loop

`ServerPrograms` in `red/lsp/client/start.blood` hands decoded messages to the editor's loop. Write its real layer, `ServerPrograms.Live`, in `red/lsp/client/programs.blood`, and the decoder that it needs in `red/system/json_rpc/decoder.blood`.

Why: decoding takes about 14 ms per megabyte, and a frame has 16 ms. Rust decodes in a task per server (`rust/red/src/lsp/client.rs`, from `lsp_start` on), so a list of 6 MB doesn't stop typing there.

- Small messages are decoded where `next` is called. Choose the limit so that a turn of 64 messages can't take long either, and say how in a comment. Larger ones go to one shared worker, which the editor starts like the worker of `red/system/children` (`service.blood`, `driver.blood`: a shareable endpoint, and a function that serves it until shutdown).
- The order of a program's events never changes, also when a small message, `Closed` or `Finished` follows a large one. While a message is being decoded, `next` returns None for that program only, and doesn't fetch more of its events. When it's done, the editor is woken once. No polling.
- The memory that waits is limited: at most one message per program, up to the peer's limit. A body is moved, not copied, if Blood allows it.
- `release` and shutdown while a message is being decoded leave nothing behind and never wait for the decoder. A result for a released program is thrown away. The decoder survives any input, such as deep nesting.
- Freeing a large decoded message also takes time. Measure it. If it costs more than a millisecond per megabyte, say what you would do about it.
- The worker in `red/system/children` is still being written, so tests can't start programs. Split the code so that the order and the hand-over can be tested without one, and list the tests that should be added once it works.

This design is yours, so the "signatures" rule below only holds for `start.blood`. Say in your reply what the editor has to start and to provide.

**Rules**

- `red/lsp/` and `red/language/` have the signatures with doc comments, which hold the design. Read improvements 3, 5, 16, 17 and 18 in `IMPROVEMENTS.md` first, then `PORTING.md`. Rust red decides everything else, also the words of messages.
- Don't change signatures that other files use. If one doesn't fit, say so in your reply. Private helpers are up to you.
- Port the Rust's unit tests of what you fill in, by name, into the test file. Leave out those that need code of others, and list them in your reply.
- Files stay under 500 lines, functions at about 60. Don't touch other files.
- In your reply: what differs from the Rust and why, what you couldn't test, and likely bugs in the Rust with file, line and shortest input. Leave bugs as they are.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
