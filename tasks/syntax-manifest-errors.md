model: astra
effort: high
kind: translate
write: red/plugin/package/manifest.blood
write: red/plugin/package/manifest_errors.blood
write: red/plugin/package/manifest_errors_tests.blood
check: blood check && blood lint red/plugin && tools/limited --gb 4 --seconds 300 -- blood test red/plugin red/cli

# Say where a plugin manifest is wrong, in Rust's words

`PluginPackageManifest.from_toml` in `red/plugin/package/manifest.blood` refuses the same manifests as Rust red, but its message only holds the last line. Rust's `toml` crate adds the line, the column and the marked text:

```
TOML parse error at line 13, column 2
   |
13 | [extra]
   |  ^^^^^
unknown field `extra`, expected one of `schema_version`, `plugin`, ...
```

Make the port's message the same. The Rust is `PluginPackageManifest::parse` in `rust/red/src/plugin/package.rs` and the types it decodes, including `LanguageConfig` in `rust/red/src/config.rs`. No improvement belongs to this task.

- `red/fixtures/plugins.json` holds what Rust red prints for 21 manifests, under "broken manifests". `red/cli/plugins_tests.blood` compares them. The two tests "broken manifests" and "a package from start to end" fail now and pass at the end.
- `toml.parse_cst_bytes_with` returns the place of every key, header and value. Use it only after decoding failed, so that a good manifest costs nothing more.
- What gets marked depends on the kind of error: the key of an unknown field, the value of a wrong type, the table's header for a missing field, and the whole first line where the root lacks one. An unknown field in a flattened struct marks the table and lists no fields. Look at the recordings, and derive the general rule from them instead of a case for each.
- Columns count characters, and the margin is as wide as the line number. `red/config/toml_errors.blood` draws the same frame for syntax errors, but it's private there and `red/config` isn't yours to change. Say in your reply how both could share one function.
- When a file has several errors, Rust reports the first one it meets while decoding. Keep that order: it's the file's order, and missing fields come after the table was read.
- Messages of the syntax errors come from the `toml` package, whose words may differ from the Rust crate's. Translate those that the recordings show. List in your reply the kinds of messages you know to differ and couldn't check. Never compare less.

`manifest_errors_tests.blood` gets a few small tests for the rules that the recordings don't reach, such as nested tables, dotted keys, inline tables, arrays of the wrong type and a file with Windows line ends. Mark in the reply which expected values you derived from the crate's source in `~/.cargo` or from its docs, and which are a guess.

**Rules**

- Follow `PORTING.md`. The code reads as well as `vimlet/`: short functions, names that say what they hold, comments only for what the code can't show. Files stay under 500 lines.
- Never change a recording, never leave one out and never loosen a comparison. If one seems wrong, stop there and say why.
- Port what looks like a bug as it is, and name it in your reply: file, line and shortest input.

Reply with what a reviewer should look at first, what you could not test, and what callers have to know.
