model: ada
effort: high
kind: review

# Review: jumps, undo and searches in Markdown

In Markdown, red can draw a line with other rows than its text has: long links are shortened, and tables and blocks take more or fewer rows. The last commit named "B31: jumps, gv, searches, undo and new selections …" (`git log --grep '^B31: jumps'`) makes the remaining ways to move the cursor use the rows that are drawn. It also removes 150 lines, so look at the whole diff.

- `check_editor_bounds` (`red/editor/events/finish.blood`) prepares Markdown's rows and then keeps the cursor in view. Reloading, undo and redo, search, restoring a session, `position_at_line` and `restore_active_view` now call it. Before, they called `check_bounds`, whose arguments for Markdown had defaults that nobody noticed.
- `execute_position_motion` (`red/editor/actions/motions.blood`) does `GoToLine`, `MoveTo`, `MoveToFilePercent` and `SetCursor` for every kind of file. Before, Markdown had a copy with some of them.
- `replay_transaction` (`red/editor/edit/transactions.blood`) no longer has an argument that leaves the bounds to its caller.
- `markdown_jump_to_line` (`red/editor/markdown/travel.blood`) goes up line by line while the target is above the view, and prepares the rows at each step.
- `restore_last_visual_selection` (`red/editor/marks.blood`) is `gv`.
- `update_action_selection` (`red/editor/events/finish.blood`) sets the start of a new selection before it prepares the rows, because Markdown shows the source of all selected lines.
- `red/editor/input/enter_mode.blood`: leaving Insert mode with several cursors settles the view, tells the server and asks for new problems.

In Rust red, compare with `position_at_line`, `check_bounds`, `reveal_cursor_destination`, `start_selection`, the search preview and the undo functions in `rust/red/src/editor.rs`. The recordings in `red/fixtures/markdown_moves.jsonl`, `cursor_servers.jsonl` and older ones cover much of it, so look for what they don't:

1. Rows that get prepared while an edit is only half done, for example inside `with_document_edit` for an undo, with an older revision, an older selection or the wrong active buffer.
2. A window, cursor, goal column or `skipcol` that ends somewhere else than in Rust red, in Markdown or in any other file.
3. A change in the order of steps: messages, the undo entry, damage for the next paint, or the moment a plugin or a server is told.
4. Work that now happens for each step of something long, such as `1000u`, a search preview on every key in a big Markdown file, or a jump over many lines.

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
