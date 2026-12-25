model: ada
effort: high
kind: review

# Review: one move for the cursor after an edit

In Markdown, red can draw a line with other rows than its text has: long links are shortened, and tables and blocks take more or fewer rows. Several places in the port moved the cursor with the rows of the raw text, so the window scrolled to another place than in Rust red. There were also five copies of the same move.

Now `go_to_text_position` in `red/editor/motions/move_to.blood` is the only one, and it uses `markdown_jump_to_line` (`red/editor/markdown/travel.blood`) where Markdown is drawn. These call it or changed with it:

- `red/editor/edit/{comments,paste,shift_lines}.blood`, `red/editor/actions/{edits,search}.blood`, `red/editor/search/substitute.blood`, `red/editor/repeat/replay.blood`, `red/editor/completion/apply.blood`, `red/editor/input/enter_mode.blood`
- `red/editor/languages/objects.blood`, `red/editor/motions/named_mark.blood`, `red/editor/file_vim/{apply,cursor}.blood`
- `red/editor/multi_cursor/`: the functions that change the session now only return whether to move, and `move_to_active_multi_cursor` moves afterwards
- `viewport_cursor_row_bounds` in `red/editor/scroll/screen_lines.blood`: the top margin starts at the first line that is drawn

In Rust red, compare with `move_to_text_position`, `reveal_cursor_destination` and their callers in `rust/red/src/editor.rs` and `rust/red/src/editor/`. The recordings in `red/fixtures/markdown_moves.jsonl` and about 1,500 older ones pass, so look for what they don't cover:

1. A call that clamps the line or the column differently than Rust red does there, above all behind the end of a line, on the empty line at the end, and with tabs or wide characters.
2. A change in the order of steps: the goal column, the undo entry, the selection, the mode, or the moment a plugin is told.
3. With several cursors: an edit after which the main cursor or the view isn't where Rust red has it, and a session that should end but doesn't.
4. Files that aren't Markdown: nothing may have changed there.

Reply with the findings, the worst first, each with the file and line, what a user would notice, and the repair. If there are none, say so. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
