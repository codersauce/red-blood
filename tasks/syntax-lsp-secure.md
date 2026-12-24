model: ada
effort: high
kind: translation
write: red/lsp/workspace_edit/secure/
write: red/lsp/workspace_edit/types.blood
check: blood check && blood lint red/lsp && blood test red/lsp/workspace_edit/secure

# Read, write, rename and remove files of a workspace safely

Write every body in `red/lsp/workspace_edit/secure/` (`root`, `files`, `write`) and in `workspace_edit/types.blood` that still calls `todo.port`. The Rust is `rust/red/src/lsp/workspace_edit.rs`, and `workspace_access.rs`, which `red/system/workspace_access` already has. Follow `PORTING.md` and improvement 4 in `IMPROVEMENTS.md`. `red/system/save` and `red/system/file_io` have most of the pieces.

**A mistake here destroys somebody's files**, or lets a language server or an agent reach files outside the workspace. Keep every check of the Rust, in the same order, with the same error texts. Links are never followed. Everything goes through the pinned folder, never through a path that somebody could have replaced meanwhile. If something can't be undone, say so in the doc comment.

`normalized_path` needs `file_path`, which another job writes at the same time in `red/lsp/edit.blood`. Call it, and test the rest without it.

Write `red/lsp/workspace_edit/secure/secure_tests.blood`. Port the tests of `workspace_edit.rs` that concern these functions, with the same expected values: directories for agents, a replaced or linked root, the `/var` alias of macOS, FIFOs, a destination that appears during a rename, protected paths, identical bytes with another inode, and permissions. Add what the Rust doesn't test: each step of `secure_write_workspace_file` failing, and that no temporary file or open descriptor is left. `red.system.file_io.TestFiles` and `test_directory` in `red/system/file_io_tests.blood` help. The big test on recordings, `red/lsp/workspace_edit/recordings_tests.blood`, needs a later job.

It has to work on macOS and Linux. Don't change signatures without need. No stubs may remain in these files. If you see a likely bug in the Rust, name the file, line and shortest input.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
