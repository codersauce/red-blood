model: astra
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/markdown/images/decode.blood
write: red/editor/markdown/images/resample.blood
write: red/editor/markdown/images/grid.blood
write: red/editor/markdown/images/decode_tests.blood
write: red/editor/markdown/images/resample_tests.blood
write: red/editor/markdown/images/grid_tests.blood
check: blood check && blood lint red/editor && blood test red/editor --timeout 120 -k "markdown questions decode" && blood test red/editor --timeout 120 -k "markdown questions pixels" && blood test red/editor --timeout 120 -k "markdown questions resize" && blood test red/editor --timeout 120 -k "markdown questions cells" && blood test red/editor --timeout 120 -k "markdown questions grid" && blood test red/editor --timeout 120 -k "markdown questions placeholder"

# Decode, shrink and sample pictures

Fill in the bodies of `red/editor/markdown/images/{decode,resample,grid}.blood` from `rust/red/src/editor/markdown_images.rs`: 1696 to 2054 and 2389 to 2487. No improvement is included.

- **Decoding** uses Blood's `image` package. It has to refuse what the Rust refuses: more than 8 MiB, an edge over 8,192 pixels, more than 32 MiB of pixels, no pixels, and every format except PNG, JPEG and GIF. Check the sizes with `image.probe` before anything big gets allocated. All of these are "unsupported image", except for "too large". A GIF gives its first picture.
- **Shrinking** is a port of `resize` from Rust's `image` crate 0.25.10 (`src/imageops/sample.rs`: `vertical_sample` first, then `horizontal_sample`, with `f32` weights, Lanczos3 with support 3 or Catmull-Rom with support 2). The jail doesn't have that crate's source. Its algorithm: for each output position, the center is `(out + 0.5) * ratio` with `ratio = in / out`, `sratio = max(ratio, 1)`, `src_support = support * sratio`. `left = clamp(floor(center - src_support), 0, in - 1)`, `right = clamp(ceil(center + src_support), left + 1, in)`. Then `center -= 0.5`, each weight is `kernel((i - center) / sratio)`, and all get divided by their sum. The vertical pass keeps `f32` without clamping. The horizontal pass clamps to 0 and 255 and rounds half away from zero. The same size just copies the pixels. `markdown questions resize` compares checksums, so every pixel has to be the same. `f32` arithmetic in the same order is what makes that work: no `f64`, no fused multiply-add, and the sum of the weights goes from left to right.
- The kernels: Lanczos3 is `sinc(x) * sinc(x / 3)` for `|x| < 3`, with `sinc(0) = 1` and `sinc(t) = sin(t * pi) / (t * pi)`. Catmull-Rom is the cubic with B = 0 and C = 0.5: `((12 - 9B - 6C) * |x|^3 + (-18 + 12B + 6C) * |x|^2 + (6 - 2B)) / 6` below 1, and `((-B - 6C) * |x|^3 + (6B + 30C) * |x|^2 + (-12B - 48C) * |x| + (8B + 24C)) / 6` below 2. The Rust computes `sin` in `f32`. If the C library's `sinf` isn't reachable, say how far the results are off instead of accepting it silently.
- One pass of the crate, for one output position. `powi(3)` is `a * a * a`, and every value is an `f32`:

  ```rust
  let ratio = size as f32 / new_size as f32;
  let sratio = if ratio < 1.0 { 1.0 } else { ratio };
  let src_support = filter.support * sratio;
  let input = (out as f32 + 0.5) * ratio;
  let left = clamp((input - src_support).floor() as i64, 0, size - 1);
  let right = clamp((input + src_support).ceil() as i64, left + 1, size);
  let input = input - 0.5;
  // The weights, and their sum from left to right. Afterwards each one is divided by the sum.
  let w = kernel((i as f32 - input) / sratio);
  // Each of the four channels starts at 0.0 and adds `channel * w` from left to right.
  ```
- The result of a picture with a side of 8,192 pixels has to be ready in well under a second. Don't allocate per pixel.

**Where this belongs.** `tasks/notes-markdown.md` describes the design and what gets connected later. Two things changed since it was written, and the signatures say so: `document` keeps one text per revision, but each part parses it with its own options, and local pictures load during the paint. This is a job of its own: other workers write the rest of `red/editor/markdown/` right now. So don't connect anything, don't touch files outside of your list, and leave their `todo.port` bodies alone.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** `questions.jsonl` has answers of the Rust itself, and the tests for them exist already in `questions_tests.blood`. Don't change either. Never skip a case or loosen a comparison.
- Also port the unit tests of the Rust by name, as far as they need nothing of other jobs. Put them next to the code, in `_tests.blood` files of their own. In your reply, name every test that you left out and what it needs.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
