model: astra
effort: low
kind: question

# Check that Blood's packages work without a network

Packages such as `regex` and `toml` should work here without a network and without any setting of yours. Don't set or change `BLOOD_PKG_CACHE`, also not for a single command, because that's what this job checks.

1. Print `BLOOD_PKG_CACHE` and count the files in that folder, without its `.git`.
2. In `red/search`, which depends on `regex`, add a test that finds the first match of `a+b` in "xxaab".
3. In `red/config`, which depends on `toml`, add a test that parses `answer = 42` and reads the number.
4. Run both with `blood test`, then `blood check` in the project's root.

Reply with the exact commands and output. If one fails, say so and stop there. Your changes get thrown away.
