model: astra
effort: low
kind: question

# Check that Blood's packages work without a network

Blood's packages should already be in `~/.blood/pkgs`, copied from `third_party/blood-packages`. Check that a program can use them here:

1. Print `$HOME` and count the files in `~/.blood/pkgs`, without its `.git` folder.
2. In a new folder `scratch/`, write a package with the twelve dependencies from `tools/fetch-blood-packages` (copy the list exactly). Its `main` finds the first match of the regex `a+b` in "xxaab", and parses the TOML text `answer = 42`. Print both results.
3. Run `blood pkg lock --offline`, `blood check` and `blood run`.
4. Run `blood check` in the project's root.

Reply with the exact output of every command, and nothing else besides what failed. If a command fails, say what you tried.
