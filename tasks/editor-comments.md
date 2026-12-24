model: astra
effort: high
kind: translate
write: red/editor/
check: blood check && blood lint red/editor && blood test red/editor --all-reaching --skip-tag file-events --timeout 120

# Comments and reflowing text

Fill in the bodies of `red/editor/edit/comments.blood` from `rust/red/src/editor.rs`, and connect them: `gc` and `gq` with motions, counts and selections, comments that continue on a new line, long comments that wrap while you type, and the text object for a comment. `red/editing/comment.blood` and `reflow.blood` have the logic without the editor. Improvements **6** and **9** from `IMPROVEMENTS.md` are in the signatures. Nothing else from there.

Line numbers in `rust/red/src/editor.rs`: `gc`, `gq` and their actions go through vimlet at 19139 to 19204. `toggle_comment_lines` and `format_text_range` belong at `editor/file_vim/apply.rs:176`, `comment_text_object_range` at `editor/file_vim/targets.rs:148`. Wrapping belongs at 18887, continuing at 19326, 19717, 19782 and 23249.

The recordings are those in `red/fixtures/editing.jsonl` with `comment` or `format_` in their name, above all `enter_continues_documentation_comment_leaders`, `insert_mode_wraps_line_comments_and_undoes_the_session_atomically`, `open_line_commands_continue_comment_leaders` and `-2`, which don't pass yet. If one needs text objects by syntax, which another session is about to deliver, name it in your reply and leave it out of the test.

**Connecting it.** The bodies are only half of the job. Afterwards the keys, actions and events of Rust red have to reach them, and what they draw has to appear. Other workers connect their own areas in the same files right now, and another session changes `file_vim/` and `actions/` too. So in files outside of your own, change only the lines that you need, and don't move or reformat anything. `red.config.disabled` and `unported_action` guard what a later phase brings.

Play the recordings through `red/editor/recordings/suite.blood`, the way `suite_tests.blood` does, in a test file of your own. That test goes by name or by file and fails if a name is missing.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- **Compare every value in the recordings named above.** Count what you compared and assert the count. Never skip a step or loosen a comparison, and never change a recording. If one seems wrong, say so in your reply.
- Also port the unit tests of the Rust by name, where the recordings don't cover them.
- Files stay under 500 lines, functions at about 60. Do not touch files that aren't listed.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
