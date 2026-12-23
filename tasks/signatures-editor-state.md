model: ada
effort: xhigh
kind: signatures
write: red/editor/
write: red/config/action/facts.blood
write: red/config/later.blood
check: blood check && blood lint red/editor && blood lint red/config

# Declare the editor's state and its main flow in Blood

Design the state of `red.editor` and write its signatures, so that other workers can fill in the bodies file by file. The Rust is `rust/red/src/editor.rs` (51,000 lines, a third of them code) and `rust/red/src/editor/`. "The editor", "Actions", "Main loop and background work" and "Which Blood files each big Rust file becomes" in `PLAN.md` decide the shape and the files. This task includes **improvement 7** from `IMPROVEMENTS.md`, and nothing else in there.

Step 3b of the plan opens files, moves, scrolls, splits windows, searches and shows messages. It doesn't edit text. Later steps and phases add the rest to what you declare here.

**Files**

- `red/editor/state/`: `editor`, `documents`, `input`, `screen`, `services`, and more groups if they need files of their own. `construct`, `windows`, `terminal_state`, `notices`, `themes`.
- `red/editor/events/`: `finish` (new), `changes`. `red/editor/actions/`: `dispatch`, `execute`.
- `red/editor/geometry/`: `window_layout`, `gutter`, `coordinates`, `bounds`.
- `red/editor/documents/`: `buffers`, `open`. `red/editor/session/quit`. `red/editor/languages/filetype`.
- `red/config/action/facts` (new, improvement 7) and `red/config/later` (new, see "How an area gets ported").

Four more signature jobs follow: display layout with scrolling and motions; events, input, search and the command line; drawing; and the main loop with startup. They build on your types. Their functions stay out, but your state has to hold what they need.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures. `facts` is finished code too, because the compiler checks that it's complete.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`. For new code, name the improvement and say in the comment above it what the function has to do. Bodies of up to three lines can be ported right away. See `red/system`, `red/text` and `red/language` for how effect rows and linear arguments stay checked.
- Leave out what only Helix, Husk or Rust itself needs, and say so in your reply.

**Decisions that matter most**

- **State in groups.** Go through all 213 fields of `Editor` and give each one a group, in a table in your reply: which group, which phase needs it, or gone, with the reason. Declare only the groups and fields that step 3b needs, and leave a comment where a later one joins. A function takes only the groups it needs. Show how it reads the documents while it changes the screen, and how an action that needs nearly everything stays readable. Two or three real examples in the code are better than a rule.
- **One finish step (improvement 7).** An action notes what changed: the cursor, some lines, the layout or everything. `finish` settles the view once after each action, and the loop paints once before it waits. Go through the 370 places that call `render`, and check that this vocabulary covers them. The recordings in `red/fixtures` have the screen after every input, so a finished step followed by one paint has to end up with the same screen and cursor. Say which places depend on a paint in the middle of an action, and how you handle each.
- **`facts`** answers for every action what the eight lists answer today: does it move, jump, repeat, can it be grouped, does it refresh the cursor goal, and so on. Name each list with file and line. Where two lists disagree today, keep both answers and point it out.
- **Later features.** Step 3b's code calls about 350 functions that belong to later phases, mostly questions such as "is a panel open?". Decide how they look, so that a later phase has one place to add the answer, and nobody has to hunt for callers. An action that isn't ported yet shows a message that says so. What would start by itself is switched off in `later.blood`.
- **Who owns the services.** Threads and clocks come from outside, so that tests run without them. A test builds an editor from texts, a config, a theme and a size, sends it inputs and reads the screen, without a terminal. Look at `tools/recorder/red.rs` and `tools/recorder/replay.rs`: the port gets the same player next, and the constructor and the state have to make that easy.
- **Moving a value out and putting it back** is the usual way to change something inside an enum or a group. Say where you use it, and why it's safe there.

`red/preview` is the thin read-only editor that `red/main.blood` runs today. It stays as it is until the real one replaces it. Take from it what works.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, the table of fields, a list of what callers have to do differently from the Rust, and anything that you couldn't express. If you see a likely bug in the Rust, name the file, line and shortest input.
