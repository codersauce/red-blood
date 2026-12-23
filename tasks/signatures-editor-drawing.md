model: ada
effort: xhigh
kind: signatures
write: red/editor/
write: red/main.blood
write: red/cli.blood
write: red/startup.blood
write: red/package.blood
check: blood check && blood lint red

# Declare drawing, startup and the main loop in Blood

Write the signatures of how `red.editor` draws the screen, how the program starts, and how its main loop runs, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src/editor/rendering.rs`, `editor.rs`, `main.rs`, `startup.rs` and `cli.rs`. The tables at the end of `PLAN.md` say which function goes into which file. This task includes **improvement 7** from `IMPROVEMENTS.md`, and nothing else in there.

**Files**

- `red/editor/rendering/`: `types`, `commandline`, `statusline/segment`, `statusline/draw`, `statusline/git`, `statusline/git_cache`, `statusline/symbols`, `statusline/bar`, `cells`, `segment`, `frame`, `motion`, `gutter`, `content`, `splash`, `window_bar`, `separators`, `overlays`, `brackets`, `highlights`, `dialog`, `cursor`.
- `red/editor/`: `run_loop`, `service_background`. `red/`: `main`, `cli`, `startup`.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away.
- `red/editor/state` and the files next to it are declared and reviewed. Follow how they pass groups, answer questions about later phases and note what to paint. If you need another field or note, add it there in the same style, and list it in your reply.
- Leave out what only Helix, Husk or Rust itself needs, and what belongs to later phases, and say so in your reply. Text gets edited from step 3c on.

**Decisions that matter most**

- **Drawing changes nothing (improvement 7).** `finish` has settled the cursor and the view before. Drawing reads the state and writes into a `RenderBuffer`. Go through every place where the Rust changes the editor while it draws (`editor/rendering.rs:1437` is one), and say where that happens now.
- **What to paint gets decided once.** Paint only the rows that the notes name, but end up with the same screen as a full paint. The recordings check the full paint, and a test will compare both after every step.
- **Speed.** A key press that moves the cursor in a file of 100 MB takes less than 1 ms, all the way to the bytes for the terminal. Typical frames allocate next to nothing. Say how your design gets there.
- **One wait.** The loop sleeps until a key, a resize, a timer or a worker's result arrives. `probes/poolprobe` and `red/preview` show what works. The program restores the terminal in every case, also after Ctrl-Z, a crash or a closed terminal.
- **Startup.** `red-blood FILE...` with the options that phase 3 has. An option that isn't ported yet gives a clear message. `red/preview` and the current `red/main.blood` stay until the new loop can open, draw, move and quit, so put the new program where both can exist for now, and say how to switch over.
- **Git status in the status line** needs a child program and is improvement 3, in phase 4. In phase 3 only the branch name appears, if red gets it without a program. Otherwise say what it takes.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
