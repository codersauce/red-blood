model: ada
effort: xhigh
kind: translation
write: red/plugin/panel/text_panel/blocks.blood
write: red/plugin/panel/text_panel/rendered_lines.blood
write: red/plugin/panel/text_panel/assembly.blood
write: red/plugin/panel/text_panel/layout.blood
write: red/plugin/panel/text_panel/assembly_tests.blood
check: ! grep -n "todo.port" red/plugin/panel/text_panel/blocks.blood red/plugin/panel/text_panel/rendered_lines.blood red/plugin/panel/text_panel/assembly.blood red/plugin/panel/text_panel/layout.blood && blood check && blood lint red/plugin && blood test red/plugin/panel/text_panel/assembly_tests.blood --timeout 120

# Lay out conversations block by block in red's plugin panels

Write every body in these four files. The declarations in `red/plugin/panel/` were written so that seven jobs can fill them in, several at the same time. The Rust is `rust/red/src/plugin/panel.rs`, and each stub names its line. The tests are there too, but many of them need the code of the other jobs, so they can't pass before everything is merged. Run those that can, and list in your reply which ones you ran and what stopped the others. Compare every branch with the Rust, because the check can't show most mistakes yet.

Improvement 28 in `IMPROVEMENTS.md` is included, and no other one. Rust lays out the whole conversation for every piece of an answer. Here each block keeps its own layout, so a new piece lays out one block. Row numbers, offsets, link IDs, prompt cards and search ranges get put together from the blocks.

- What the user sees stays exactly the same as in Rust: every row, style, link, selection and offset, also for blocks with the same ID, empty blocks, separators, the streaming mark `▌`, and after a change of width, theme or picker mode.
- Appending a piece to a conversation of 10,000 blocks may not lay out, copy or highlight any other block again. Joining may walk over a small record for each row. If you find a cheap way to only join from the changed block on, use it. Measure it, and give the times for 100 and 10,000 blocks in your reply.
- A borrowed `TextLayoutLine` may not become invalid through a later call. If a signature allows that, say so.
- `red.ui.markdown` (`red/ui/markdown/`) is finished, and so are the links in `red/ui/text_link.blood`.

Write tests of your own in `red/plugin/panel/text_panel/assembly_tests.blood`: for random conversations and random pieces, the layout put together from remembered blocks equals one made from scratch. They must run without the other jobs' code.

If you see a likely bug in the Rust, port it as it is, and name the file, the line and the shortest input in your reply. Follow `PORTING.md`: names and order of operations stay close to the Rust, files under 500 lines, functions of about 40. All files of this package share the namespace `red.plugin`, and other jobs write the neighboring files at the same time, so give new private helpers names that can't collide. Don't change a signature that other files use, unless it's necessary, and say so if you do. No `todo.port` may remain in the files you write.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
