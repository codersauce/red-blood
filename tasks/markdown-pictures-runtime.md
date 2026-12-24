model: ada
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/images/types.blood
write: red/editor/markdown/images/runtime.blood
write: red/editor/markdown/images/commit.blood
write: red/editor/markdown/images/fetch.blood
write: red/editor/markdown/images/view.blood
write: red/editor/state/images.blood
write: red/editor/markdown/images/types_tests.blood
write: red/editor/markdown/images/runtime_tests.blood
write: red/editor/markdown/images/commit_tests.blood
write: red/editor/markdown/images/fetch_tests.blood
write: red/editor/markdown/images/view_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown questions" && blood test red/editor --timeout 120 -k "markdown picture"

# Downloads, frames and placements of pictures

Fill in the bodies of `red/editor/markdown/images/{types,runtime,commit,fetch}.blood`, of `red/editor/state/images.blood`, and in `images/view.blood` everything except for `paint_markdown_image_segment`. The Rust is `rust/red/src/editor/markdown_images.rs`: 188 to 1085 and 2587 to 2860. This is part of improvement **19** from `IMPROVEMENTS.md`: pictures on disk get checked once per paint, and `markdown_images = "off"` reads and downloads nothing.

- **Local pictures** load during the paint, as in the Rust. `checked` and `paint_number` make sure that each file is looked at only once per paint, however many windows show it. A picture that changed on disk shows with the next paint.
- **Downloads** run on a worker, through `red.system.children` with `curl`. `red/system/download.blood` shows how, but it only allows HTTPS, while red's pictures may also come over HTTP. Look closely at the arguments: a web address comes from a file somebody else wrote, so it must never be read as an option, a file, or another protocol, also after a redirect. Keep the Rust's limits: 5 seconds, 8 MiB, and the same number of redirects.
- Closing a file, switching pictures off, and quitting cancel downloads, and quitting never waits for one. A late reply for a request that's out of date changes nothing.
- **Frames.** A frame collects what got painted, dialogs cover some of it, and then the difference to the last frame goes to the terminal. The order of the bytes is what matters: `graphics_payload`, `commit_visible` and `shutdown_sequence` have to give what the Rust gives, except where the Rust goes through a hash map in random order. There, sort by id and say so. `tools/recorder/graphics.rs` shows what the recordings compare.
- Pixels are kept once and referred to by `PixelId`. They're freed when no picture, frame or pending draw uses them. Show in a test that opening and changing many pictures doesn't keep the old pixels.
- The tests' names contain "markdown picture", so that the check at the top runs all of them. Port the unit tests from 2901 on that need no editor. For the network, use a stand-in for `curl`, never a real address.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write other parts of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
