model: ada
effort: xhigh
kind: translate
write: pkg/rope/
check: blood check && blood lint pkg/rope pkg/rope_time && blood test pkg/rope

# Fill in the text buffer `rope`

Write the body of every `todo.port` in `pkg/rope`. The signatures and the design are final, unless a measurement shows that the design can't be fast enough. Then change the private parts, and say why. If a public signature can't work, leave it and tell me in your reply. This task includes no improvements beyond the design itself.

**Correct**

- `recordings_tests.blood` compares 3,200 edits with Ropey 1.6.1. `model_tests.blood` compares random edits with a plain string and checks chunks, walks, nested slices and copies. Don't change either. If you think a test is wrong, say so.
- Also run the model test's `edit_both` and `check_everything` with at least 2,000 other seeds, in a program that isn't part of the project. Use a memory and a time limit.
- Test what those two can't see, in a small `tree_tests.blood`: the tree's own rules after edits. The counts of every branch match its children, the links between blocks match the tree's order, no block is over its limit, and slots are reused, so a long session of typing and deleting doesn't grow the memory.

**Fast**

This decides whether we use it at all. `blood build rope_time.main -o /somewhere/rope-time` makes a program that times it on a file. Run it on `rust/red/src/editor.rs`. I repeat it next to Ropey with `tools/compare-rope`. Everything has to stay below these limits, which are twice Ropey's times. Aim for well below, so that a busy computer doesn't push it over:

| | At most |
|---|---|
| open | 788 µs |
| copy to a string, also after 10,000 scattered edits | 106 µs |
| edit anywhere (the time includes copying the text once per 10,000 edits) | 330 ns |
| type in one place (the same) | 120 ns |
| line to character | 234 ns |
| character to line | 222 ns |
| character to byte | 142 ns |
| byte to character | 114 ns |
| one character | 140 ns |
| copy a line | 392 ns |
| walk all characters, each | 3.4 ns |

An edit in a line of 10 MB has to stay about as fast as in a normal file. So does removing most of a large text.

**Readable**

`PORTING.md` names the files that set the standard. The six files you designed will grow, so split them by subject before one gets long. Keep the special cases for `\r\n` in one place. Explain why a trick is there, not what the code does.

In your reply, give the measured time for every row, and say what limits the slowest one.
