model: ada
effort: high
kind: review

# Review the parts of Flare that work without the editor

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers with text and steps. This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

Compare each Blood part with its Rust source:

| Blood | Rust, below `rust/red/src/` |
|---|---|
| `red/guide/{script,reach,words}.blood` | `guide/{script,reach}.rs` |
| `red/guide/{catalog,briefing,sight,manual}.blood` | `guide/sight.rs` |
| `red/ui/guide/{types,layer,rows,draw}.blood` | `ui/guide.rs` |
| `red/ui/guide/arrows.blood` | `ui/guide_arrows.rs` |
| `red/ui/guide/{glow,light,shine,sparks,lit}.blood` | `ui/guide_light.rs` |
| `Effect` in `red/commands/`, `shared_shortcut_entries` in `red/commands/command_palette/shortcuts.blood` | `command_palette.rs` |
| `red/text/undo/ways.blood` | `undo.rs`: `way_to`, `first_change_since` |
| `red/editing/window/arrangement.blood` | `window.rs`: the arrangement of windows, `shape`, `restore_arrangement` |
| `red/syntax/explore/named.blood`, `red/syntax/explore/index/defining.blood` | `explore/{analyze,index}.rs`: `spoken_name`, `definitions_named`, `files_defining` |

The recordings from Rust red pass (`red/guide/fixtures`, `red/ui/fixtures/guide_*.jsonl`, and others that the tests name). So look for what they don't cover. `tools/recorder/red_parts/guide.rs` shows how they are made.

Known and accepted: the port has no terminals and no palette entry for Flare yet, so `terminal.new`, `terminal.toggle` and `editor.guide` are missing in the palette.

Questions:

- Where does the port behave differently from the Rust? Think of text that arrives in pieces, letters outside ASCII, very small areas, numbers at their limits, empty lists, windows that are gone, and a history that lost its oldest changes.
- Can the model's text do more in the port than in Rust red: a step that Rust refuses, a command that asks first there and doesn't here, or text that gets to the model or the screen although Rust leaves it out?
- Can anything trap, never end, or take very long? Rust saturates in many places where Blood stops the program.
- Is anything drawn again and again while nothing moves?

Try your suspicions with small tests. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Say which of them you confirmed with a test. Leave out matters of taste, and don't change any files.
