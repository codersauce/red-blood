model: astra
kind: translate
write: pkg/jsonc/
check: blood check && blood lint pkg/jsonc && blood test pkg/jsonc

# Port the filter that removes comments from JSON

Fill in `strip_comments` in `pkg/jsonc/jsonc.blood`. The Rust is `third_party/json_comments/lib.rs`, with its default settings. red reads themes and VS Code settings with it.

- The Rust is a reader that works on any part of the bytes. We only need whole texts, so take the simplest form that gives the same answers, including which texts fail.
- Copy runs of unchanged text at once instead of byte by byte.
- Write a short `pkg/jsonc/README.md`: what it does, an example, and where it comes from. Copy the licence file to `pkg/jsonc/LICENSE`.
