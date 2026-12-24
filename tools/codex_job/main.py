"""Give one task to a jailed Codex worker, and check the result on this machine.

    tools/codex-job setup --red COMMIT --vimlet COMMIT    once, and when the pins or Blood's packages change
    tools/codex-job run tasks/registers.md                add --model ada to hand it to GPT-Ada
    tools/codex-job clean registers                       after merging job/registers
    tools/codex-job log                                   how well each model does, by kind of task

Each worker gets its own copy of this project as last committed, plus the Rust code in rust/red
and rust/vimlet. It can compile and test there, but it has no network. When it finishes, this
script copies back only the files the task allows. It runs the check and `blood lint` here, in a
sandbox without network access, and commits the result to the branch job/NAME if both pass.
Otherwise the worker gets the errors and one more try.

A task file has a header, a blank line and the instructions:

    model: astra                     astra (default) or ada
    effort: high                     low, medium, high (default), xhigh or max
    kind: translate                  one word that groups results in `log`
    write: vimlet/registers.blood    a file the worker may change, or a folder/. Repeat as needed.
    check: cd vimlet && blood test   must exit with 0
    on: other-job                    start from job/other-job instead of the current branch

    # Port vimlet's registers to Blood

    Port `rust/vimlet/src/registers.rs` to `vimlet/registers.blood` ...

Leave out `write` and `check` for a question or a review. The answer is printed.

Exit status: 0 passed or answered, 1 the check still fails, 2 a problem with the task or this
project, 3 a problem with the jail.
"""
import argparse
import contextlib
import fcntl
import shutil
import signal
import sys
import time
from pathlib import Path

from . import checkout, jail, log
from .common import Stop, say, snapshot
from .settings import EFFORTS, JOBS, MODELS, ROOT, TRIES, WAIT_SECONDS
from .task import build_prompt, read_task


def main():
    parser = argparse.ArgumentParser(
        prog="codex-job", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True, metavar="COMMAND")
    setup = commands.add_parser("setup", help="send the Rust code and Blood's packages to the jail")
    setup.add_argument("--red", required=True, metavar="COMMIT", help="the red commit pinned in PLAN.md")
    setup.add_argument("--vimlet", required=True, metavar="COMMIT", help="the vimlet commit pinned in PLAN.md")
    run = commands.add_parser("run", help="run a task")
    run.add_argument("task", type=Path)
    run.add_argument("--model", choices=MODELS, help="instead of the one in the task file")
    run.add_argument("--effort", choices=EFFORTS, help="instead of the one in the task file")
    clean = commands.add_parser("clean", help="remove a merged job, here and in the jail")
    clean.add_argument("name")
    commands.add_parser("log", help="show results by kind of task and model")
    args = parser.parse_args()

    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))  # ends the connection, which frees the jail's slot
    JOBS.mkdir(exist_ok=True)
    (JOBS / ".gitignore").write_text("*\n")
    try:
        return {"setup": run_setup, "run": run_task, "clean": run_clean, "log": run_log}[args.command](args)
    except Stop as stop:
        say(f"Stopped: {stop}")
        return stop.status


def run_setup(args):
    jail.set_up({"red": args.red, "vimlet": args.vimlet})
    return 0


def run_clean(args):
    checkout.remove(args.name)
    jail.remove_folder(args.name)
    say(f"Removed job/{args.name}. Its prompts and replies are still in {JOBS / args.name}.")
    return 0


def run_log(_args):
    log.show()
    return 0


def run_task(args):
    task = read_task(args.task)
    task.model = args.model or task.model
    task.effort = args.effort or task.effort
    with only_run(task.name) as job:
        if not task.write:
            return answer(task, job)
        if not shutil.which("codex"):
            raise Stop(2, "The check runs in Codex's local sandbox, and `codex` isn't installed here.")
        return work(task, job, args.task)


@contextlib.contextmanager
def only_run(name):
    """Give the job a folder for its files, and refuse to run the same job twice at once."""
    job = JOBS / name
    job.mkdir(exist_ok=True)
    with open(job / "lock", "w") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            raise Stop(2, f"{name} is already running.") from None
        yield job


def work(task, job, task_file):
    """Let the worker try until the check passes, at most TRIES times."""
    tree = checkout.open_tree(task)
    problem = ""
    if checkout.has_changes(tree):  # A failed run left them. The tests may have been corrected since.
        problem = checkout.find_problem(task, tree, job / "recheck.log")
        if not problem:
            checkout.commit(task, tree, "an earlier run")
            say(f"The files from the last run pass now.\nReview them with: git diff HEAD...job/{task.name}")
            return 0
    for _ in range(TRIES):
        number, stem = next_attempt(job)
        sent = checkout.files_to_send(tree)
        session = run_session(task, sent, tree, problem, number, stem)
        left_out = checkout.take_result(task, tree, sent, jail.collect(task.name))
        problem = checkout.find_problem(task, tree, Path(f"{stem}-check.log"))
        if problem:
            problem = explain(problem, session, left_out)
        log.record(task, number, session, passed=not problem)
        if not problem:
            report_pass(task, tree, session, left_out)
            return 0
        say(f"Failed ({cost(session)}).\n{problem[-3000:]}\n")
    say(f"{MODELS[task.model]} failed {TRIES} times. Its files are in {tree}, not committed.")
    if task.model == "astra":
        say(f"To hand them to GPT-Ada with this error: tools/codex-job run {task_file} --model ada")
    return 1


def answer(task, job):
    """A question or a review. There's nothing to check or keep, so print the reply."""
    number, stem = next_attempt(job)
    sent = snapshot(f"{checkout.starting_commit(task)}^{{tree}}", "The files for your task")
    session = run_session(task, sent, ROOT, "", number, stem)
    if session.timed_out:
        raise Stop(3, "The session reached the jail's time limit. Split the question.")
    jail.remove_folder(task.name)
    log.record(task, number, session, passed=True)
    say(f"Answered ({cost(session)}). Saved in {stem}-reply.md\n\n{session.answer}")
    return 0


def next_attempt(job):
    number = len(list(job.glob("*-prompt.md"))) + 1
    return number, job / f"{number:02}"


LOST_CONNECTION = """

######## The session before this one was cut off ########

The connection dropped while it worked. Its files are in your folder: look at `git diff HEAD~1` first, and go on from there.
"""


def run_session(task, sent, tree, problem, number, stem):
    """Run one session in a fresh copy of the project. A lost connection gets one more, which goes on from the
    files of the first."""
    prompt = build_prompt(task, tree, jail.folder_of(task.name), problem)
    Path(f"{stem}-prompt.md").write_text(prompt, encoding="utf-8")
    say(f"{task.name}: attempt {number} with {MODELS[task.model]}, {task.effort} effort.")
    for sessions_left in (1, 0):
        jail.open_folder(task.name, sent)
        try:
            session = jail.ask(task.model, task.effort, prompt, stem)
        except jail.ConnectionLost as lost:
            if not sessions_left:
                raise Stop(3, f"The connection dropped twice during the session: {lost}") from None
            say(f"The connection dropped. Starting the session again in {WAIT_SECONDS} seconds.")
            time.sleep(WAIT_SECONDS)
            sent = jail.collect(task.name)
            prompt += LOST_CONNECTION
        else:
            Path(f"{stem}-reply.md").write_text(session.answer, encoding="utf-8")
            return session


def explain(problem, session, left_out):
    """Add what the worker needs to know besides the failed check."""
    if left_out:
        problem += f"\n\nThe task doesn't allow changes to these files, so they were left out: {', '.join(left_out)}"
    if session.timed_out:
        problem += "\n\nThe session reached its time limit. Continue from the files in your folder."
    return problem


def report_pass(task, tree, session, left_out):
    long_files = checkout.long_files(task, tree)
    checkout.commit(task, tree, MODELS[task.model])
    say(f"Passed ({cost(session)}).\nReview it with: git diff HEAD...job/{task.name}")
    if left_out:
        say(f"Left out, because the task doesn't allow them: {', '.join(left_out)}")
    if long_files:
        say(f"Long files to consider splitting: {', '.join(long_files)}")
    say(f"\nFrom the worker, not verified:\n{session.answer.strip()}")


def cost(session):
    return (f"{session.seconds}s, {session.tokens_in:,} tokens in ({session.tokens_cached:,} cached), "
            f"{session.tokens_out:,} out")
