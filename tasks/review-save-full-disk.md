model: ada
effort: xhigh
kind: review

# Review: a file stays whole when saving it fails

Rust red overwrites a file in place from the start (`write_contents` in `rust/red/src/buffer.rs`). When the disk fills up halfway, the end of the old file is lost. The port is meant to keep the old file: `write_open_file`, `overwritten_bytes`, `replace_contents`, `overwrite`, `put_back` and `write_from` in `red/text/buffer/disk.blood`, with tests in `red/text/buffer/disk_full_tests.blood`.

The order of the work: write the part beyond the old end, overwrite the rest, shorten the file if the new text is shorter. After a failure, write the overwritten bytes back and restore the old length. If that fails too, the message says that the file is damaged.

Look for these first:

- A failure at any step, or two in a row, after which the file is neither the old nor the new text and the message doesn't say so.
- A failed save after which the buffer counts as saved, or after which the next save refuses because it takes its own rest for a change by another program.
- What differs between file systems: ones that write a changed block to a new place (APFS, Btrfs), sparse files, network drives that report a full disk late, quotas and size limits.
- A forced save: the old bytes come from a second open of the same path. The file may be replaced between the two, unreadable, very large, or a link.
- An empty old or new file, equal lengths, and a short write of zero bytes.
- Whether the tests really fail the write at every step, and which case they miss.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
