# Questions for the next stop

Nothing waits for these. Each has a recommendation, which the work follows until you decide.

1. **May `require` stop working inside a `table.sort` or `string.gsub` function?** In the port it pauses the script while the host fetches the file, and Lua can't pause there. Plugins can only call `require` while they load, and all bundled ones do it at the top of the file. The other way needs a C callback into the editor and a list of modules kept in C. *Recommendation: yes, with a clear error message.*
2. **May I correct two recordings of Lua errors?** My recorder put `runtime error: ` in front of what `red.json.encode` reports, and red doesn't. The new recordings in `pkg/lua/fixtures/modules.jsonl` are right. Correcting `encode a function` and `encode a cycle` in `scripts.jsonl` removes a setting from the library that only exists for them. *Recommendation: yes.*
