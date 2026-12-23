model: astra
write: pkg/cmark/scan_links.blood
write: pkg/cmark/scan_labels.blood
write: pkg/cmark/scan_html.blood
check: blood check && blood lint pkg/cmark && blood test pkg/cmark/scan_links_tests.blood

# Recognize links, labels and HTML tags

Write the bodies of `pkg/cmark/scan_links.blood`, `scan_labels.blood` and `scan_html.blood`, from `third_party/pulldown-cmark/scanners.rs` lines 34–98, 952–1158, 1208–1522 and `linklabel.rs` lines 34–154.

Read the README of the package first, sections "Scanners" and "Caller contract". The design, the byte helpers in `scan_bytes.blood` and `is_ascii_punctuation` are done. Two other workers write the other scanners at the same time, so change only your own files, and tell me if you need something from theirs.

- Keep the Rust's order of operations, so that both can be compared, and its odd limits. Extensions that we leave out (`README.md`) stay out.
- The tests are done and have to pass as they are. If a recorded answer seems wrong, stop there and say why.
- Everything here runs for every line of a text. So no copies of text that stays as it is, no allocations where the Rust has none, and never more than one pass over the same bytes.
- `HtmlScanGuard` remembers where a search failed, so that a text full of `<!--` doesn't take quadratic time. The recordings have the four values after each search.
