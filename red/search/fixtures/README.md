# What Rust red's workspace search finds

`trees.json` is written by hand. Both the recorder and our test create these folders and search them. `tools/recorder/record-crates search` writes `answers.jsonl`, with the code in `tools/recorder/crates/src/search.rs`.

**`trees.json`** has a name, `files` and `queries` for each folder. A few have `root`, the folder inside to search, and `home`, which replaces the usual home folder. `$XDG_CONFIG_HOME` is `.config` in there. A file's content is a text or one of these:

| Content | Makes |
|---|---|
| `{"link": "target"}` | A symbolic link |
| `{"hex": "00ff"}` | These bytes |
| `{"repeat": ["text", 3], "end": "text"}` | A long file |
| `{"closed": "text"}`, `{"closed_folder": true}` | A file or folder that nobody may read. The test has to open the folder again before it deletes it. As root this makes no difference. |
| `{"folder": true}` | An empty folder |

A query is the pattern and its flags: `regex`, `hidden`, `ignored`, `follow`.

**`answers.jsonl`** has what comes out:

- `matches`: `[path, line, detail, spans, spans in the detail]` for each line, sorted by path and line, because several threads search. Spans in the line are bytes, those in the detail are characters.
- `truncated` and `error`. `PLACE` stands for the folder that holds `tree` and `home`.
- `refused` instead, with the message, when a pattern isn't valid.

Each search ran before Rust red's index was ready and again after, with the same result.

**`refusals.jsonl`** has regular expressions, most of them broken, and what Rust red says about each. `null` means that it accepts the pattern. `record_refusals` in the same file holds the list.
