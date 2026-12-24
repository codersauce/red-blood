model: astra
effort: high
kind: change
write: red/editor/motions/ranges.blood
write: red/editor/selection.blood
write: red/editor/edit/indent.blood
write: red/editor/edit/registers.blood
write: red/editor/file_vim.blood
check: blood check && blood lint red/editor && blood test red/editor -k vim

# Remove what the editing code doesn't use

This task changes no behavior and includes no improvement from `IMPROVEMENTS.md`.

- **Unused functions.** In `motions/ranges.blood`, nothing calls `word_motion_range`, `previous_end_word_motion_range`, `end_word_motion_range`, `line_end_motion_range`, `line_start_motion_range` and `linewise_text_object_range`. The same goes for `selected_content` in `selection.blood`. Check each with a search over `red`, then remove it, and after that any private helper that only they used. If the Rust calls one from a feature of a later phase, keep it and name that place in your reply.
- **`edit/indent.blood`, `indentation_decision`.** Its comments describe a cached indenter that doesn't exist. Say in one sentence what the function does today, and keep the assertion.
- **`edit/registers.blood`, `set_register`.** It takes `vim` without using it. Remove the parameter there and wherever you may edit a caller. If a caller is in a file you can't write, leave the parameter and say so.
- **`file_vim.blood`, `finish_file_steps`.** Every step of a key publishes its results on its own. Use one publication for the whole key, including what follows after vimlet waited for an answer, if that keeps the same order of effects. If it doesn't, change nothing and explain why.

**Rules**

- Don't change tests, fixtures or other files. `tools/play-recordings` has to stay at 283 passed.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show.
