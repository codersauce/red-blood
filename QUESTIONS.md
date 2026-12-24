# Questions for the next stop

1. May I list four recordings in `later.tsv`? Two draw Markdown tables, which comes in phase 8. One opens a Husk file, and the port leaves Husk out. The fourth is `damaged_reports`, where Rust red keeps reading from a language server that it says has stopped. `STATUS.md` has the details. The other 23 that waited pass by now.
2. May I record 51 sessions with pictures again? They show `photo.jpg` or `gray.png`. Rust red's JPEG decoder rounds a little wrongly, and its next version gives exactly the port's pixels. So I'd use that one in the recorder's copy of red, and make `gray.png` an 8-bit picture.
3. A second push to the public repo, once there's more to fix than the newer checkout action?

## Decided

On 2026-12-23, during steps 3c and 3d:

- **The public repo `fcoury/red-blood-libs`** gets one commit with the 727 files of the reviewed copy (`76b7862`), with three comments changed. Every later push needs your OK.
- **A full disk during a save** leaves the old file whole. A test fails the write at every step, and Ada reviews it.
- **Red's older actions behave like the keys** (improvement 9). The 47 recordings get new expected values in a commit of their own, checked against Neovim where it applies, and listed at the next stop.
- **The last 38 Helix recordings** are marked as left out, each with that reason, unless one checks something that isn't about Helix.

On 2026-12-23, after step 3b:

- 3c may start, and 3d may follow without another stop.
- A count before Ctrl-Z suspends only once.
- Two ideas get built, each in a commit of its own that lists the recordings and random keys it changes: the search preview that stops at the first match, and scroll margins limited to half the window. Random keys in red's own tests come later, as a change in red.
- The public repo gets only the libraries, for now without `red`.

On 2026-12-23 you said yes to all six questions from phase 2:

1. `require` may stop with a clear error inside a `table.sort` or `string.gsub` function.
2. Two recordings of Lua errors were corrected.
3. The port searches the workspace without an index, unless searching feels slow.
4. An `excludesFile` with a space in its path counts, and one recording was corrected.
5. Correcting a wrong expectation of my own in `pkg/cmark` was fine.
6. A public repo, `fcoury/red-blood-libs`, may hold one fresh commit with `pkg`, `vimlet`, `red`, `third_party`, `tools/linux`, `tools/limited`, `tools/check-tty` and the workspace files, under the MIT licence and with GitHub's noreply address. You see the final list of files before the first push, and I ask before every later one.

Also decided that day: only a line feed ends a line (improvement 32), and a color such as `#1éé1` gets reported as invalid.
