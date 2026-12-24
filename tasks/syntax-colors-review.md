model: ada
effort: high
kind: review
on: syntax-colors

# Review syntax colors and indentation in the editor

The editor now shows syntax colors and indents by syntax tree. The Rust is `viewport_highlight_spans` in `src/editor.rs`, `window_highlight_spans` and the callers of it in `src/editor/rendering.rs`, `indentation_decision`, `reindent_pasted_lines` and `Action::InsertNewLine` in `src/editor.rs`, and `src/syntax_indent.rs`. The Blood is:

- `red/editor/rendering/colors.blood`, `frame.blood` and `content.blood`: which colors each window shows, and which rows get painted again
- `red/syntax/live.blood` and `red/syntax/highlighter/viewport.blood`: the trees, and the colors kept for each window
- `red/editor/edit/indent.blood`, and `insert_new_line` and `open_insert_line` in `red/editor/actions/`
- `:syntax` in `red/editor/prompt/ex_commands.blood`, and `red/editor/languages/filetype.blood`
- `red/language/language.blood`: a configured grammar or query that doesn't load
- `red/program.blood`: when the trees open and close

Another model wrote it. Find where it behaves differently from the Rust, shows a wrong or old color, loses an edit, or leaks memory from C.

42 recorded runs in `red/fixtures/colors.jsonl` compare every cell of the screen after each key, and pass. So look hardest at what they can't show:

- **Rows that aren't painted again.** The port only repaints damaged rows. `other_rows_changed` has to notice every row whose color changed because of an edit elsewhere: an opened comment or string, undo of several edits at once, an edit in another window of the same file, folded or wrapped lines, a change above the window, and two edits between two frames. If you find a case, give the keys.
- **Colors kept too long.** `ColorKey` and `Viewport` keep colors until something changes. Is there any change they miss: a theme, `:syntax`, a new file name after `:w NAME`, a closed buffer whose window shows another one, a reload from disk?
- **Offsets.** Spans count bytes from the first row of the window. Check long lines, wrapped lines, CRLF, characters of several bytes and an empty last line.
- **A paste or Enter** in a big file, inside strings and comments, with tabs, with several edits in one undo step, and with `.` repeating it.
- **Errors.** A grammar that fails must leave the text and the edits alone.

One difference is on purpose: if coloring fails, the port shows plain text and a message, while Rust red ends.

Prove a finding with a small test or with keys if you can. `tools/play-recordings --file colors --all` plays the recordings. Reply with the findings, the worst first, each with the file and line in both versions, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## Sources

Work from these only:

- `~/code/red` and `~/code/vimlet`, including their docs and tests. Both keep moving, so once `PLAN.md` pins a commit, read from a worktree at that commit.
- Blood: the `blood` skill, `blood guide`, the signature lists in `~/.blood/default/share/skill/`, and github.com/anomalyco/blood.
- Public docs and articles.

Don't open, search or list anything else in `~/code`, and don't read earlier Claude sessions. The user wants this design to come from red itself, not from other attempts at it. That rules out `~/code/red-k1` (an earlier port to another language), the public github.com/fcoury/red-k1, `~/code/blood-is-red`, the `~/code/red.*` worktrees, and the `red-k1-pilot-reference` branch in red's own repo.

Two habits prevent accidents:

- Search with explicit paths, such as `rg PATTERN ~/code/red/src`. Never search from `~/code`.
- Copy this section into every subagent's prompt, because subagents start without it.
