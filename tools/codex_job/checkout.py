"""A job's branch and folder on this machine: taking in results, checking and committing them."""
import contextlib
import os
import signal
import subprocess

from .common import Stop, git, snapshot
from .settings import BLOOD_PACKAGES, CHECK_MINUTES, JOBS, LONG_FILE


def starting_commit(task):
    """The current branch, or another job's branch if the task says `on: NAME`."""
    start = f"job/{task.on}" if task.on else "HEAD"
    try:
        return git("rev-parse", "--verify", f"{start}^{{commit}}")
    except Stop:
        missing = f"There's no branch {start}" if task.on else "This project needs a Git repository with a commit"
        raise Stop(2, f"{missing}.") from None


def open_tree(task):
    """The job's own checkout. Every run first brings it up to date with where the task starts."""
    tree, branch, start = JOBS / task.name / "tree", f"job/{task.name}", starting_commit(task)
    if not tree.is_dir():
        new = [] if git("branch", "--list", branch) else ["-b", branch]
        git("worktree", "add", "-q", *new, str(tree), start if new else branch)
        return tree
    merge = subprocess.run(["git", "merge", "-q", "--no-edit", start], cwd=tree, capture_output=True, text=True)
    if merge.returncode:
        subprocess.run(["git", "merge", "--abort"], cwd=tree, capture_output=True)
        raise Stop(2, f"Can't bring {branch} up to date: {(merge.stderr or merge.stdout).strip()}")
    return tree


def has_changes(tree):
    """Whether there are files that aren't committed yet, from this run or an earlier one."""
    return bool(git("diff", "--name-only", "HEAD", cwd=tree))


def files_to_send(tree):
    """The checkout as it is now, including files from a failed attempt."""
    return snapshot(git("write-tree", cwd=tree), "Your task's starting point", cwd=tree)


def take_result(task, tree, sent, result):
    """Copy in the files the task allows. Returns the names of changed files that were left out."""
    changed = names(git("diff", "--name-only", "-z", sent, result, cwd=tree))
    allowed = [name for name in changed if task.allows(name)]
    if allowed:
        git("restore", f"--source={result}", "--staged", "--worktree", "--", *allowed, cwd=tree)
    return [name for name in changed if name not in allowed]


def names(output):
    return [name for name in output.split("\0") if name]


# --- checking ---------------------------------------------------------------------------------


def find_problem(task, tree, log):
    """Run the task's check and Blood's linter. Returns what the worker has to fix, if anything."""
    if not has_changes(tree):
        return "None of the files the task lists were changed."
    status, output = run_sandboxed(task.check, tree, log)
    if changed := put_back_changed_files(tree):
        return f"Running the check changed files that must stay as they are: {', '.join(changed)}"
    if status != 0:
        return f"`{task.check}` ended with status {status}:\n\n{output[-16000:]}"
    return lint(task, tree, log)


def lint(task, tree, log):
    """The linter exits with 0 even when it finds something, so read what it prints."""
    changed = [name for name in names(git("diff", "--name-only", "-z", "HEAD", cwd=tree)) if name.endswith(".blood")]
    for package in sorted({package_of(tree / name, tree) for name in changed if (tree / name).is_file()}):
        inside = [str((tree / name).relative_to(package)) for name in changed if (tree / name).is_relative_to(package)]
        status, output = run_sandboxed(f"blood lint {' '.join(inside)}", package, log.with_suffix(".lint.log"))
        if status != 0 or "ok: 0 lint findings" not in output:
            return f"`blood lint` in {package.relative_to(tree)}/ must have no findings:\n\n{output[-8000:]}"
    return ""


def package_of(file, tree):
    """The closest folder above the file that has a package.blood."""
    for folder in file.parents:
        if (folder / "package.blood").is_file() or folder == tree:
            return folder
    return tree


def run_sandboxed(script, folder, log):
    """Run a shell script in Codex's local sandbox: no network, and no writing outside the folder."""
    script = ('export PATH="$HOME/.blood/bin:$PATH"\n'
              f'export BLOOD_PKG_CACHE="$(git rev-parse --show-toplevel)/{BLOOD_PACKAGES}"\n{script}')
    with log.open("wb") as out:
        process = subprocess.Popen(
            ["codex", "sandbox", "-P", ":workspace", "--", "sh", "-c", script],
            cwd=folder, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT, start_new_session=True,
        )
        try:
            status = process.wait(CHECK_MINUTES * 60)
        except subprocess.TimeoutExpired:
            status = f"'stopped after {CHECK_MINUTES} minutes'"
        finally:  # also ends anything the script left running, such as a program stuck in a loop
            with contextlib.suppress(ProcessLookupError, PermissionError):
                os.killpg(process.pid, signal.SIGKILL)
            process.wait()
    return status, log.read_text(encoding="utf-8", errors="replace").strip()


def put_back_changed_files(tree):
    """Undo changes the check itself made to files that Git knows, such as fixtures."""
    changed = names(git("diff", "--name-only", "-z", cwd=tree))
    if changed:
        git("restore", "--worktree", "--", *changed, cwd=tree)
    return changed


# --- finishing --------------------------------------------------------------------------------


def commit(task, tree, author):
    if git("diff", "--cached", "--name-only", cwd=tree):
        git("commit", "-q", "-m", task.title, "-m", f"Written by {author} in the Codex jail.\nCheck: {task.check}", cwd=tree)


def long_files(task, tree):
    """Files of this job that have grown past LONG_FILE lines."""
    changed = names(git("diff", "--name-only", "-z", "HEAD", cwd=tree))
    counts = {name: len((tree / name).read_bytes().splitlines()) for name in changed if (tree / name).is_file()}
    return [f"{name} ({count} lines)" for name, count in counts.items() if count > LONG_FILE]


def remove(name):
    """Remove a merged job's checkout and branch. Git refuses if that would lose work."""
    branch, tree = f"job/{name}", JOBS / name / "tree"
    if branch not in git("branch", "--merged", "HEAD", "--format=%(refname:short)").splitlines():
        raise Stop(2, f"{branch} isn't merged into the current branch.")
    if tree.is_dir():
        git("worktree", "remove", str(tree))
    git("branch", "-d", branch)
    git("update-ref", "-d", f"refs/jobs/{name}")
