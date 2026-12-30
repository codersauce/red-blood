# Porting red to Blood: research

What we know about porting red and vimlet from Rust to Blood. Everything here was measured or read on 2026-12-22 and 23 in red, vimlet, Blood or the linked articles. Nothing comes from the K1 port or any other repo in `~/code`. The decisions based on it are in `PLAN.md`.

red and Blood both change daily, so recheck a number before a decision depends on it.

| Source | Version used here |
|---|---|
| red | commit `4a7f9f30e`. The plan pins `a9af0d1fe`, seven commits later: v0.17.0 plus one change. "At the pin" marks numbers from there. |
| vimlet | 0.2.1 (tag `v0.2.1`), the version red builds with |
| Blood | 0.0.19 on macOS arm64. The port has moved to 0.0.28 since. |

Sections: Short version, Lessons from other AI ports, red today, vimlet, Blood today, Look-alikes, Libraries to create, Rust dependencies, Probe results, Suggested strategy, Decisions, Not checked yet, Where to read more.

## Short version

1. **Checking is the hard part, not translating.** In other AI ports the code came quickly and the bugs hid where tests were thin. Record what Rust red does, lock those records, then translate.
2. **Pin a red commit.** `main` took 139 commits (+148,283/−54,586 lines) in the first 22 days of December. A port that follows it won't finish.
3. **Start with vimlet.** It has 6,700 lines, no terminal or file access, and 393 test cases that Neovim can judge.
4. **Keep two C libraries at first: Lua 5.5 and tree-sitter.** Both worked from Blood in small tests. That lets red's Lua plugins and language packs load unchanged.
5. **Some libraries have to be written,** above all a text buffer. Blood doesn't take outside pull requests, so they live in this repo as separate packages.
6. **Unsaved work has to survive a crash.** An overflow or an out-of-range index ends a Blood program, in release builds too.

## Lessons from other AI ports

Most figures are self-reported. Bun and the Messages API are Anthropic projects.

| Port | Scale | What to take from it |
|---|---|---|
| [Bun](https://bun.com/blog/bun-in-rust), Zig to Rust | 535k lines of Zig in 11 days, up to 64 agents, about $165k | Wrote a porting guide and a table of lifetimes first, tried 3 files before 1,448, and used 2 reviewers per author. 19 known regressions, mostly code that looks the same in both languages but behaves differently. |
| [GitHub Copilot runtime](https://github.blog/?p=98713), TypeScript to Rust | 832k lines of Rust, 128 PRs, about 14.5 weeks, about $120k plus 3 weeks of one developer | Replaced pieces in place, leaves first, so `main` always shipped. Nearly all missing-feature regressions came from thin end-to-end tests. Regretted every redesign made while translating. |
| [Anthropic Messages API](https://www.anthropic.com/research/migrating-api-to-rust), Python to Rust | Core written in about a week, checking took months | 98% of tests passed while about 25% of production inputs matched. More than 100 assertions had been weakened during the port. |
| [Ladybird LibJS](https://ladybird.org/posts/adopting-rust/), C++ to Rust | 25k lines in about 2 weeks | Ran old and new side by side and required byte-for-byte identical output. |
| [Airbnb tests](https://airbnb.tech/?p=366), Enzyme to React Testing Library | 3.5k files | Retry loops per file: 75% in 4 hours, 97% after 4 more days, the rest by hand. |
| [vinext](https://blog.cloudflare.com/vinext), a Next.js reimplementation | One week, about $1,100 | Researchers found [security holes](https://www.hacktron.ai/blog/hacking-cloudflare-vinext) that its functional tests never covered. |
| [pdfTeX](https://scienceunderway.com/articles/claude-rewrites-pdftex-in-rust-with-cleaner-code-that-runs-1-7-times-slower), to Rust | Written entirely by agents (we read a summary, not the paper) | Cleaner code, but 1.7 times slower. |

What went wrong along the way:

- Agents sharing a worktree overwrote each other's work with `git stash` and `git reset` (Bun).
- Asking for "make it compile" produced stubs (Bun).
- [Bun 1.4.1](https://bun.com/blog/bun-v1.4.1) lists at least 15 fixes for regressions in 1.4.0.
- Zig's creator [asks](https://andrewkelley.me/post/my-thoughts-bun-rust-rewrite.html) why a test suite that missed bugs in the old code should be trusted to catch them in the new code.

The sources disagree on whether to port all at once or piece by piece. GitHub worked in place to keep shipping. Bun's author says that creates throwaway glue. Anthropic gave up on piece by piece because crossing between the two languages cost too much.

Older rewrites worth knowing: [Netscape](https://joelonsoftware.com/2000/04/06/things-you-should-never-do-part-i) as the warning, and [Dropbox sync](https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine), [fish](https://lwn.net/Articles/1009311/) and [TypeScript in Go](https://devblogs.microsoft.com/typescript/announcing-typescript-native-previews/) as better models.

## red today

### Size

`src/` has 343k lines of Rust, 210k of them production code. With `crates/`, production code comes to about 271k lines. The split by area is approximate:

| Area | Production lines |
|---|---|
| Text core | 11,700 |
| Terminal, rendering, UI | 23,900 |
| Editor core | 35,700 |
| Pickers, search, files | 10,000 |
| Syntax, file types | 13,900 |
| Language servers | 18,800 |
| Plugins | 34,900 |
| Markdown, images | 10,100 |
| Sessions, detach | 4,600 |
| Agents | 32,200 |
| Helix mode | 11,100 |
| Config, updates, onboarding, notifications | 13,300 |
| Revide (desktop app) | 11,500 |
| Husk (older plugin language) | 39,200 |

Without Revide and Husk that's about 220k lines. `src/editor.rs` alone has 51k lines, 31k of them production code. `Editor` has 213 fields and `Action` has 446 variants (447 at the pin).

### Rules the port has to keep

These come from red's own docs:

- The editor is the only writer. Background services send typed results and the editor applies them.
- Every production edit goes through `Editor::replace_range`, inside an undo transaction.
- Input events, semantic changes and recorded edits are three separate replay records.
- Positions use five units: UTF-8 bytes, Unicode scalars, graphemes, display columns, and UTF-16 for language servers.
- Windows own the cursor and viewport. Buffers own the text, identity, revision and branching undo.
- An agent editing a file must not lose the user's place or unsaved work.
- Published contracts: plugin host API 0.24.0 (since v0.17.0), detach protocol 5, session schema 2.

### Rust patterns to translate

Production code in `src/` and `crates/`, counted by a script that skips test code. The Blood column is a starting point for the porting guide.

| Pattern | Count | In Blood |
|---|---|---|
| `async fn` / `.await` | 837 / 2,370 | There is no async. Only about 360 awaits wait on I/O, a channel, a timer or a process. The rest call other async functions and can become plain calls around one event loop. |
| `tokio::select!` | 12 | `std.sys.Poll` on file descriptors, plus a `std.sys.Waker` for workers with a result. `std.sync.wait_any` works too, but checks again every 1 ms when it mixes descriptors with channels. |
| Thread and task spawns | 81 | `fork` inside `scope`, with channels. Workers may only wait in Blood's own calls, as "Probe results" explains. |
| `serde_json::Value`, `json!` | 1,297 | `std.json.Value` |
| `Serialize`/`Deserialize` derives | 581 | `@derive(std.Json)`, or `toml` for config |
| `Arc<` | 314 | One owner where possible. `std.sync.Shared` must be released explicitly. |
| `Mutex`, `RwLock` | 56 | Often unnecessary once one event loop owns the state |
| `dyn Trait` | 81 | There are no trait objects. Use enums, generics or services. |
| Changing an enum's contents in place, as in `if let Some(x) = &mut y` | about 640, at the pin | `match` can't do that. Take the value out, change it and put it back. Nothing gets copied. |
| Stored `Box<dyn Fn>` | 5 | Closures can't be stored. Use an enum of actions. |
| Rope snapshots, `contents_snapshot()` | 83, in 27 files. The code we port has 59, in 20 files. | Borrow the buffer where it's only read. Eight places keep a snapshot and need a copy. |
| `wrapping_`, `saturating_`, `checked_` calls | 2,120 | Keep the meaning of each one |
| `catch_unwind` | 4. Only the file picker's two are in code we port. | A trap can't be caught inside a program. Isolate that work in another process, or prevent the trap. |
| `unsafe` | 81, in 23 files | C functions declared as services |
| `include_str!`, `include_bytes!` | 176 | No equivalent found. See "Libraries to create". |

### Tests and data to reuse

- About 4,900 test functions: 4,090 in `src/` and `crates/`, 834 in `tests/`.
- Integration tests drive the editor through `tests/common/editor_harness.rs`: `execute_event` (about 220 calls), `execute_action` (about 1,290 calls), `buffer_contents` and `cursor_position`. A recorder could save the starting text, config, each input and the state after it as JSON, for the Blood port to replay. `Action` can already be written as JSON, and so can crossterm's `Event` once its `serde` feature is on. At the pin, 709 of the 802 integration tests send an editor keys or actions, and so do 307 tests inside `src/`. They reach it through `execute`, `process_editor_event` and `handle_event_with_runtime` in `src/editor.rs`, so the recorder belongs there and not in the harness.
- The 13 bundled Lua plugins (15,500 lines), 134 theme files, the tree-sitter queries and the default config (766 lines, about 200 key bindings) are data. They should load unchanged, which makes them tests too.
- `src/plugin/host_api.json` lists the whole plugin API: 149 calls, 50 events and 59 Lua helpers. It can serve as a checklist or generate code.
- `tests/fixtures/rpc_v1_envelopes.jsonl` and the JSON files in `src/fixtures/` don't depend on Rust.

### Speed limits

From `docs/performance.md`, measured against a baseline on the same machine:

- Key press to render, and moving through a large file: p95 under 16 ms, and no more than 20% slower.
- Typing, incremental search and pickers: p95 under 16 ms.
- Bundled Lua callbacks: p95 under 4 ms.
- Startup: no more than 25% slower.
- Terminal output for 200 scroll keys: no more than 25% larger.

Several scripts in `scripts/` take a binary, so they can time both editors: `keyboard_scroll_bench.py`, `interaction_bench.py`, `edit_replay_bench.py`, `workspace_scroll_bench.py`, `git_workspace_bench.py`, `quit_bench.py`. `detach_bench.py` and `scroll_bench.py` always run `target/release/red`. Most of them read the timings that red writes when `RED_PERF` is set, so the port has to write the same ones. `test_keyboard_protocol.py` checks the real key reader in a terminal.

### Plugins, languages, crashes, releases

- **Lua:** plugins run on Lua 5.5 through `mlua`. Handlers are coroutines that yield requests to the editor, so only 4 places in the code register Rust functions with Lua. Limits: 64 MiB of memory and 2,000,000 instructions per turn, checked every 500.
- **Language packs:** native libraries that export `tree_sitter_NAME`, loaded in `src/highlighter.rs` once the user approves the path and digest. 12 of the 13 bundled grammars have a scanner written in C (JSON is the exception). The pin adds a 14th grammar, for Blood.
- **Crashes:** a panic restores the terminal and exits (`src/main.rs`). Recovery uses snapshots written every 5 seconds, with unsaved text and undo history.
- **Releases:** macOS arm64 and x86-64, Linux x86-64 (glibc), Windows x86-64.

## vimlet

- 6,688 lines at 0.2.1, with 46 tests. `unsafe` is forbidden.
- It never touches a terminal or a file. `Session::handle` takes a key and returns operations for the host, and `Session::resume` takes the host's result. The host supplies text through the `TextSource` trait and character widths through `Geometry`. Positions are UTF-8 byte offsets.
- `tests/conformance.json` has 393 cases: starting text, cursor and keys, without expected results. `scripts/conformance.py` runs each case in Neovim and in vimlet's `trace` example, then compares text, cursor, mode and register. A Blood build of `trace` that reads and writes the same JSON lines can take vimlet's place.
- The script insists on Neovim 0.12.1, and this Mac has 0.12.2. Pass the right one with `--nvim`. `--record` prints Neovim's results, which could be saved as locked fixtures.
- `tests/command_line.json` has 14 more cases, for the command line. They include Neovim's answers.
- `~/code/vimlet` is one commit past `v0.2.1`, so read the tag.

## Blood today

### Status and risks

- 0.0.19 is the first public release, published 2026-12-22 and described as early pre-alpha. MIT license. 348 open issues, 11 of which mention miscompilation. Compatibility will break before 1.0.
- **No outside pull requests.** Bugs go to the issue tracker. Our libraries go in our own Git repos, added with `blood pkg add github:owner/repo@tag`. There's no central registry.
- **Cryptography and TLS are unaudited** and marked not for production. Blood's own updater downloads with `curl` or `gh`.
- **Platforms:** macOS 15+ on arm64, Linux x86-64 with AVX2 and glibc 2.27+, Linux arm64. Windows is experimental. On Linux arm64, everything we tried worked. Building for Intel Macs failed even for an empty program, and building for Linux on a Mac failed at linking. The Linux x86-64 version crashes under Apple's emulation (#955). red ships for Windows and Intel Macs today.
- **Language:** no garbage collector, one owner per value, no async, no trait objects, and closures can't be stored. Functions declare the services they use (`needs`) and how they fail (`fails`). Packages declare what they may access.
- **Checking is fast:** 101k lines of packages took 1 second from scratch and 0.03 seconds cached. A release build took 1.3 seconds.

### Learned while testing

- One test that names a missing function breaks `blood test`, `check` and `lint` for its whole package. Write the signatures first.
- `dbg` prints in tests and debug builds. Release builds leave it out.
- In a program, the linter flags tested code that nothing calls yet. In a library it doesn't.
- `blood lint` on a whole project also reports findings in dependencies. `blood lint FILE` doesn't.
- Packages work offline from a copied cache, if `BLOOD_PKG_CACHE` names it and it includes the `.ws-*`, `.git-*` and `.tag-*` files. Making a lock file also needs Blood's Git mirror, so that only works with a network. A workspace has one `package.lock`, at its root.
- An external package that needs capabilities or C code has to be allowed on every dependency line that leads to it, also between our own packages. `diff`, `walk`, `watch`, `pty` and `vt` need that. `image`, `jsonrpc`, `regex`, `semver`, `tar`, `toml` and `zip` don't.
- The Codex jail runs macOS on arm64 with 18 cores and 128 GiB of memory, which others use too, and 1.2 TB of free disk. It has Blood 0.0.20, Apple Clang 21, Python 3.9, Git, ripgrep and Cargo, but no Neovim, no network and so no crates. Pseudo-terminals, child programs and Unix sockets work. `ps` is forbidden. Only 6.4 GiB of its disk were free on 2026-12-23.
- When a program traps, `std.os.ExitCleanup` still prints a text that was registered before. A normal exit can register a different one.

### Already covered

- **Standard library:** JSON with a dynamic value type, graphemes and display widths, UTF-16 conversion, gzip and zstd, SHA-256, Base64, UUIDs, atomic file writes, file locks, signals, child processes with pipes (`std.sys.spawn_io`), waiting on several sources (`std.sys.Poll`), and command-line options with shell completions (`cli`).
- **Packages:** `toml` (edits keep comments), `regex`, `diff`, `watch`, `walk`, `git` (read-only), `jsonrpc`, `pty`, `vt` (a terminal emulator, useful for tests), `image`, `semver`, `tar`, `zip`, `http`.

### Exists, but doesn't fit as is

- **`terminal`:** turns on more Kitty keyboard modes than red does, lacks xterm's `modifyOtherKeys`, drops pastes over 1 MiB, and stops at 1024×512 cells.
- **Character widths:** 1,424 characters differed from `unicode-width` 0.2.1, mostly newly assigned ones, but also the soft hyphen. Not counted again for 0.2.3.
- **Graphemes:** the same as in `unicode-segmentation` 1.13.3 for every assigned character. In 200,000 random mixtures there was one difference: Blood joins a virama to the next consonant even without a consonant before it. The rules of Unicode 18 say the same, and with 1.14.0, which red 881ac1915 uses, 150,000 random mixtures agree without a difference.
- **Automatic JSON for enums:** writes `{"EnterMode":{"0":"Insert"}}` where red's configs have `{"EnterMode":"Insert"}`. A type can write its own JSON instead.
- **`tree_sitter`:** incremental, and checked against the C library on 4 grammars. But it recovers from syntax errors differently, can't parse several separate ranges, includes only JavaScript's scanner, and reads its own table format instead of red's language packs.
- **`md`:** gives source positions for blocks but not for inline text. Four red files need them (`src/editor/markdown_conceal.rs`, `_math.rs`, `_mermaid.rs`, `_tables.rs`).
- **`mermaid`:** flowcharts only, drawn as SVG. red uses `mmdflux`, 148k lines of Rust with one caller, to draw several diagram types as text.
- **`fuzzy`:** follows fzf's rules, while red ranks with Skim's. Picker results would come out in a different order.
- **`ui.doc`:** a flat string with linear undo. red needs a large-file buffer and branching undo.
- **`jsonrpc`:** leaves `Content-Length` framing, which language servers use, to the caller.
- **Clipboard:** text needs a GUI window, or OSC 52 through `terminal`.

## Look-alikes

These compile, then behave differently from the Rust they resemble. Start the porting guide from this list.

- **Overflow:** Rust release builds wrap silently, and red doesn't change that. Blood traps in release builds too, so a harmless wrap becomes a crash. Use `wrapping_add` or `@overflow(wrap)` where Rust relied on wrapping.
- **Regex alternatives:** `a|ab` on `ab` matches `a` in Rust. Blood's default search takes the longest match, `ab`. Its ordered search (`regex.pike`) follows Rust's rule.
- **Cloning text:** cloning a Ropey rope is nearly free because clones share memory. Blood's `.clone()` copies everything.
- **Argument order:** in `f(p, g(mut p))`, `f` can receive `p` after `g` has changed it. This is a known issue, still there in 0.0.22, so copy `p` first.
- **Program arguments:** `std.os.args()[0]` is the first argument. In Rust, the first item is the program name.
- **Clean-up on a crash:** Rust runs `Drop` during a panic. Blood skips `defer` when it traps.
- **Maps:** `Map` isn't protected against crafted keys, unlike Rust's `HashMap`. Use `std.SecureMap` for untrusted input. `Map` also keeps insertion order until something is removed, which can hide an ordering bug.
- **Private helpers:** in Rust, each module has its own. In Blood, all files of a package share them, so two files can't use the same name.
- **Matching:** `match` gives you a copy or a read-only view of what's inside an enum, never something you can change in place.

## Libraries to create

| Library | Why red needs it | Suggested start |
|---|---|---|
| Text buffer | Everything rests on it | Write it in Blood. It needs line lookup, conversion between position units, and reading in chunks for tree-sitter. Snapshots can be plain copies: 2 MB takes 0.08 ms, 10 MB 0.36 ms and 50 MB 1.1 ms. |
| Terminal input and output | `terminal` doesn't fit | Port the key parser from red's modified crossterm (906 lines, 34 tests) |
| Markdown parser | `md` has no positions for inline text | Port `pulldown-cmark`, about 7,000 lines |
| Lua 5.5 host | Plugins | Bind C Lua. Tested in `probes/luaprobe`. |
| tree-sitter binding and pack loader | Highlighting, indentation, text objects | Bind the C runtime and load packs through a small shim. Tested in `probes/tsprobe`. |
| Text clipboard | Copy and paste without a window | System calls or helper programs per platform, plus OSC 52 |
| Trash | Deleting from the file tree | Small binding per platform |
| Signature check | Verifying updates | Monocypher, a C library that [Cure53 audited](https://monocypher.org/quality-assurance/audit) in 2020. `std.crypto` has the pieces (Ed25519, BLAKE2b), but unaudited. |
| Unicode tables | Identifiers, line breaks and widths | Generate from the Rust crates, so both versions agree |
| Skim ranking | Pickers | Port the scoring from the `fuzzy-matcher` crate |
| File embedding | Themes, plugins and queries inside the binary | Generate a C file with the data, since packages can link C |
| Line breaking | Wrapped lines, popups and reformatting text | Port the parts of `textwrap` that red uses, about 960 lines |
| Small helpers | JSON with comments, HTML escaping | Write as needed |

red already has its own code for three other gaps, so those are ports: the language server client (`src/lsp/`), terminal images (kitty, sixel, iTerm2) and VS Code theme import (`src/theme/vscode.rs`).

## Rust dependencies

red's main crate has 80 direct dependencies, some of them its own crates.

| Rust | In Blood |
|---|---|
| serde, serde_json | `std.json` |
| toml, toml_edit | `toml` |
| regex | `regex`, with its ordered search. 34 of 35 patterns gave the same result as in Rust. The exception is `(?-u:\xFF)`, which Rust refuses. |
| crossterm (modified copy in `vendor/`) | Our own port of its key parser |
| tokio, futures, async-trait, async-recursion, rayon | `std.sys.Poll` and `Waker`, `fork`, `scope`, channels |
| chrono, uuid, semver, sha2, base64 | `std.time`, `std.Uuid`, `semver`, `std.crypto`, `std.enc` |
| flate2, ruzstd, tar, zip | `std.compress`, `tar`, `zip` |
| similar, notify, ignore, image | `diff`, `watch`, `walk`, `image` |
| clap, clap_complete | `cli`, in the standard library |
| unicode-segmentation, unicode-width | `std.text` for graphemes, our own table for widths |
| nix, libc, windows-sys, core-foundation, cap-std, same-file, path-absolutize, self-replace | `std.sys`, `std.os`, `std.path`, and C calls for the rest |
| anyhow, thiserror | `fails { ... }` |
| bon, lazy_static, once_cell, tempfile | Not needed, or a few lines |
| reqwest | `curl` or an audited C library |
| ropey | New text buffer |
| mlua | C Lua 5.5 |
| tree-sitter, 14 grammars, libloading | C runtime and pack loader |
| pulldown-cmark | Port it |
| mmdflux | Leave out at first |
| grep-searcher, grep-regex, grep-matcher, fff-search | A line scanner of our own on `regex`, and a small filter that skips files without a match. red uses `fff-search` only for that filter, so it can't change results. |
| fuzzy-matcher, arboard, trash, minisign-verify, unicode-ident, unicode-linebreak, include_dir, textwrap, html-escape, json_comments | See "Libraries to create" |

## Probe results

`sh probes/run.sh` rebuilds and runs all six on macOS arm64. It uses crates that building red has already downloaded.

`probes/redproblems/run.py` is different: it shows eight problems in Rust red that the port should not copy. `PLAN.md` lists them.

| Question | Result |
|---|---|
| Can Blood host Lua 5.5? | Yes. Requests reach Blood as data, and a Lua error and an endless loop both come back as ordinary results. A round trip takes 50 to 95 ns. |
| Can Blood load red's language packs with C tree-sitter? | Yes. It parsed the 2 MB `src/editor.rs` in 92 to 179 ms, and again after an edit in 0.2 to 0.5 ms. |
| What survives a trap? | A Blood program exits with status 101. Built as a C library, the trap comes back to the C caller as a code and message, and later calls still work. |
| Can code be generated from our own types? | Yes. A package can define its own `@derive`. The probe lists every setting of nested structs, with its doc comment. The standard `derive_dispatch` lets an enum forward each call to the value it holds, which replaces trait objects. |
| Can one thread look after several child programs? | Yes, on macOS and Linux arm64 (`probes/childprobe`). It passed 8 MB through one program in 3 ms while another never read its input. It noticed within 6 ms that a third had ended, although that one left a program running. Stopping a process group left nothing behind. `std.sys.spawn_io` can't do this, because it hides its pipes. So the probe starts programs with `posix_spawnp`, and waits for their end with kqueue or `pidfd_open`. |
| How many workers can wait at once? | 285, on macOS and Linux arm64, even with one thread in Blood's pool (`probes/poolprobe`). That's true for `std.sys.Poll` and `Clock.sleep`. A worker that waits in a direct C call keeps its thread, and there are only as many as cores. With two cores, two such workers stop all others. |

More checks from 2026-12-23. Their code isn't saved here.

| Question | Result |
|---|---|
| Can one main loop wait for keys and workers? | Yes. 200 keys and 200 results arrived, a result woke the loop in 14 µs, and it used no measurable CPU during 6 idle seconds. |
| What does a journal cost? | 2 µs per edit, and 4.1 ms to force it to disk |
| What does a crash look like? | The terminal is back to normal, every journaled key is still there, and our own message shows on the normal screen |
| Does it work on Linux arm64? | Yes, in a Debian container: tests, Lua (51 ns per round trip), tree-sitter (92 ms, then 0.17 ms after an edit) and traps |
| Can `Editor` be split into parts? | Yes. A function can change one part while it reads others. Child packages, nested folders and methods spread over files work too. |
| Do the Blood packages we need work together? | Yes. Their cache takes 16 MB. |

Two limits of `derive_dispatch`: a method that changes its value has to take it and return it (`fn on_key(move c: Self, ...) -> Self from {}`), unless the type is `Copy`. And inside such a method, move the value into a local before you change a list in it, or the compiler refuses it with `view_escapes`.

Calling C, as learned from the probes:

- Declare C functions as `extern service Name { fn f(...) = "c_symbol" }` and call them inside `provide { Name } { ... }`. They can't go in `main`'s `needs`.
- List the symbols in `ffi.symbols` in `package.blood`. Adding a package that uses C needs `--allow-ffi`.
- A `str` can be passed directly where C takes bytes.
- Passing a Blood function to C as a callback was refused, and we didn't solve it. Having Lua yield to Blood avoids the need.

## Suggested strategy

**In one sentence:** build a small working editor first, porting the modules it needs from the bottom up, then add the rest feature by feature, and accept each piece only when it matches recordings of Rust red.

- **Module by module for the foundation:** the missing libraries, the text buffer, vimlet and the terminal. They have clear edges, so they can be checked alone and worked on in parallel.
- **Feature by feature for the editor**, starting with open, move, edit and save. `src/editor.rs` has 51k lines and most features run through it, so it can't be ported as one module.
- **Function by function only as the size of a worker's task.** As the strategy, it would need Rust and Blood in one program, sharing an `Editor` with 213 fields.

The rest of our conclusions:

- Build a separate Blood program. Rust red keeps shipping, and stays the reference until the port passes the same checks.
- Before porting an area, record Rust red's behavior there as fixtures both versions can run. Lock them, so changing one needs approval.
- Check small libraries by linking the Blood build into a Rust test and comparing both on the same inputs. This is for development only.
- Leave out Husk for good, and Helix mode, Revide and `mmdflux` at first.
- Give every phase an exit check, a speed limit and a point where stopping still leaves something useful.

`PLAN.md` has the order of work, and how unsaved work is protected.

## Decisions

The answers from 2026-12-23 are in `PLAN.md`.

## Not checked yet

- Linux x86-64 and Windows. Nothing was run on either.
- Key handling in real terminals, compared with Rust red.
- The speed of a text buffer written in Blood.
- These red docs: `docs/PLUGIN_API.md`, `docs/RPC_PLUGIN_PROTOCOL.md`, `docs/DESIGN.md`, `docs/RELEASING.md`.

## Where to read more

- **red's architecture:** `almanac/architecture/system-map.md` first, then the folders beside it (`editor/`, `plugins/`, `lsp/`, `agent/`, `sessions/`).
- **red's rules:** `docs/EDIT_PIPELINE.md`, `docs/unicode-handling.md`, `docs/performance.md`, `docs/PLUGIN_SYSTEM.md`, `docs/adr/`.
- **Blood:** `blood guide` and `blood guide TOPIC`. Exact signatures are in `~/.blood/default/share/skill/std.sig` and `pkg.sig`. `blood` isn't on `PATH`: run `export PATH="$HOME/.blood/bin:$PATH"`.
- **Blood packages:** each has a README under `pkg/` at github.com/anomalyco/blood. Read it at the tag you use.
