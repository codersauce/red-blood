"""Everything that happens in the jail: its folders, Git, and the Codex sessions.

    rust/red, rust/vimlet     the Rust code at the pinned commits, read-only
    .tmp/home/.blood/pkgs     the Blood packages we use
    red-port.git              receives each job's files and holds its result
    worktrees/red-port.NAME   one worker's own copy of this project
"""
import contextlib
import fcntl
import json
import re
import shlex
import subprocess
import time
from dataclasses import dataclass
from pathlib import Path

from .common import Stop, git, say, snapshot
from .settings import (BLOOD_PACKAGES, JAIL, JOBS, MODELS, PACKAGES_IN_JAIL, PATIENCE, ROOT, RUST_SOURCES,
                       SESSIONS, WAIT_SECONDS)

REPO = "red-port.git"
SSH = ["ssh", "-T", "-o", "BatchMode=yes", "-o", "ConnectTimeout=15",
       "-o", "ServerAliveInterval=30", "-o", "ServerAliveCountMax=6", JAIL]

SET_WRITABLE = """
import os, sys
folder, writable = sys.argv[1], sys.argv[2] == "yes"
for here, folders, files in os.walk(folder):
    if ".git" in folders:
        folders.remove(".git")
    for path in [here] + [os.path.join(here, name) for name in files]:
        if not os.path.islink(path):
            mode = os.stat(path).st_mode
            os.chmod(path, mode | 0o200 if writable else mode & ~0o222)
"""


class ConnectionLost(Exception):
    """The connection ended in the middle of a session."""


@dataclass
class Session:
    answer: str = ""
    seconds: int = 0
    tokens_in: int = 0
    tokens_cached: int = 0
    tokens_out: int = 0
    finished: bool = False
    timed_out: bool = False


# --- tools and Git ----------------------------------------------------------------------------


def tool(*command, stdin=""):
    """Run one tool in the jail and return what it prints."""
    return patiently([*SSH, shlex.join(command)], input=stdin.encode())


def push(commit, repo, ref, cwd=ROOT):
    """One at a time, because two pushes of the same objects at once make Git refuse one of them."""
    with open(JOBS / "push.lock", "w") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        patiently(["git", "push", "-q", "--force", f"{JAIL}:{repo}", f"{commit}:{ref}"], cwd=cwd)


def patiently(command, **options):
    """Run a command that needs the jail. Try again while the jail is full or can't be reached."""
    for _ in range(PATIENCE):
        done = subprocess.run(command, capture_output=True, **options)
        if done.returncode == 0:
            return done.stdout.decode("utf-8", "replace")
        error = done.stderr.decode("utf-8", "replace").strip()
        if not is_temporary(done.returncode, error):
            break
        wait_for_jail(error)
    raise Stop(3, f"`{' '.join(command[-2:])}` failed in the jail: {error or done.returncode}\n"
                  "If the jail is new, run `tools/codex-job setup` first.")


def is_temporary(status, error):
    if any(message in error for message in ("exec request failed", "No such file", "not appear to be a git repo")):
        return False  # refused, or `setup` hasn't run
    lost_by_git = "Could not read from remote repository" in error or "hung up unexpectedly" in error
    return status in (75, 255) or lost_by_git  # 75: the jail is full. 255: ssh lost the connection.


def wait_for_jail(error):
    reason = error.splitlines()[0] if error else "no message"
    say(f"The jail is full or can't be reached ({reason}). Trying again in {WAIT_SECONDS} seconds.")
    time.sleep(WAIT_SECONDS)


# --- folders ----------------------------------------------------------------------------------


def set_up(commits):
    """Send the Rust code at the given commits, without its history, and make it read-only."""
    store = JOBS / "sources.git"
    git("init", "-q", "--bare", str(store))
    tool("git", "init", "-q", "--bare", REPO)
    warn_about_version()
    for name, commit in commits.items():
        commit = git("rev-parse", "--verify", f"{commit}^{{commit}}", cwd=RUST_SOURCES[name])
        git("fetch", "-q", "--depth", "1", str(RUST_SOURCES[name]), commit, cwd=store)
        files = snapshot("FETCH_HEAD^{tree}", f"{name} at {commit}", cwd=store)
        folder = f"rust/{name}"
        tool("git", "init", "-q", folder)
        tool("python3", "-", folder, "yes", stdin=SET_WRITABLE)
        push(files, folder, "refs/heads/pinned", cwd=store)
        tool("git", "-C", folder, "checkout", "-q", "--force", "--detach", files)
        tool("python3", "-", folder, "no", stdin=SET_WRITABLE)
        say(f"{folder} is {name} at {commit[:12]}, read-only.")
    send_packages()


def send_packages():
    """Put the committed Blood packages where the jail's BLOOD_PKG_CACHE points. Run `setup` again when they change.
    Older ones stay there, because a branch on an older Blood still needs them."""
    files = snapshot(f"HEAD:{BLOOD_PACKAGES}", "Blood's packages")
    tool("git", "init", "-q", PACKAGES_IN_JAIL)
    push(files, PACKAGES_IN_JAIL, "refs/heads/packages")
    tool("git", "-C", PACKAGES_IN_JAIL, "checkout", "-q", files, "--", ".")
    say(f"{PACKAGES_IN_JAIL} has the Blood packages from {BLOOD_PACKAGES}.")
    same = "import os, sys; print(os.path.realpath(sys.argv[1]) == os.environ.get('BLOOD_PKG_CACHE'))"
    if tool("python3", "-", PACKAGES_IN_JAIL, stdin=same).strip() != "True":
        say("Warning: BLOOD_PKG_CACHE names another folder in the jail, so workers won't find them.")


def warn_about_version():
    """The jail has several versions of Blood, and `blood` there follows workspace.blood. The default can differ."""
    pinned = re.search(r'toolchain: "([^"]+)"', git("show", "HEAD:workspace.blood"))[1]
    installed = re.findall(r"\d+\.\d+\.\d+", tool("blood", "toolchain", "list"))
    if pinned not in installed:
        say(f"Warning: the jail doesn't have Blood {pinned}, which this project needs. It has {', '.join(installed) or 'none'}.")


def folder_of(name):
    return f"worktrees/red-port.{name}"


def open_folder(name, commit):
    """Make the job's folder hold exactly this commit."""
    folder = folder_of(name)
    push(commit, REPO, f"refs/jobs/{name}")
    if folder_exists(name):
        if tool("git", "-C", folder, "status", "--short").strip():  # A session was cut off. Its files are only here.
            git("update-ref", f"refs/left/{name}", collect(name))
            say(f"The last session's files are saved. Look at them with: git show --stat refs/left/{name}")
            push(commit, REPO, f"refs/jobs/{name}")
        tool("git", "-C", folder, "reset", "-q", "--hard", commit)
        tool("git", "-C", folder, "clean", "-qfd")
    else:
        tool("git", "-C", REPO, "worktree", "add", "-q", "--detach", f"../{folder}", commit)


def folder_exists(name):
    lines = tool("git", "-C", REPO, "worktree", "list", "--porcelain").splitlines()
    return any(line.endswith(f"/{folder_of(name)}") for line in lines)


def collect(name):
    """Bring back whatever the worker left in its folder, as a commit."""
    folder, ref = folder_of(name), f"refs/jobs/{name}"
    tool("git", "-C", folder, "add", "-A")
    tool("git", "-C", folder, "commit", "-q", "--allow-empty", "-m", "Result")
    tool("git", "-C", folder, "update-ref", ref, "HEAD")
    patiently(["git", "fetch", "-q", f"{JAIL}:{REPO}", f"+{ref}:{ref}"], cwd=ROOT)
    return git("rev-parse", ref)


def remove_folder(name):
    if folder_exists(name):
        tool("git", "-C", REPO, "worktree", "remove", "--force", f"../{folder_of(name)}")
    tool("git", "-C", REPO, "update-ref", "-d", f"refs/jobs/{name}")


# --- Codex sessions ---------------------------------------------------------------------------


def ask(model, effort, prompt, stem):
    """Run one Codex session. Its events and errors go to files that start with `stem`."""
    command = f"codex exec -m {MODELS[model]} --effort {effort} --json -"
    events, errors = Path(f"{stem}-events.jsonl"), Path(f"{stem}-errors.log")
    for _ in range(PATIENCE):
        with session_slot(model), events.open("wb") as out, errors.open("wb") as err:
            started = time.time()
            status = subprocess.run([*SSH, command], input=prompt.encode(), stdout=out, stderr=err).returncode
        session, trouble = read_events(events)
        session.seconds = round(time.time() - started)
        session.timed_out = status == 124
        if session.timed_out or (status == 0 and session.finished):
            return session
        error = errors.read_text(encoding="utf-8", errors="replace").strip()
        if not is_temporary(status, error):
            break
        if events.stat().st_size:
            raise ConnectionLost(error)
        wait_for_jail(error)
    raise Stop(3, f"Codex didn't finish (status {status}): {trouble or error[-600:]}\nDetails: {errors}")


def read_events(path):
    """Read a session's JSON events. Returns the session and what went wrong, if anything did."""
    session, trouble = Session(), ""
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        try:
            event = json.loads(line)
        except ValueError:
            continue
        kind, item = event.get("type"), event.get("item") or {}
        if kind == "item.completed" and item.get("type") == "agent_message":
            session.answer = item.get("text", "")
        elif kind == "turn.completed":
            session.finished = True
            usage = event.get("usage") or {}
            session.tokens_in = usage.get("input_tokens", 0)
            session.tokens_cached = usage.get("cached_input_tokens", 0)
            session.tokens_out = usage.get("output_tokens", 0)
        elif kind in ("turn.failed", "error"):
            trouble = json.dumps(event.get("error") or event.get("message") or event)
    return session, trouble


@contextlib.contextmanager
def session_slot(model):
    """Wait for one of the places in SESSIONS. The lock ends with this process, however it ends."""
    folder = JOBS / "slots"
    folder.mkdir(parents=True, exist_ok=True)
    announced = False
    while True:
        for number in range(SESSIONS[model]):
            with open(folder / f"{model}-{number}", "w") as lock:
                try:
                    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError:
                    continue
                yield
                return
        if not announced:
            say(f"All {SESSIONS[model]} places for {model} are taken. Waiting for one.")
            announced = True
        time.sleep(2)
