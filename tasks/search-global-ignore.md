model: astra
kind: improve
write: red/search/
check: blood test red/search

# Obey every excludesFile that Git obeys

The user decided that a space in the path of Git's `excludesFile` works in the port, as it does in Git. Rust red overlooks such a setting and reads `~/.config/git/ignore` instead. The recording is corrected already.

- Replace `global_ignore` in `red/search/ignore.blood` with a plain call of `walk.resolve_global_ignore`, and remove what only existed for the old behavior.
- `red/search/ignore_tests.blood` tests the old behavior. Change its test: a path with a space works, in the setting and in the home folder.
- Correct the sentence about it in `red/search/README.md`.

Improvements: none.
