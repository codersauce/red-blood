model: astra
effort: low
kind: question

# Check that Blood's packages work without a network

Packages such as `regex` and `toml` should work here without a network, from `~/.cache/blood/pkgs` and the `package.lock` in the project's root.

1. In `red/search`, which depends on `regex`, add a test that finds the first match of `a+b` in "xxaab".
2. In `red/config`, which depends on `toml`, add a test that parses `answer = 42` and reads the number.
3. Run both with `blood test`, then `blood check` in the project's root.

Reply with the two tests and the exact output of the commands. If a command fails, say what you tried. Your changes get thrown away.
