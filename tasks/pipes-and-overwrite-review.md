model: ada
effort: high
kind: review
on: pipes-and-overwrite

# Review: named pipes, and "Overwrite" in the dialog of :diffdisk

Two repairs of the port that differ from Rust red on purpose. The folder has no older commits, so there's no diff. `BUGS.md` describes both bugs under "a named pipe freezes the editor" and "Overwrite". The tests are the last two in `red/editor/file_watch/file_watch_tests.blood`.

1. **A named pipe never freezes the editor.** Opening one waits until another program opens it too. So `refuse_pipe` in `red/text/buffer/disk.blood` looks at the kind of file first, before opening, reloading, comparing and saving, also with `:w!`. `same_file_path` in `red/system/utils.blood` no longer opens anything that isn't a file or a folder. Only the files given on the command line may still be pipes, as in `red <(git diff)`, because red reads them before it runs.
2. **"Overwrite" only counts for the version that the dialog shows.** The dialog keeps the text that it compared. When you accept, `confirmed_overwrite` in `red/editor/file_watch/dialog.blood` reads the file again. If it changed, the dialog closes and `:diffdisk` runs once more, instead of the forced save.

Look for:

- Places where the running editor can still open a named pipe by its path and wait, on the main thread first of all: opening files in any way, reloading, watching files, the session's restore, replaying the journal on `--resume`, plugins that open or save files, formatters, and a detached session. Say for each whether it can really happen.
- A save that worked before and gets refused now, such as to a device, a link, or a file without read permission.
- `same_file_path`: files, folders, links, hard links and unreadable files must give the same answer as before.
- Ways around the second look: a click on the button, Enter, a macro, a detached session, a buffer that changed its name or was closed while the dialog was open, a file that disappeared or can't be read any more. The answer must never overwrite a version that the dialog didn't show, and it must never turn into an endless row of dialogs for a file that stays the same.
- What the second look costs with a very large file.

Report only what you can back up with a place in the code or a small test, the most serious first. Don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
