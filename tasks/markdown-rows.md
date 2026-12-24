model: ada
effort: high
kind: translate
on: signatures-editor-programs
write: red/editor/display_layout/
write: red/editor/scroll/
write: red/editor/geometry/
write: red/editor/state/layout.blood
write: red/editor/state/markdown.blood
write: red/editor/selection.blood
check: blood check && blood lint red/editor && blood test red/editor/display_layout --timeout 120 && blood test red/editor/scroll --timeout 120 && blood test red/editor/recordings --skip-tag waits-for-the-user --timeout 120

# Rows of tables, pictures, blocks and hidden syntax

Fill in the bodies in `red/editor/display_layout/{segment,lines,cache,markdown}.blood` and what they need in `red/editor/scroll/rows.blood`, from `rust/red/src/editor/display_layout.rs` (171 to 220, 372 to 720, 924 to 1141) and `rust/red/src/editor.rs` (1492 to 1520, 5503 to 5575, 6590 to 6656, 6784 to 7084, 7847, 28440 to 28515). This is improvement **8** from `IMPROVEMENTS.md`: one function makes the rows of a line and remembers them, and one walker moves over them. It works for plain text already. Now it has to know the other three kinds and text with hidden parts.

- The signatures come from another worker's task. `tasks/notes-markdown.md` has the thinking behind them. Two things changed since it was written, and it says so at its top.
- `Concealment`, `LineConcealments` and `merge_ranges` in `display_layout/markdown.blood` belong to another worker who writes them right now, and so do the tables, blocks and pictures under `red/editor/markdown/`. Leave those bodies alone. For your tests, build a `TableLayout`, `BlockLayout`, `ImageLayout` and hidden ranges by hand, with the results that the Rust's own tests expect.
- **Existing behavior must not change.** All recordings pass with plain text today, and they're part of the check. Plain text must not get slower or bigger either: no allocation and no lookup that isn't there now.
- Keep every point under "Keep" in improvement 8. Above all, drawing looks for blocks before pictures, and scrolling does it the other way round.
- An edit throws away every remembered row of that file that isn't plain text, because one line can open a code block far below. Row memory stays within its 1 MiB.
- An index in `payload` is only valid for the generation it was made for. Make it impossible, or at least a loud failure, to read a payload of another generation.
- Random tests: for random text, widths, hidden ranges, tables, blocks and pictures, the remembered rows equal freshly made ones, walking down and up again ends at the same place, and counting rows agrees with walking. Give each run a fixed seed and a limit.

**Don't connect anything.** The places outside of your files that have to call this, such as `rendering/`, `actions/`, `mouse/` and `state/later.blood`, come in a later job. `RowViewport.markdown` and `MotionContext.markdown` stay `.None` until then. Say in your reply what each of those places has to pass.

**Rules**

- Follow `PORTING.md`. Rust red decides, also where it looks wrong. If you see a likely bug, name the file, line and shortest input in your reply.
- Keep the declared signatures. If one can't work, change as little as possible and say so in your reply.
- **Take expected values from the Rust, never from your own port.** Port the unit tests in `display_layout.rs` from 1444 on by name, unless they need comments or suggestions in the text.
- Remove a `todo.port` only when its body is finished. Files stay under 500 lines, functions at about 60.

Reply with what a reviewer should look at first, what callers have to do differently from the Rust, and anything that you could not express or test.
