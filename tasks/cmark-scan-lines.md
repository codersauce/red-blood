model: astra
write: pkg/cmark/scan_start.blood
write: pkg/cmark/scan_blocks.blood
check: blood check && blood lint pkg/cmark && blood test pkg/cmark/scan_lines_tests.blood

# Recognize what starts a Markdown line

Write the bodies of `pkg/cmark/scan_start.blood` and `scan_blocks.blood`, from `third_party/pulldown-cmark/scanners.rs` lines 99–424, 514–751 and 799–845: indentation with tabs, list and quote markers, alerts, task boxes, rules, headings, table separators and code fences.

Read the README of the package first, sections "Scanners" and "Caller contract". The design, the byte helpers in `scan_bytes.blood` and `is_ascii_punctuation` are done. Two other workers write the other scanners at the same time, so change only your own files, and tell me if you need something from theirs.

- Keep the Rust's order of operations, so that both can be compared, and its odd limits. Extensions that we leave out (`README.md`) stay out.
- The tests are done and have to pass as they are. If a recorded answer seems wrong, stop there and say why.
- Everything here runs for every line of a text. So no copies of text that stays as it is, no allocations where the Rust has none, and never more than one pass over the same bytes.
