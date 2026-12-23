model: astra
effort: high
kind: translate
write: red/system/clipboard.blood
write: red/system/clipboard/transport.blood
write: red/system/framing.blood
write: red/system/logger.blood
write: red/system/perf.blood
write: red/system/private_storage.blood
write: red/system/publication.blood
write: red/system/utils.blood
write: red/system/workspace_access.blood
write: red/system/logger_tests.blood
write: red/system/private_storage_tests.blood
write: red/system/workspace_access_tests.blood
check: blood check && blood lint red/system && blood test red/system -k red.system.clipboard -k red.system.framing -k red.system.logger -k red.system.perf -k red.system.utils -k red.system.workspace_access

# Port the rest of red's system layer

Replace every `todo.port` in the files above with the code of the Rust lines it names, in `rust/red/src`. The signatures are finished, and so are the tests that exist. Don't change those. If one seems wrong, stop there and say why.

- **Another job writes `red.system.save` and `red.system.file_io` at the same time.** Call them as they are declared. `publication` and `private_storage` can only be tested once both are merged, so check them against the Rust with extra care, line by line: the order of steps, what gets rolled back, and what happens on every early return.
- **Three files have no tests yet:** `logger`, `private_storage` and `workspace_access`. The Rust has none either. Write a few for what's easy to get wrong: the format of a log line, a level that's too low, a lock held twice, a folder with the wrong permissions, a link in the middle of a path, `..`, `.git` in any spelling, and a file over the limit. Take expected values from the Rust code or its comments, and say which lines they come from.
- Keep the Rust's names, order and error texts. `perf` and `logger` cost next to nothing when they're off.
- No improvements belong to this task. Port what looks like a bug as it is, and name it in your reply with file, line and shortest input.
- If a signature turns out clumsy or wrong, use it if you can, and say in your reply what you'd change. A private helper may be added or dropped.
- Code should read as well as `vimlet/motion/objects.blood`. Files stay under 500 lines.
