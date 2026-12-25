model: astra
effort: low
kind: question

# Run one test on Linux, twice

Change nothing. Run these two commands in the project's folder, one after the other, and answer with the last 15 lines of each output, unshortened. The first `blood` command may take some minutes, because it compiles.

    blood test red/system/children/on_terminal_tests.blood --timeout 100
    sh -c 'exec 7</dev/null 9</dev/null; exec blood test red/system/children/on_terminal_tests.blood --timeout 100 --seed 2'

Then run this and answer with its output:

    uname -sm; python3 -c "import os; print(sorted(int(n) for n in os.listdir('/proc/self/fd')))"

If a command can't run, say exactly what it printed. Don't look for a fix.

Sources: only this project's folder and Blood itself. Don't open, list or search anything else.
