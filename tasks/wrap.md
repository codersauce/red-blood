model: astra
kind: translate
write: pkg/wrap/
check: blood check && blood lint pkg/wrap && blood test pkg/wrap

# Wrap text as textwrap does

Write `lines` in `pkg/wrap/wrap.blood`. The Rust is in `third_party/textwrap` and `third_party/smawk`. Port what red uses: `wrap` with the options in our signature, and nothing else of the crate (no `fill`, `refill`, columns, or other line endings).

- **The four ways red wraps** are in `wrap_tests.blood`. The default word separator uses the Unicode line breaking rules, and our `unicode` package has them (`unicode.line_breaks`).
- **Widths come from an older version of unicode-width than the one in `pkg/unicode`.** `fixtures/char-widths.txt` has them all, with `-` for control characters. They differ in only 64 ranges. Take `unicode.char_width`, and keep the differences in a small table that a script writes, as `pkg/unicode/make-text-tables` does. Add a test that compares every character with the file.
- **Split the work into files that each do one thing,** for example words, widths and the two algorithms. `smawk` finds the best line breaks faster. If a simpler way gives the same breaks and isn't slower for paragraphs of up to 4,000 characters, take it and say so.
- **Speed.** red wraps inline comments while it draws. The Rust, measured with `wrap-speed` in `tools/recorder/crates/src/wrap.rs` on this kind of computer, needs for a text of 402 bytes: 3.4 µs with first fit, 9.1 µs with optimal fit. For 4,020 bytes: 31 µs and 96 µs. Ours may take 1.5 times as long. Add a `bench.blood` with the same texts, like the one in `pkg/skim`, and report the numbers.
- Floating-point penalties decide which break is best, so keep the Rust's order of operations there.
- Write `README.md` with an example, and add the crates' licence files. `pkg/skim` shows the form.
