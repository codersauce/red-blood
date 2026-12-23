model: astra
kind: tests
write: pkg/vimlet_host/
check: blood check && blood lint pkg/vimlet_host

# Write the test host for vimlet, its recorded cases and its tests

vimlet interprets keys, and a host owns the text. `pkg/vimlet_host` is the smallest host that can drive it, for tests and for timing. vimlet itself is being ported by others at the same time. Its signatures in `vimlet/` are final, but most bodies still end the program with "not ported yet", so your tests compile and can't pass yet. That's expected. I run them as soon as vimlet works, so translate them exactly.

**1. The host.** Port `StringHost` from `rust/vimlet/examples/support/mod.rs`. Leave out the Ropey host.

**2. The recorded cases.** `vimlet/fixtures/keys.jsonl` (393 cases) and `vimlet/fixtures/random.jsonl` (325 cases) hold what Rust vimlet did after every key. `tools/recorder/vimlet.rs` wrote them. Port the parts of that file that press the keys and describe each step and state in words, so that the descriptions are the same character by character.

- One test runs all cases of `keys.jsonl`, and one all of `random.jsonl`. For each case, compare the steps, the text and the state after every key, and all registers at the end. Stop a case at its first difference and go on with the next case.
- A failing test shows how many cases differ, and the first few with the case's name, the key, what came out and what was expected.
- `keys.jsonl` also holds Neovim's final state for each case. A third test compares the end of each case with it, as `examples/trace.rs` and its checks do. Each case only checks the fields that the recorder kept.
- Each test also checks how many cases it ran.

**3. vimlet's own tests.** Port all 36 tests of `rust/vimlet/tests/contracts.rs`, both of `rust/vimlet/tests/command_line.rs` (the cases are in `vimlet/fixtures/command_line.json`), and the 7 of `rust/vimlet/tests/text.rs`. Keep their names, as sentences with spaces. The ropey comparisons become comparisons with a text in chunks. If a test can't be expressed in Blood, leave it out and say so in your reply.

**4. The timing.** A program `vimlet_host.time` that does what `speed` in `tools/recorder/vimlet.rs` does: it plays all cases of `keys.jsonl` 200 times, takes the best of 5 runs, and prints the nanoseconds per key.

Split the files by topic. A random case can run away while vimlet has bugs, so stop a case after 300 steps for one key or 3,000 bytes of text, as the recorder does.
