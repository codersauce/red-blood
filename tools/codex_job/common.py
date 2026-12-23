"""Small helpers that the other files share."""
import os
import subprocess

from .settings import ROOT

NO_IDENTITY = {
    f"GIT_{role}_{field}": value
    for role in ("AUTHOR", "COMMITTER")
    for field, value in (("NAME", "red-port"), ("EMAIL", "red-port@localhost"))
}


class Stop(Exception):
    """Ends the command with a message. Status 2 is a problem with the task, 3 with the jail."""

    def __init__(self, status, message):
        super().__init__(message)
        self.status = status


def say(message):
    print(message, flush=True)


def git(*args, cwd=ROOT, env=None):
    done = subprocess.run(["git", *args], cwd=cwd, env=env, capture_output=True, text=True)
    if done.returncode:
        raise Stop(2, f"git {args[0]} failed: {(done.stderr or done.stdout).strip()}")
    return done.stdout.strip()


def snapshot(tree, message, cwd=ROOT):
    """Make a commit to send to the jail. It has the files, but no history, name or email."""
    return git("commit-tree", tree, "-m", message, cwd=cwd, env={**os.environ, **NO_IDENTITY})
