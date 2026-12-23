model: astra
kind: docs
write: vimlet/README.md
write: pkg/vimlet_host/guide_tests.blood
check: test -s vimlet/README.md && blood test pkg/vimlet_host/guide_tests.blood && blood lint pkg/vimlet_host

# Write the README for the Blood vimlet

Turn `rust/vimlet/README.md` and the guide in `rust/vimlet/src/guide/` into one `vimlet/README.md` for people who use the Blood package. vimlet is complete: all its tests pass.

- Start with what it does and the shortest working example, then how to connect it to an editor, then the recipes. Leave out what only concerns Rust, such as Cargo features, crates.io and Ropey, and vimlet's roadmap and release notes.
- **Use the Blood names.** The signatures in `vimlet/` differ from the Rust in places, for example `DocumentView` is generic and `ByteOffset` has a field `value`. Check every name you mention.
- **Every code example is also a test** in `pkg/vimlet_host/guide_tests.blood`, with the same code, so the README can't go stale without anyone noticing. `pkg/vimlet_host` has a small host you can use.
- Say in one line that this is a port of vimlet 0.2.1 that keeps its behavior.
- Write plain, short sentences. The README should be shorter than the Rust guide, not longer.
