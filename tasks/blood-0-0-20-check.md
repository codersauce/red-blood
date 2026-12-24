model: astra
effort: low
kind: setup
on: lesson-fixes

# Check that this project builds in the jail with Blood 0.0.20

Change nothing. From the top folder of your copy of the project, run these one after another:

1. `blood --version`. It should say 0.0.20, the version in `workspace.blood`.
2. `blood check`
3. `blood test red/text --timeout 120`

Answer with the version, the last line of each command's output, and whether anything failed. If a package is missing, name it.
