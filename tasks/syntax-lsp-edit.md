model: astra
effort: high
kind: translation
write: red/lsp/uri.blood
write: red/lsp/edit.blood
write: red/lsp/capabilities.blood
write: red/lsp/initialize.json
write: red/lsp/edit_tests.blood
check: blood check && blood lint red/lsp && blood test 'red.lsp.paths and URIs agree with every recording' && blood test 'red.lsp.workspace edits read the same operations as every recording' && blood test 'red.lsp.text edits agree with every recording' && blood test 'red.lsp.features agree with every recording' && blood test 'red.lsp.saves are sent as in every recording' && blood test 'red.lsp.the first message has every key of every recording' && blood test red/lsp/edit_tests.blood

# Fill in paths, text edits and a server's features

Write every body in `red/lsp/uri.blood`, `edit.blood` and `capabilities.blood` that still calls `todo.port`. The Rust is `rust/red/src/lsp/uri.rs`, `edit.rs`, `capabilities.rs`, and `manager.rs` from line 75. Follow `PORTING.md`, and improvements 17 and 32 in `IMPROVEMENTS.md`.

The check is `red/lsp/recordings_tests.blood`, with what Rust red answered. Tests there that need `messages.blood` belong to another job, and so do the bodies in `red/lsp/types/`. If you need one of those, say which in your reply, and work around it only inside your files. Also port the tests of `edit.rs` that the recordings don't cover to `edit_tests.blood`.

- Error texts have to match, because the user sees them. Only the words after "JSON error: " may differ, because they come from the JSON parser.
- A server counts lines by its own rules: `\n`, `\r\n` and `\r`. Characters count in UTF-16. `red/text` has functions for both.
- Rust refuses a whole server because of one odd feature. The port reads the others (improvement 17).
- The path of a file can hold any bytes. `uri.blood` says where that matters.
- A document can have 10,000 lines and a server can send 1,000 edits for it. Sort once, and change the rope once per edit.

Don't change signatures without need, and don't change tests or recordings that exist. If one contradicts the Rust, say so. No stubs may remain in these three files. If you see a likely bug in the Rust, name the file, line and shortest input.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
