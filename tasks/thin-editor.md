model: ada
effort: high
kind: new
write: red/main.blood
write: red/package.blood
write: red/editor/
check: blood check && blood lint red/editor red && blood test red/editor && blood build red -o /tmp/red-blood-check

# A first editor that opens a file, draws it, moves and quits

The user wants something to try as early as possible. Write a small but real editor from what's already ported: `pkg/tty`, `pkg/rope`, `pkg/unicode` and `vimlet`. `red.text`, `red.theme` and `red.config` are still mostly `todo.port`, so don't call them. The real editor (step 3b in `PLAN.md`) will replace this file by file. Read "Architecture" in `PLAN.md` first, "The editor" and "Main loop and background work" above all, and give this version the same bones.

**What it does**

- `red-blood FILE [+LINE]`, `red-blood` for an empty buffer, `--help` and `--version`. A missing file opens an empty buffer with that name. A folder, a file that isn't UTF-8 or one that can't be read gives a clear message and exit status 1, with the terminal untouched.
- Draws line numbers, the text and a status line with the mode, the file's name and the position. Tabs, wide characters, combining marks and control characters take the columns they should. Long lines are cut at the edge, and the view scrolls sideways to keep the cursor visible.
- Every motion that vimlet knows works, with counts, `gg`, `G`, `f`, `t`, `%`, `{`, words, sentences, Visual mode with a visible selection, plus Ctrl-D, Ctrl-U, Ctrl-F, Ctrl-B, Ctrl-E, Ctrl-Y, `zz`, `zt` and `zb`. Counted and pending commands show in the status line.
- `/`, `?`, `n` and `N` search for a regular expression, if vimlet or the host already has what's needed. Otherwise leave them out and say so.
- `:q`, `:q!`, `:LINE`, `ZZ` and `ZQ` quit or jump.
- **Nothing gets changed or saved.** This version is read-only. Insert mode and commands that edit show "This version can't edit yet" and leave the text and the mode alone. That makes it safe to open any file with it.
- Resizing the window redraws. Pasted text and the mouse are ignored, except that the wheel scrolls.
- The terminal is always restored: after `:q`, an error, a trap, SIGTERM and SIGHUP. Ctrl-Z suspends and `fg` brings it back, if `pkg/tty` offers what's needed.

**How it's built**

- One loop: wait for an event, apply every event that's ready, paint once, wait again. It uses no measurable CPU when idle.
- Painting compares the new screen with the last one and sends only the cells that changed, in one write.
- Opening a file of 100 MB and moving around in it stays quick: a key touches only the lines on the screen.
- State in small groups, as the plan describes, not one big struct. Functions take only what they need. Ask for no capability that isn't used, and allow files only to be read.
- The logic that turns events into state and state into a screen works without a terminal, so tests can drive it: keys in, screen out. Write such tests, among them wide characters at the right edge, a file without a final line break, an empty file, a window of one row or three columns, and a lone `\r`.
- Look at Rust red's `src/editor/rendering.rs` for how the number column and the status line look, and stay close to that, in the default colors of the terminal.
- `package.blood` of `red` lists many packages that nothing calls yet. Keep them unless the build fails because of them.

If one of the libraries lacks something, don't work around it silently. Say what's missing. Reply with how to build and run it, what doesn't work yet, and how the parts will be replaced in 3b.
