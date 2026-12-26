# Recordings of terminals

`tools/recorder/record-terminals` writes these files, from red's own code at the commit named there. `record-terminals check` plays them again and compares. Except for `programs.jsonl`, no shell and no other program runs for them: the recorder hands over the bytes, and catches what would go to the program.

- **`screens.jsonl`:** one case in each line. `steps` holds pairs of what to do and what happened then.
- **`keys.jsonl`:** what each key sends. `modes` is what the program wrote before, and `keys` holds modifiers, key and the bytes sent. It's from macOS, where Ghostty sends no text while Command is held. `keys-linux.jsonl` has the same for Linux, recorded in the CI (`terminal-tests.yml`), where it does.
- **`sgr.jsonl`:** colored text from Ghostty, and the plain text and styles that red makes of it. Color `n` of the palette is `#nn0001`.
- **`programs.jsonl`:** what happens to real programs. How they start and end, a resize while one prints, who is left when a terminal closes or red gets killed, and Ctrl-C for a program that never reads. These are facts without times, so a busy computer gives the same ones.
- **`approvals.jsonl`:** whether an agent may run a command in a terminal. There are four kinds of lines. With `script`: how red splits a command line, whether it can delete something, and why it gets refused before anything runs (`check` for a command, `typed` for text sent to a running program, `name` for the same text as a terminal's name). With `thread`: Codex's settings, and for each command and answer of the rules whether red runs it, asks or refuses. With `directory`: how the question names the folder. With `declined`: the answer when the user says no.
- **`spots.jsonl`:** where red puts another terminal. Each line has a layout of windows, their terminals, and what red would do.
- **`names.jsonl`:** the program's name in a command line, the short names that agents see, and which keys may be the prefix.

How to read a case in `screens.jsonl`:

- **Bytes** are texts with one character for each byte, so "é" from a program is `\u00c3\u00a9`. This holds for `write` and `program`. All other texts are normal.
- **After each step** comes one `pump`, then everything visible. Only what differs from the step before is listed. `row 3` is a row of the screen, as a list of column, text and style.
- **Rows that a smaller window no longer has** are forgotten. When they come back, they're listed again.
- **These belong to their step alone,** and missing means nothing happened: `changed`, `title_changed`, `clipboard`, `exited`, `program`, `taken`, `error`, `log`, and the answers to `ask`.
- **`wait`** lets time pass. No other step needs a clock, as long as a case takes less than 200 ms between two waits.
