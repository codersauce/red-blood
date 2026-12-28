# Design improvements: details

These are the details behind "Design improvements" in `PLAN.md`, with the same numbers. Ada reads an entry before writing the types and signatures for that area, and reviewers compare the result with it.

They come from six reviews of Rust red on 2026-12-23. Paths are relative to `src/` in red, and line numbers are those of the pinned commit. The main claims were checked in the code. The designs are proposals, so the signatures step can still change them.

**Order.** Numbers 1, 2, 7 and 8 get settled before the editor's core, because everything else builds on them. Number 9 follows vimlet. Number 16 comes before any feature that asks a language server, and 20 and 21 come before the other plugin work.

## Shared pieces

### 1. Each buffer keeps a list of its latest edits

- **Today:** Pressing Enter copies the whole file twice (`editor.rs:18005, 19332`). The indenter (`syntax_indent.rs:279`), the adapter for vimlet (`editor/file_vim/apply.rs:233, 315`), the highlighter (`highlighter.rs:1291`) and formatting on paste (`editor/save.rs:364`) compare whole texts. Paste makes its copy even if that setting is off (`editor.rs:22029, 22085`). The window tracker keeps the text from before each edit (`window.rs:1573`).
- **In the port:** Only the buffer can change text, so it knows every edit. It keeps the latest ones with their revision numbers. `edits_since(revision)` returns them, or nothing if the list doesn't go back that far. Then the caller starts over from the whole text.
- **Keep:** What each of them does with the result.

### 2. An edit names its document

- **Today:** These switch the focused window to a file, edit it, and switch back: `editor.rs:9781, 29379`, `editor/agent_lsp.rs:967`, `editor/buffer_do.rs:22`, `editor/file_watch.rs:528`, `editor/rpc_commands.rs:103` and `editor/shell_command.rs:582`.
- **In the port:** `edit(document, range, text)` works for any open document. Windows hold the document's id.
- **Keep:** Where the cursor is when you return to a file (`editor.rs:27946`).

### 3. One service runs all child programs

- **Today:** Eight places look after long-running programs: `plugin/process.rs:175`, `plugin/rpc.rs:515`, `plugin/companion.rs:160`, `lsp/client.rs:221`, `copilot.rs:487`, `codex/mod.rs:629`, `claude/launch.rs:108` and `editor/shell_command.rs:334`.
  - *Programs that stop reading:* JSON-RPC plugins fail after 10 seconds (`plugin/rpc.rs:746`) and Claude after 30. Language servers, Copilot and Codex have no limit. The editor waits for a free place in a queue of 512 messages (`lsp/client.rs:347`), which is how it freezes.
  - *Stopping:* A language server keeps running when its client is dropped. A cancelled `:!` can leave programs behind. The installer signals a process group after its leader is gone (`language_tools/store.rs:285`).
  - *Waiting on the main thread:* `git status` for the status line (`editor/rendering.rs:802`), `cargo locate-project` (`lsp/manager.rs:896`), and a lock that a plugin's helper program holds until it answers (`editor.rs:9685, 11678`).
- **In the port:** One thread waits for all pipes with `poll`, plus a pipe that wakes it. Callers queue bytes and get events back. A spec says how a program gets its environment, its process group, its limits and its way of being stopped, and how its output is cut into messages. `run` is for short programs. JSON gets decoded elsewhere, so a large message doesn't hold up the others.
- **Tried out:** `probes/childprobe` does this for four programs, on macOS and Linux arm64. `std.sys.spawn_io` hides its pipes, so the service starts programs with `posix_spawnp`. It notices their end through kqueue or `pidfd_open`, because a worker can't sit in `waitpid` without holding up others. When a write fails, the pipe has to be closed at once. Otherwise it always counts as writable, and the loop spins.
- **Keep:** A server started with `:!server &` goes on running. Plugins get an empty environment plus a list of allowed variables (`plugin/process.rs:197`, `plugin/registry.rs:1120`), but helper programs get everything (`plugin/companion.rs:174`).
- **You could notice:** A plugin hears sooner that a program ended, if that program left another one running (`plugin/process.rs:549`). The number of Git changes can show up a moment later.

### 4. One way to save a file, on a thread of its own

- **Today:** There are eight versions: `config.rs:2786`, `preferences.rs:88`, `file_io.rs:43`, `private_storage.rs:187`, `publication.rs:313`, `grammar.rs:251`, `lsp/workspace_edit.rs:925` and `session.rs:607`. Three never make sure that the data is on disk. Settings get emptied first and then written (`preferences.rs:747`). If that fails for a plugin, the editor ends (`editor.rs:10909`).
- **In the port:** `write` creates a temporary file next to the real one, syncs it, renames it and syncs the folder. `saver` is a thread that does this in order. For settings, it takes a lock, reads the file again, applies only this window's changes, and writes.
- **Keep:** `:w` writes into the existing file (`buffer.rs:862`). The config file may be a link, but private files may not. Each kind of file keeps its permissions. For example, new files from an agent or a rename across files are private (`lsp/workspace_edit.rs:933`), while `:w` follows the umask. A plugin gets its answer after the write (`editor.rs:24866`). Quitting waits until everything is written.

### 5. One JSON-RPC connection

- **Today:** `plugin/rpc.rs:185, 871`, `lsp/client.rs:570, 1034, 1203`, `copilot.rs:341, 570` and `codex/mod.rs:2666`.
- **In the port:** `peer` reads and writes messages and hands out ids. `waiting` keeps open requests with their deadlines. Options cover what differs: headers or lines, strictness, the form of ids, and the largest message.
- **Keep:** What each of them does with a damaged or oversized message.

### 6. One store for languages

- **Today:** Each `Highlighter` compiles a language's queries the first time it needs them (`highlighter.rs:1490`). Pickers (`ui/picker.rs:497, 2947`), hover popups (`ui/hover_info.rs:594`), theme previews (`editor/theme_browser.rs:373`) and the workspace diff (`plugin/workspace.rs:2110`) each have one. Configured languages get compiled twice at startup (`language.rs:27, 161`).
- **In the port:** The editor owns one store, and lends it out. It compiles a language once, on first use. A theme only maps names to styles. Reloading languages replaces the store.

## Editor

### 7. One finish step after each action, and one paint per round of the main loop

- **Today:** About 370 places call `render`, and about 200 functions pass a `RenderBuffer` along for it. Three flags hold paints back (`editor/edit_batch.rs:56`). What to paint gets decided twice (`editor.rs:4410, 12270`). Eight lists name the actions that move, jump, or can be grouped, among them `editor.rs:7528, 20074, 22754`, `editor/edit_batch.rs:63` and `action.rs:964`.
- **In the port:** Actions note what changed: the cursor, some lines, the layout or everything. `finish` runs once after each action. It settles the view, tells plugins, and updates servers and diagnostics. The loop paints once before it waits. `facts` is a `match` over all actions, so one without an entry doesn't compile.
- **Keep:** Painting moves the cursor and the view today (`editor/rendering.rs:1437`), so `finish` has to do that. Long macros show progress and stop on Ctrl-C (`editor/edit_batch.rs:302`).

### 8. Screen rows are remembered per line, and one function walks over them

- **Today:** Eleven loops scroll row by row, for example `editor.rs:6882, 7153, 28440`. Each step lays out the whole window, because the scroll position is part of the cache's key (`editor.rs:1492`). Two functions choose the rows of a line (`editor/display_layout.rs:1021`, `editor.rs:6590`). One struct with 20 fields stands for text, table, image and block rows (`editor/display_layout.rs:373`).
- **In the port:** An enum has the four kinds of rows. One function makes the rows of a line and remembers them until the line or the width changes. One walker moves by a number of rows, or counts them.
- **Keep:** Two different limits for `scrolloff` (`editor.rs:7086, 7874`). Only far jumps center the line. Scrolling inside a long line ignores `breakindent` (`editor.rs:28515`). Drawing looks for blocks before images, and scrolling does it the other way round. Very long lines stop early (`editor/display_layout.rs:1160`).

### 9. All Vim commands run through vimlet

- **Today:** red recognizes the lists of actions that are bound to Vim's keys, and sends them to vimlet (`editor/file_vim/bindings.rs:63`). The same actions from the palette, plugins, lessons or other key bindings run older code (`editor.rs:18920, 19216, 21972, 23081, 26479, 26772`).
- **In the port:** `commands` has the vimlet command for every editing action, wherever it comes from.
- **Watch out:** Both versions may differ in places. `I` in characterwise and linewise Visual mode uses the older code even for its key (`editor.rs:23252`). The older delete fills fewer registers, but no key reaches those in red 0.17.0 (tested). If the check finds a difference, it goes on the list for the user.

### 10. Settings are described once

- **Today:** Their names are in the structs (`config.rs:336`), in two functions (`config.rs:1871`) and in a list of 60 extra ones (`config_override.rs:14`). If the config has certain tables, red copies and decodes the whole config again for every single value (`config.rs:1811, 1940`).
- **In the port:** The `fields` library lists the names from the types. `names` adds the few that no type has. The config gets decoded once.
- **Keep:** The order of the names, because the first of the closest ones becomes the hint. A wrong value only loses that value, and the rest of the config still counts.

### 11. Commands are described once

- **Today:** 86 of the 104 titles in the palette are repeated for key hints (`command_palette.rs:1647`). The names of `:` commands are in two lists, in the palette, and in `handle_command`, a function with 45 comparisons and 40 branches (`editor.rs:15641`).
- **In the port:** `colon` has one row per command, with its short forms, and whether it takes a range, a `!` or arguments. It gives an enum value, and one `match` runs it.
- **Keep:** The order of the checks. `:w` and `:q` in scratch buffers, substitutions, ranges and plain line numbers come first.

### 12. Dialogs are a closed set

- **Today:** The trait `Component` has 34 methods (`ui/mod.rs:130`), and 22 types implement it. About 20 of the methods only ask for one kind of dialog, or reach one.
- **In the port:** `Dialog` is an enum. The editor matches on it instead of asking. Blood writes the code that passes shared calls on (`probes/deriveprobe`). Dialogs get the theme when they're drawn. The one dialog outside `ui/` moves there (`editor/inline_completion.rs:101`).
- **Watch out:** In a method that takes its dialog with `move`, Blood refuses to change a field directly. `let d = move c` first solves it.

### 13. Dialogs share their parts

- **Today:** The text fields are in `ui/picker.rs:3983`, `ui/keyboard_shortcuts.rs:312`, `editor/notifications.rs:859`, `editor/inline_history.rs:949`, `ui/prompt_buffer.rs:546`, `editing/textarea/vim.rs:488` and `ui/completion.rs:448`. The list filter is in `ui/picker.rs:761` and `ui/completion.rs:293`. The scrolling popups are `ui/hover_info.rs:478`, `ui/diagnostic_info.rs:118` and `ui/whats_new.rs:512`.
- **In the port:** `line_field`, `list_filter` and `scroll_text`, with options for what differs. The line breaker joins `text_layout`. An enum names the ways to score a match, instead of a stored closure (`ui/picker.rs:61`).
- **Keep:** Backspace removes a whole emoji in three fields, but only one code point in the other four. Pasted lines get joined, cut after the first, or ignored, depending on the field. The popups only share their scrolling: hover has actions and links, and the release notes have two views. The filter remembers eight earlier searches and uses several threads from 1,024 entries on.

## Syntax, language servers and Markdown

### 14. The visible rows get colored again after every edit

- **Today:** About 830 lines decide whether an edit stayed inside one word, so that old colors can stay (`highlighter.rs:724, 1279, 1747`). YAML gets read from line 1, and so do Python, Fish and Blood up to 512 KB (`editor.rs:6181`). Above 64 KB, the tree isn't kept (`highlighter.rs:1582`), so each key parses up to 512 KB.
- **In the port:** Each window keeps the tree for its part of the file. tree-sitter updates it after an edit, and the query only runs on the visible rows. red's own notes measured up to 304 µs per edit without the shortcuts and 9 to 30 µs with them, and 1.5 ms in a Markdown code block of 96 lines (`docs/performance-optimization-2026-08-21.md`). That fits into 16 ms.
- **Keep:** Which part of the file gets parsed, because that decides the colors at its edges.

### 15. One syntax tree per buffer for text objects, indentation, task lists and exploring

- **Today:** The first text object after an edit parses the whole file (`textobjects.rs:319`). Indentation has its own text and tree (`syntax_indent.rs:62, 350`). It runs for each letter of a line's first word (`editor.rs:18879`), two or three times for Enter (`editor.rs:19342`), and up to 512 times for a paste (`editor.rs:18076`). Task lists (`editor/markdown_lists.rs:13`) and Explore (`editor/explore_ui.rs:167`) parse on their own too.
- **In the port:** `document` holds one tree per buffer with its revision, and updates it from the list of edits (number 1).
- **Keep:** The limits of 2 MB for text objects and 40 ms for an indentation (`syntax_indent.rs:24`). Colors keep their own trees, because they only parse a part of the file.

### 16. One table for requests that wait for a language server

- **Today:** 16 fields of the editor hold them (`editor.rs:2136`), and two other places (`editor/signature_help.rs:23`, `editor/agent_lsp.rs:61`). `handle_lsp_message` compares method names as text (`editor.rs:13883`), and its two branches for errors are nearly the same (`editor.rs:14161, 14238`). Without a server, `gd` stores the id 0, which nobody ever answers (`editor.rs:20265`). Then Ctrl-O waits forever (`editor.rs:22268`). Reloading a server drops its requests, and a save that waits for one never happens (`lsp/manager.rs:1073`, `editor.rs:27224`).
- **In the port:** A map from the id to the server, the deadline, where the request started, and what it's for. One function ends a request, with an answer, an error, a timeout or a lost server. Without a server there's no id, and so no entry. `copilot.rs:333` already works like this.
- **Keep:** The two wordings for errors. One code action can go to several servers.

### 17. Server features stay JSON

- **Today:** Types for the first message (`lsp/capabilities.rs:18`, `lsp/types.rs:705`) and for its answer (`lsp/types.rs:334, 1787`), of which red reads about 30 fields (`lsp/manager.rs:75`). Two features have to be `true` or `false` (`lsp/types.rs:350, 392`), and anything else makes the whole server fail (`lsp/client.rs:1254`).
- **In the port:** The first message is a JSON file with places for the few values that change. The answer stays JSON, and one table says which key belongs to which request.
- **Keep:** Every key of the first message, even the misspelled `severCancelSupport`.

### 18. Diagnostics and servers are updated once per action

- **Today:** Every replacement moves all diagnostics (`editor.rs:26397`), merges the reports again (`editor/diagnostics.rs:120, 220`) and rebuilds the signs of all buffers (`editor.rs:12913`). Three layers remember what a server got last (`editor/lsp_coordinator.rs:19`, `lsp/manager.rs:217`, `lsp/client.rs:684`).
- **In the port:** One record per document has the revision that each server knows. `finish` (number 7) takes the action's edits (number 1) and updates everything once.
- **Keep:** The messages that servers get, including the difference that red sends after an undo. Rust notices unchanged text by its shared pointer (`lsp/client.rs:1600`). In the port the revision tells, because Blood would have to copy and compare the text.

### 19. One parsed document per Markdown file

- **Today:** Each layout request prepares the images (`editor.rs:5503`) before it looks into its cache (`editor.rs:5535`). That copies the whole file (`editor/markdown_images.rs:2635`) and checks every image on disk (`editor/markdown_images.rs:954`). Five modules keep their own results: `editor/markdown_conceal.rs:1035`, `editor/markdown_tables.rs:177`, `editor/markdown_images.rs:548`, `editor/markdown_blocks.rs:524` and `editor/markdown_links.rs:235`.
- **In the port:** `document` parses a file once per revision, and all five read from it. Images get checked once per paint. If they're switched off, nothing gets read or downloaded.
- **Keep:** The modules read Markdown with different options. For example, `~~x~~` isn't struck through in tables. An image that changes on disk shows up with the next paint.

## Plugins

### 20. Each host call is described once

- **Today:** 110 calls are decoded in `plugin/runtime.rs:1105` and 39 in `plugin/runtime.rs:2247`, into the requests in `plugin/host.rs:61`. Some values go from Lua to Husk's type, then to JSON, then to a Rust type (`plugin/runtime.rs:1401`). Other parts of the list are in `plugin/lua/resources.rs:29`, `plugin/lua/fixture.rs:32`, `plugin/lua/mod.rs:660`, `plugin/runtime.rs:4423` and `assets/lua_catalog.rs:48`.
- **In the port:** An enum has one case with typed fields for each call, read straight from Lua. `table` has one row per call: what it owns, whether plugin tests can use it, its permission and its result. A test compares it with red's `host_api.json`.
- **Keep:** Error texts, also those that come from Rust's JSON library. Defaults. The order of errors and effects. A string with a number counts as a number. `InlayHints(nil)` fails, but `InlayHints()` means the whole file.

### 21. One record per plugin

- **Today:** Ten maps in `plugin/registry.rs:70`. What Lua plugins register sits in shared maps and gets filtered by owner (`plugin/runtime.rs:587, 681`). Loading copies all of it, and reloading does so three times (`plugin/runtime.rs:845, 1083`).
- **In the port:** `record` has a plugin's kind, state, commands, listeners, timers and panels. A new version gets built on the side, and replaces the old one only if it loads.
- **Keep:** Listeners run in the order they were added, and a reloaded plugin goes last. If a reload fails, nothing changes. If it works, the teardown of the old version takes effect before anything the new one does. A JSON-RPC plugin can't take a Lua plugin's command (`plugin/registry.rs:1499`), but a Lua plugin can take one from JSON-RPC (`plugin/lua/mod.rs:406`).

### 22. The same code behind Lua and JSON-RPC plugins

- **Today:** For Lua: `editor.rs:10888, 11347, 11712, 21696`. For JSON-RPC: `editor.rs:24451, 24705, 24823, 25137`. The 23 methods of JSON-RPC are listed in four places (`plugin/rpc.rs:28`, `plugin/registry.rs:43, 1131`, `editor.rs:25275`).
- **In the port:** Each operation takes a typed request and returns a typed result. Lua and JSON-RPC only translate.
- **Keep:** An edit from Lua switches to the document, one from JSON-RPC doesn't. Snapshots for JSON-RPC stop at 8 MB and send revisions as strings. Only Lua panels come back with their saved layout. Only JSON-RPC panels end zoom when they close.

### 23. Snapshots for plugins are built when one reads them

- **Today:** Each typed character copies the visible lines and builds JSON for the view, windows and buffers (`editor.rs:5616, 23954`, `plugin/runtime.rs:4212`). Events get built without checking whether anyone listens (`editor.rs:7759`). An action gets formatted with all its data just to find out its name (`editor.rs:7637`).
- **In the port:** red stores plain structs at the same moments as today. Lua's table gets built when a handler asks for it.
- **Keep:** Timers and late answers see the last stored state, not the current one. Each handler gets a table of its own.

### 24. Text panels have one view and one geometry

- **Today:** The scroll position is stored in three ways (`plugin/panel.rs:592`), and about 20 places keep them in step. The session picker swaps the fields one by one (`plugin/panel.rs:609, 1115, 1191`). Seven functions repeat the arithmetic for rows (`plugin/panel.rs:1585, 1598, 4994, 5533, 5639, 5851, 6358`). Drawing leaves a row for shortcuts (`plugin/panel.rs:6431`), but clicks don't (`plugin/panel.rs:5007, 5776, 5879`).
- **In the port:** `view` holds the scroll position, cursor and selection. The session picker swaps the whole view. `geometry` says what each row shows, and both drawing and clicks ask it.

## Agents and sessions

### 25. The same commands and events for Codex and Claude Code

- **Today:** Codex has 15 commands and 20 events of its own (`codex/mod.rs:158`), which get translated (`codex/backend.rs:239`) and unpacked (`codex/mod.rs:971`). Claude Code sends the editor's events directly (`claude/session.rs:105`), but holds a whole Codex client for inline assist (`claude/mod.rs:66`). Tools and approvals exist twice (`codex/mod.rs:790, 2350`, `codex/native.rs:225`, `claude/session.rs:595`, `claude/native.rs:85`).
- **In the port:** Both take the same commands and send the same events. One runner for tools and one keeper of approvals serve both, with texts and limits as data. The editor has a chat provider, and a Codex worker for inline assist and commit messages.
- **Keep:** The error texts. Codex counts every tool result with `ok: false` as failed (`codex/mod.rs:2626`), but Claude Code only refused edits (`agent_tools/presentation.rs:107`). A crash of Codex never ends a Claude Code turn. The rules for events that arrive late or after a stop (`codex/backend.rs:215, 517`).

### 26. One record per inline request, and one location per comment

- **Today:** A request's state is in the saved turn, and in a struct with 14 fields (`editor.rs:1524`) that gets kept in step by hand (`editor/inline_jobs.rs:207`, `editor/agent_events.rs:183`). A comment's place is stored twice, and every edit moves both (`editor.rs:26249`, `editor/inline_history.rs:1579`). If the code changed, that copies and searches up to 4 MB for each comment (`editor/inline_history.rs:1522`).
- **In the port:** The saved turn is the only record. The list of edits (number 1) moves comments once per action, and a search happens at most once, before the next paint.
- **Keep:** Undoing from the popup and from the review dialog differ. The words for each state. Comments from the agent pane need their check of the text.

### 27. One record of the running turn

- **Today:** The provider's worker, its backend, the ledger (`agent_backend/ledger.rs:52`), the manager (`editor/agent_manager.rs:19`) and the pane (`editor/agent_pane.rs:161`) each hold one. Late events get dropped in two places (`agent_backend/ledger.rs:264`, `editor/agent_events.rs:384`). The pane gets JSON and compares strings (`editor/agent_payloads.rs:83`, `editor/agent_pane.rs:683`).
- **In the port:** `turn` is one typed record, and the pane gets typed events. Plugins still get JSON.
- **Keep:** Plugins get the same events in the same order. The eight wordings for a lost agent (`editor/agent_commands.rs`).

### 28. Only what changed gets saved and laid out

- **Today:** Any repaint counts as a change (`editor.rs:28013`), and the spinner repaints every 120 ms (`plugin/panel.rs:1015`). So while an agent works, red copies and rewrites the whole session every five seconds (`editor.rs:27744`), although its docs say that unchanged ones get skipped. Each piece of an answer lays out the whole conversation (`plugin/panel.rs:1509, 1787, 2246`). To check a size limit, the whole inline history gets turned into JSON (`inline_history.rs:456`).
- **In the port:** Each saved part has a revision, and the saver (number 4) only writes parts with a new one. The layout is remembered for each block of a conversation. The size gets counted as it grows.
- **Keep:** One write when quitting, even without a change, because `--resume` shows how old a session is.
- **Old sessions:** Every start creates a folder (`startup.rs:94`), and red's `docs/PROJECT_PLAN.md` still asks what to do with them. Proposal 5 in `PLAN.md` answers that.

### 29. Codex's request chains become plain code

- **Today:** 11 states (`codex/mod.rs:565`), six of them listed again as impossible (`codex/mod.rs:2157`), and an error branch for each (`codex/mod.rs:2202`).
- **In the port:** Each chain, such as listing sessions, is one function that asks and waits, on a short-lived thread. The reader hands over answers by their id.
- **Keep:** What happens with oversized answers and with older versions of Codex. A stop while a turn starts. A lost program gets reported once. `codex/payload_goldens.rs` has the exact messages.
- **Order:** It first gets ported as it is. The rewrite follows once the recordings pass, because this code depends on the order of messages more than any other.

## vimlet

You approved the first two after the pilot, and the third after phase 2. They came from `IDEAS.md`.

### 30. Sentence motions read only the text around the cursor

- **Today:** `(`, `)`, `is` and `as` split the whole text into sentences on every key (`sentence_units` in vimlet's `src/motion/objects.rs:280`, called at 360 and 386). In a 2 MB file, that takes about 17 ms in the port.
- **In the port:** The splitting begins at a blank line before the cursor, where it starts anew anyway, and stops once enough sentences are found. Done: at most 0.06 ms in the same file.
- **Keep:** Every answer. A few places look like a fresh start but aren't: a blank line in the middle of several, one inside a span the cursor can't enter, and one after a line that begins with a lone `\r`.

### 31. Pasted lines always end with a line break

- **Today:** `paste` (`src/engine/put.rs:113`, `src/engine/edits.rs:222`) expects a register of whole lines to end with a line break, but a host can fill one without it. Then lines run together, or the last character gets lost.
- **In the port:** Pasting adds the missing line break, in one place. The register keeps what the host put in. The idea was to add it there, but that would have changed recorded answers, and red compares the register with its own text before each paste (`src/editor/file_vim.rs:268`). Done.
- **Keep:** An empty register, and pasting over a block of text by columns when the register holds a block.

### 32. One rule for where a line ends

- **Today:** red's text buffer also ends a line at a lone `\r`, VT, FF, NEL, U+2028 and U+2029, and vimlet only at `\n`. So `dd` can delete two lines. Inside vimlet, about 20 places check for `\n` or `\r` themselves, with three different rules.
- **In the port:** Only a line feed ends a line, and a `\r` right before it belongs to the ending, as in Neovim. Any other `\r` is text and counts as punctuation. `rope`, `vimlet` and red follow the same rule, and so does [vimlet's pull request 7](https://github.com/codersauce/vimlet/pull/7). Done, except for the parts of red that aren't ported yet.
- **Keep:** Everything about `\n` and `\r\n`. A lone `\r` in pasted text still becomes a line break, because terminals send one for each. You approved the recordings that changed.

## From the comparison after step 3b

You approved these two from `IDEAS.md`. Their line numbers start at red's root folder.

### 33. Scroll margins take at most half the window

- **Today:** With a `scrolloff` of half the window's height or more, the view jumps up and down with every key (`src/editor.rs:7874`). `sidescrolloff` does the same sideways (`src/editor.rs:5860`), and so does a `sidescroll` wider than the space between the margins.
- **In the port:** Both margins are at most `(size - 1) / 2`, as in Vim, and a sideways step ends before the other margin. `tools/recorder/red-margins.patch` makes the same change in the recorder's copy of red, so that random keys can still be compared. Done.
- **Keep:** Everything with smaller margins. No recording changed.

### 34. A search stops at the first match

- **Today:** Each letter of a search finds all matches in the file (`search_match_from_origin` in `src/editor.rs`), although the preview needs only the next one and the highlights only those on the screen.
- **In the port:** The search goes line by line from the cursor and stops at the first match. The highlights only read the visible lines. All matches are still collected if the status line shows their number, or if the pattern can match a line feed. Done: the slowest keys take 0.6 ms instead of 6 ms in a file of 2 MB.
- **Keep:** Every answer, in both directions, with and without wrapping. 120 random texts with 18 patterns give the same as the list of all matches.

## Approved on 2026-12-26

### 35. A snapshot has an unchanged file's text only once

- **Today:** A snapshot has each buffer's text as `contents` and once more as `saved_contents`, even if both are the same. A text of 61 MB makes a snapshot of 124 MB. Rust red does it too.
- **In the port:** `saved_contents` stays out if both texts were compared and are the same, and the buffer counts as unchanged. Every sync, the reading back and all checks stay. Not built yet. It goes into `main` after the beta, when it fits between Flare and the terminals.
- **Keep:** What comes back after a crash, and what counts as saved. Your conditions before it goes in:
  - Restoring after a crash understands the shorter copy, also when it repeats the journal.
  - Rust red can really open it, tried and not only read in the code.
  - Going back to an older version of the port after a crash has a test. A version from before 443a92b2 stops with a message. Once a session had a shorter copy, that stays so until the session ends, also when the file has changes.
  - Another model or session reviews it. The time (175 ms with 60 MB) and the disk space get measured again.
- **The limit:** a snapshot can have 256 MB. Restoring writes a short one in its whole form again, so the text may only stay out if that form also stays below the limit. What's left out counts toward it, and a snapshot that would be too large gets refused as before.
- **More:** the numbers, the risks and the ways that aren't safe are in `IDEAS.md`, under "Write an unchanged file's text only once in a snapshot".

## Small ones

These get fixed along the way, and aren't counted in the estimates.

- Each paint walks over all selected lines, even those off screen (`editor/rendering.rs:3924`).
- After each edit, drawing pairs up all brackets of the file again (`matchit.rs:89`, `editor/rendering.rs:3431`).
- Every key copies the table of key bindings (`editor.rs:17102, 17314`).
- Installed language tools get hashed at every start (`language_tools/store.rs:97`).
- Watching a folder can check up to 50,000 entries on the main thread (`editor.rs:30198`).
- The conversion to UTF-16 positions is written about ten times, for example in `copilot.rs:483` and `lsp/client.rs:893`.
- Row panels and text panels sit in two maps that get searched one after the other (`plugin/panel.rs:3271`).
