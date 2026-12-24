model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/images/overlap.blood
write: red/editor/markdown/images/kitty.blood
write: red/editor/markdown/images/iterm.blood
write: red/editor/markdown/images/sixel.blood
write: red/editor/markdown/images/overlap_tests.blood
write: red/editor/markdown/images/kitty_tests.blood
write: red/editor/markdown/images/iterm_tests.blood
write: red/editor/markdown/images/sixel_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown questions overlays"

# Send pictures to the terminal

Fill in the bodies of `red/editor/markdown/images/{overlap,kitty,iterm,sixel}.blood` from `rust/red/src/editor/markdown_images.rs`: 2055 to 2388, 2417 and 2488 to 2586. They cut a picture around the dialogs that cover it, and turn pixels into what kitty, iTerm2 and Sixel terminals read. No improvement is included.

- What goes to the terminal has to be the same bytes in the same order. Only the PNG inside an iTerm2 sequence may be packed differently, but it has to decode to the same pixels.
- `crop_rgba`, `fit_inside`, `resample_rgba` and `graphics_pixel_size` belong to another worker who is on `resample` and `grid` right now. Call them. For your tests, use pictures that need no resizing, or test the functions that get finished pixels (`kitty_transmit_data`, `iterm_transmit_rgba`, `encode_sixel`).
- `encode_sixel` runs over every pixel. Keep it linear and don't build a string per pixel.
- `hash_region` only has to tell equal and different cells apart within one run. It doesn't have to give Rust's number.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write the rest of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
