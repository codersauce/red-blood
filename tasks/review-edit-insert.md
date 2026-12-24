model: ada
effort: high
kind: review

# Look for differences in typing, pasting and repeating

Review these files against the Rust they were ported from. Each names its source at the top: `red/editor/actions/{edits,lines}.blood`, `red/editor/edit/{indent,paste,shift_lines,blocks,registers}.blood`, `red/editor/indentation.blood`, `red/editor/edit_history.blood` and `red/editor/repeat/{record,replay,blocks}.blood`. **Improvements 2, 9, 11 and 13** in `IMPROVEMENTS.md` touch them. Another worker wrote them.

Random keys and 682 recordings already agree with Rust red, all in Normal and Insert mode with plain keys. So look hardest at what those don't reach:

- Red's own actions from a binding or the command palette, such as `InsertString`, `DuplicateLine`, `IndentLine`, `DeleteBlock`, `Paste` and `InsertBlock`, with counts, in Visual and Visual Block mode, and at the ends of the file.
- Pasting from the terminal (bracketed paste) in every mode, with several lines, with `\r\n`, with text wider than one cell, and into a block.
- Dot after each of them, after an undo, after a macro, after a failed action, and with a count.
- A repeat or a paste that fails halfway: which text, undo step and mode are left?
- Undo: how many steps one action makes, and where the cursor goes back to.
- Tabs, wide characters, combined characters, an empty file, and a file without a line break at the end.

**How to review**

- Compare the Blood with the Rust, function by function. Assume that the tests miss something. They pass, so look for what they don't cover: errors, order of steps, limits, empty and huge input, what happens when a step fails halfway, and what another program does at the same time.
- Prove each finding with a small test or program in a scratch folder, and give the shortest input, what Rust does and what the port does. Say so when you couldn't run it.
- `PORTING.md` and the plan's "Differences from Rust red" list what's meant to differ. Don't report that.
- Then judge how the code reads next to `vimlet/motion/objects.blood`: names, order, length, comments. Name the files that need another round, and what's wrong with each.
- Reply with the findings, the worst first, each with file and line on both sides. Leave out what you only suspect to be a matter of taste. If a part is fine, say so in one line.
