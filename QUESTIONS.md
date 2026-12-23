# Questions for the next stop

Nothing waits for these. Each has a recommendation, which the work follows until you decide.

1. **May `require` stop working inside a `table.sort` or `string.gsub` function?** In the port it pauses the script while the host fetches the file, and Lua can't pause there. Plugins can only call `require` while they load, and all bundled ones do it at the top of the file. The other way needs a C callback into the editor and a list of modules kept in C. *Recommendation: yes, with a clear error message.*
2. **May I correct two recordings of Lua errors?** My recorder put `runtime error: ` in front of what `red.json.encode` reports, and red doesn't. The new recordings in `pkg/lua/fixtures/modules.jsonl` are right. Correcting `encode a function` and `encode a cycle` in `scripts.jsonl` removes a setting from the library that only exists for them. *Recommendation: yes.*
3. **May the port search the workspace without an index?** It finds the same. The port is finished and measured, in turns with Rust on a busy Mac:

   | Median time | red's source, port | Rust with index | 7,800 files with 60 MB, port | Rust with index |
   |---|---|---|---|---|
   | A rare word | 13 to 15 ms | 11 to 15 ms | 98 to 152 ms | 39 to 46 ms |
   | A word that's nowhere | 14 to 17 ms | 11 to 13 ms | 108 to 153 ms | 49 to 53 ms |
   | A regex | 14 to 18 ms | 16 to 18 ms | 125 to 157 ms | 109 to 236 ms |
   | A frequent word | 1.5 to 2.1 ms | 2.3 to 2.4 ms | 11 to 13 ms | 2.3 to 3.2 ms |

   Rust's first search in a folder has no index yet, and took 102 to 239 ms for the first three in the large one. Leaving the index out saves half of that part's code and a library we'd have to write. An index can still be added. See `IDEAS.md`. *Recommendation: yes, and add it only if searching feels slow.*
4. **May the port obey an `excludesFile` whose path has a space in it?** Git does, and Blood's `walk` does. Rust red overlooks the setting and uses `~/.config/git/ignore`. For now the port does the same, with a small function that only exists for that. *Recommendation: yes, and correct that one recording.*
5. **Is it fine that I corrected a test of my own?** In `pkg/cmark/scan_links_tests.blood` I had expected 9 where the Rust says 2. I ran the Rust to be sure, and changed the line in a commit of its own (`Correct a wrong expectation`). No recording changed. *Recommendation: yes.*
6. **May I create a public GitHub repo for the checks on Linux x86-64?** Phase 2 can't end without such a machine. Everything already passes on Linux arm64, in a container on this Mac. `tools/linux/workflow.yml` is ready.

   *Recommendation:* a new public repo `fcoury/red-blood-libs`, filled with **one fresh commit** instead of our history, holding only what the checks need: `pkg`, `vimlet`, `red`, `third_party`, `tools/linux`, `tools/limited`, `tools/check-tty` and the workspace files. I'd ask before every later push, too. The private repo stays as it is.

   What the full repo and its history would show, and what the fresh commit does about it:

   | What | In the fresh commit |
   |---|---|
   | Your Gmail address, as the author of every commit | GitHub's noreply address instead |
   | `tools/codex_job` with the names of the models, and the paths `~/code/red` and `~/code/vimlet` | Left out |
   | The `port-red` skill, `PLAN.md` and `RESEARCH.md`, which name `red-k1`, `blood-is-red` and the private repo | Left out |
   | `BUGS.md`, with ways to hang or crash the red that people use | Left out |
   | `tasks/`, `IDEAS.md`, `QUESTIONS.md`, `probes/` and the recorder | Left out |
   | Your name in red's licence | Stays, because it has to |
   | Copied code: 12 crates, 4 grammars, Blood's packages, Lua, tree-sitter | Stays, each with its licence |
   | A licence for our own code, which is missing today | MIT, like red and vimlet |

   `gitleaks` finds no credentials in any commit.
