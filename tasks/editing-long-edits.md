model: astra
effort: high
kind: translate
write: red/editing/window/
write: red/text/buffer/
check: blood check && blood lint red/editing && blood lint red/text && blood test red/editing && blood test red/text

# Windows keep their place through long batches of edits

`red/editing/window/follow_edits.blood` follows edits through the buffer's recent changes. The buffer drops these after 256 changes or 256 KB, and then a window falls back to `resync_view` and loses its place. Rust red never does: its `TrackedViews::observe` (`rust/red/src/window.rs`) sees every edit. The test "views follow long batches and big pastes" shows it. Its last number, 0, is a placeholder. Set it to what the test compares once all 40 recordings match, and change nothing else in the test.

This task fixes a gap in **improvement 1** from `IMPROVEMENTS.md`, and includes no other.

- While at least one window is tracked, the buffer keeps all changes since then, however many or big. Once the views are adjusted, it drops what's over the limits again. An error between the two must not leave the changes growing forever, so say how your design makes sure of that.
- Without a tracked window nothing changes: no more memory, no more time per edit. Name the memory peak for a 100 MB paste with and without a second window.
- Decide the smallest change to the interface, for example a counter of holders in the buffer's `ChangeLog`. `track_views` has to take the buffer as `mut` then. List what callers have to do.
- After this, does anything still need the fallback `resync_view`? If the revision can't be missing any more, delete it. If it can, say when.
- 10,000 edits in one batch with two windows take at most a few milliseconds more than with one window.

**Rules**

- Don't change fixtures or `package.blood`. In tests, only change the placeholder, and calls whose signature you had to change.
- The code reads as well as `vimlet/motion/objects.blood`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Reply with the design in a few sentences, the measured numbers, and what a reviewer should look at first.
