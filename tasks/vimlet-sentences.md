model: astra
kind: improve
write: vimlet/motion/objects.blood
check: blood check && blood lint vimlet && blood test vimlet pkg/vimlet_host/recordings_tests.blood pkg/vimlet_host/operation_tests.blood

# Sentence motions read only the text around the cursor

`(`, `)`, `is` and `as` split the whole text into sentences on every key (`sentence_units` in `vimlet/motion/objects.blood`). Change them to read only what they need. This task is improvement 30 in `IMPROVEMENTS.md`. The Rust is in `rust/vimlet/src/motion/objects.rs`.

- **Every answer stays the same,** for every text, position and count. The tests in `vimlet/motion/sentence_tests.blood` compare 300 random texts with the Rust. One test ends when a motion reads far away from the cursor. It fails today.
- **Find out where the splitting starts anew,** and begin there. `IMPROVEMENTS.md` names three places that look like a fresh start but aren't. Say in a comment which rule makes your starting point right.
- **Stop when there's enough.** Forward motions and objects need sentences up to the one they end on. Going back can need more than the nearest starting point.
- **A text without blank lines** has no nearer starting point than its beginning. That's fine, but the rest of the text after the last sentence needed must stay unread.
- **Keep it simple.** Prefer one clear way to walk over sentences to several special cases. Change private functions only.
- The random texts are small. Before you finish, compare the old and the new code on many more random texts of your own, with a memory and time limit, and leave that program out of the project.

In your reply, explain why your starting point always gives the same sentences, and how many extra texts you compared.
