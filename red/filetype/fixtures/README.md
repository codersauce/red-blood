# What Rust red's file type detection finds

`tools/recorder/record-crates filetypes` writes the recordings. The code is in `tools/recorder/crates/src/filetype.rs`. `setups.json` is written by hand, and read by the recorder and our test.

**`filetypes.jsonl`** has the 3,352 cases from red's own tests, those with a text once for each kind of input, and 4,000 random ones. A field that isn't there has its usual value.

| Field | Usual value | Holds |
|---|---|---|
| `path`, `text` | `""` for the text | The document |
| `input` | `local` | How much detection may look at: `local`, `name`, `prefix`, `complete`, `foreground` or `background` |
| `setup` | `plain` | The user's settings, by their name in `setups.json` |
| `preferences` | none | Replace those of the setup |
| `term` | `""` | `$TERM` |
| `facts` | all false | What the files around the document say: `exists`, `executable`, `autoconf`, `udev`, and `hare` with the depth of the nearest Hare source file |
| `filetype`, `origin`, `dialect`, `syntax`, `fallback`, `pending` | `null`, `unknown`, `none`, `null`, `false`, `false` | What Rust red finds |

The current folder is `/example`, the home folder `/example/home`, `$XDG_CONFIG_HOME` is `/example/xdg`, `$GNUPGHOME` is `/example/gnupg` and the shell is `sh`.

red's callbacks are Lua. Here they have names: `yes` accepts, `no` declines, `last capture` answers with the last captured text, and `first word` with the first word of the contents.

**`interpreters.jsonl`** has `[line, interpreter, interpreter without its version]` for 3,000 random first lines.

**`tables.jsonl`** has every row of red's tables, in their order. `filetype_tables.rs` writes it.

**`needs_no_handler.txt`** has one character for each line of `filetypes.jsonl`: `.` if Rust got there without calling `handle` or `contents`, and `#` otherwise. It lets us check the detector before those are ported, and goes away afterwards.

The cases from red's tests come from Neovim 0.12.6. Its licence is in `licenses/neovim.txt` of red.
