model: ada
effort: high
kind: translate
on: signatures-editor-programs
write: red/
check: blood check && blood lint red && blood test red/editor --timeout 120 -k "markdown" && blood test red/editor --timeout 120 -k "picture"

# Show pictures in the editor

Everything for pictures exists: reading and shrinking them, placing them in rows, downloading them, and the bytes for Kitty, iTerm2, Sixel and block characters. Markdown rows are connected too. Now connect the pictures. The Rust is `rust/red/src/editor/markdown_images.rs`, `rust/red/src/editor.rs` 9440 to 9860 and 17944, and `rust/red/src/editor/rendering.rs` 1418 to 1690 and 4034 to 4054.

- **Host:** `ImageHost` starts next to the picker's host in `program_hosts.blood` and goes into `Services.images`. `service_background.blood` polls it, and a finished download wakes the loop through `reader_wake`. Quitting cancels downloads and never waits for one. An editor without pictures starts no thread and no program.
- **Asking the terminal:** once, before the first key is read, as in `probe_terminal`. Keys typed meanwhile must not get lost, and a terminal that doesn't answer must not delay the start by more than in Rust red. If it says nothing about the size of its cells, `apply_image_probe` needs the size from the window's pixels, as `ioctl_cell_pixels` does in the Rust. `note_probe` alone doesn't ask for it. `tools/check-editor` has terminals that you can use as a start for a test.
- **Frames:** begin both stages, let dialogs and lists hide what they cover, and commit only after the bytes were written. If writing fails, the next frame sends the pictures again. The reference paint of the recordings has its own stage and must not change the live one. Compare pictures before cells. An empty difference in the cells can still have pictures to send.
- **Leaving:** the pictures get deleted from the terminal before the screen is restored, also when a program is started with `:!`, and after a trap as far as Rust red does it after a panic.
- **Recordings:** `recordings/play.blood` stops at `observe_graphics` now. `tools/recorder/graphics.rs` says which words it has to write. `red/fixtures/pictures.jsonl` has 146 sessions, played with `blood run red/play_recordings.blood -- --file pictures`. All of them have to pass, down to the digests of the pixels. In `red/fixtures/later.tsv`, four recordings of `colors` with pictures wait for this job, and `moving_outside_a_diagram` from `lib` draws a Mermaid diagram, which the port leaves out for now.
- **An idle editor uses no processor time,** also while a picture shows.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- `tasks/notes-markdown.md` has the table of places, with Rust and Blood lines. The Blood lines moved a little since then. `document` keeps one text per revision but each part parses it with its own options, and local pictures load during the paint.
- Two other sessions work in `red/editor` too. In files that aren't about Markdown, add as few lines as you can, and don't reorder or rename anything.
- **A buffer that isn't Markdown must cost nothing new:** one check of its language, no copies, no parses, no new entry in a cache. Every frame and every key press goes through this code.
- **Never change a recording, a skip list or a comparison.** If a session can't pass, say why in your reply.
- Also port the unit tests of the Rust by name that the earlier jobs left out because they needed the editor. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, the sessions that still fail with a reason for each group, and anything that you could not express or test.
