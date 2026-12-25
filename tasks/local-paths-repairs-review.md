model: ada
effort: high
kind: review

# Check the repairs after the review of the local paths

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

red may only read a repository on another computer (`//host/share`) when the user opens it. A review of `red/local_paths/` and the places that use it found gaps: ASCII-only trimming, folders opened through a link, walks that followed a `.git` file by their own rules, and checked paths that were thrown away. They should be repaired now.

- `red/local_paths/git.blood`: `trimmed`, `git_exclude_list`, and `git_stays_local`, which also checks the real place
- the callers: `red/search/{ignore,walk}.blood`, `red/syntax/explore/index/{ignore,files,review}.blood`, `red/text/buffer/directory.blood`, `red/ui/picker/preview_work.blood`, `red/editor/markdown/images/parse.blood`

Known and accepted: folders whose names aren't UTF-8, `red.search` without an index, and that `git_stays_local` can't resolve a name that isn't UTF-8.

Questions:

- Is each of those gaps closed, and is there still a way to reach a remote path that no check has seen?
- Do the three walks agree now for a checkout, a worktree, a submodule, a relative `gitdir` and a missing `commondir`?
- Did a repair break something for ordinary local projects, for example with links, or make it noticeably slower?

Also run `blood test red/plugin/process/live_tests.blood` once. If "Git runs with a local repository" fails, quote the whole message of the assertion, and say what `git rev-parse --git-dir` prints in such a folder with only the environment variables that `inherited_environment` in `red/plugin/process/manager.blood` passes on.

Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.
