model: astra
effort: high
kind: tests
write: red/editor/recordings/
write: red/editor/display_layout/layout_tests.blood
write: red/text/buffer/disk.blood
write: red/editor/package.blood
write: red/play_recordings.blood
check: blood check && blood lint red/editor && blood lint red/text

# Play red's recordings in the Blood editor

`red/fixtures/*.jsonl` holds 1,118 recordings of whole editing sessions in Rust red: a start, inputs, and what each input changed in the state and on the screen. Write what plays them in `red.editor` and compares every step. Its functions are declared, but most bodies still call `todo.port`, so the player compiles now and fails when it runs. It decides when phase 3 is done, so it may never pass by accident.

**How they were recorded** is in `tools/recorder/red.rs` (the format, what each part of the state means, `replay_set` and `replay_input`), `replay.rs` (how the editor gets built), and `tools/recorder/record-red` (how configs, themes and `{folder}` are stored in the files).

**What to write** in `red/editor/recordings/`, in small files:

- **Reading.** A recording becomes typed values. Config and theme come from `configs.json` by name, and `null` stands for the defaults. The config is JSON of the whole `Config`, not TOML, so check how `red.config` can read it, and say what's missing. An unknown field, input or part of the state is an error, never skipped.
- **Playing.** Build the editor with `Editor.test_with_size`, put it into the start state, send each input the way `replay_input` does, then paint the whole screen, as the recorder does after every input. Files live in a folder of their own. The time is 2026-01-01 12:00:00 UTC, and `Services` carries it. Nothing may read the user's files, environment or Git. Rust red ran in a checkout of the branch `main`, so give the status line that branch.
- **Comparing.** After every step, compare result, state, screen text, screen styles and changed files. Only parts that changed are recorded, so keep the whole expected state and screen, apply the changes, and compare everything each time. Styles are numbers into the recording's list of colors and attributes.
- **A second check at every step:** painting only what `Damage` names must give the same screen as painting everything. If the drawing functions for that aren't declared yet, leave one clearly named place for it.
- **Choosing.** A function says whether a recording belongs to step 3b: it only uses the actions of step 3b, no step changes a buffer's text, a register or a file, there's no mouse event or background step, and the test didn't change the editor directly. The actions of 3b are the ones that `red/editor/actions/` dispatches today, and `Command`, `EnterMode`, `NewBuffer`, `OpenBuffer`, `NextBuffer`, `PreviousBuffer`, `AlternateBuffer`, `DeleteBuffer`, `Print`, `PrintWarning`, `CloseDialog`, `Refresh` and `Quit`. I count 339 of them: 142 in `movement`, 84 in `lib`, 83 in `editing`, 9 each in `modal_textarea` and `search_history`, 7 in `insert`, 2 in `lsp_lazy`, and one each in `simple_unicode`, `test_emoji_handling` and `unicode`. If you get other numbers, find out why and say so.
- **Tests:** one per file of recordings, for step 3b. Each checks how many recordings and steps it has played. A failure says the recording's name, the step, its input, and which part differs, with both values, and for the screen the row. It lists every failing recording with its first difference, one line each, not only the first one.
- **`red/play_recordings.blood`** is a program of its own next to `red/main.blood`. With `[--file movement] [--name PART] [--all]` it plays recordings from the shell and prints one line per failing one and a total. `--all` includes the ones for later steps. I run it through `tools/limited`. One crash may not hide the other recordings. If `todo.port` ends the whole program, say how you worked around it.

Prove that the comparison works, without the editor: play a tiny fake, or change one value in a recording in memory, and check that each of result, state, screen text, screen style and file gets noticed.

**Also** translate the tests at the end of `rust/red/src/editor/display_layout.rs` that need no pictures, tables, concealment or comments, into `red/editor/display_layout/layout_tests.blood`. They run on their own as soon as the layout is ported.

**Rules**

- The recorder sets `buffer.dirty` directly. Add one function to `red/text/buffer/disk.blood` for that, with a comment that only replays may use it.
- Expected values only come from the recordings and Rust tests. Never change a recording.
- `red.ui`, `red.syntax` and `red.config` have recordings and helpers of their own. Look at how they compare, and share code where it fits.
- Test files read well, too: short functions, clear names, under 500 lines each.
- Reply with your counts, what a signature made impossible, and what a reviewer should look at first.
