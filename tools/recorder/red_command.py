"""Runs a command of Rust red, such as `red plugin`, and keeps what it prints.

Needs an unchanged release build in .rust/red-plain, as tools/time-red does. Every case gets its own home folder and
runs its commands in order. `terminal` cases run in a pseudo terminal, where red shows colors and asks questions, and
`ci` sets the variable that stops it from asking.
"""
import contextlib, json, os, pathlib, pty, select, shutil, signal, subprocess, sys, tempfile, time

ROOT = pathlib.Path(__file__).resolve().parents[2]
RED = ROOT / ".rust/red-plain/target/release/red"
NEXT = ROOT / ".rust/red-next/target/release/red"  # newer than the pin, see CATCHUP.md


def step(*args, answer=None, write=None, **more):
    """`answer` is typed on the terminal, `input` is what a pipe holds, `verb` names another command, and `delete` has files
    and folders that are gone before the command runs."""
    return {"args": list(args), "answer": answer, "write": write or {}, **more}


def write(home, files):
    for name, text in files.items():
        path = home / name
        path.parent.mkdir(parents=True, exist_ok=True)
        if text.startswith("-> "):
            path.symlink_to(text[3:].replace("{home}", str(home)))
        else:
            path.write_text(text)
            if text.startswith("#!"):
                path.chmod(0o755)


def environment(home, ci, path):
    keep = {"PATH": path, "HOME": str(home), "XDG_CONFIG_HOME": str(home / "config"),
            "TERM": "xterm-256color", "LANG": "en_US.UTF-8", "GIT_ALLOW_PROTOCOL": "file"}
    return {**keep, "CI": "1"} if ci else keep


def piped(command, home, path, given):
    # Under limits, because a timeout of subprocess wouldn't end what red started. The home may choose which programs
    # count, so Python is named here.
    limited = [sys.executable, str(ROOT / "tools/limited"), "--gb", "4", "--seconds", "30", "--"]
    result = subprocess.run([*limited, *command], env=environment(home, True, path), cwd=home,
                            input=(given or "").encode(), capture_output=True)
    assert b"limited: stopped" not in result.stderr, f"{command}: {result.stderr.decode()}"
    return {"stdout": result.stdout.decode(), "stderr": result.stderr.decode(), "status": result.returncode}


def on_terminal(command, home, path, answer, ci):
    """Everything goes to one terminal. Typed answers get echoed there, as for a user."""
    parent, child = pty.openpty()
    process = subprocess.Popen(command, env=environment(home, ci, path), cwd=home, stdin=child, stdout=child, stderr=child,
                               start_new_session=True)
    os.close(child)
    output, end = b"", time.monotonic() + 30
    while time.monotonic() < end:
        if select.select([parent], [], [], 0.1)[0]:
            try:
                data = os.read(parent, 65536)
            except OSError:
                break
            if not data:
                break
            output += data
            if answer is not None and output.endswith(b"[y/N] "):
                os.write(parent, answer.encode() + b"\n")
                answer = None
        elif process.poll() is not None:
            break
    os.close(parent)
    try:
        return {"terminal": output.decode().replace("\r\n", "\n"), "status": process.wait(timeout=5)}
    finally:
        with contextlib.suppress(ProcessLookupError, PermissionError):
            os.killpg(process.pid, signal.SIGKILL)  # what it left behind


def record(verb, name, files, steps, mode, tools=None, red=RED):
    """`tools` names the only folder in PATH, such as {home}/bin, so that the programs of this Mac don't count."""
    home = pathlib.Path(tempfile.mkdtemp(prefix="red-command-")).resolve()
    try:
        write(home, files)
        recorded = []
        for one in steps:
            write(home, one["write"])
            for gone in one.get("delete", []):
                path = home / gone
                shutil.rmtree(path) if path.is_dir() else path.unlink()
            args = [arg.replace("{home}", str(home)) for arg in one["args"]]
            command = [str(red), one.get("verb", verb), *args]
            path = tools.replace("{home}", str(home)) if tools else os.environ["PATH"]
            seen = piped(command, home, path, one.get("input")) if mode == "piped" \
                else on_terminal(command, home, path, one["answer"], mode == "ci")
            recorded.append({**one, **{key: value.replace(str(home), "{home}") if isinstance(value, str) else value
                                       for key, value in seen.items()}})
        return {"name": name, "mode": mode, "files": files, "steps": recorded}
    finally:
        shutil.rmtree(home)


def save(name, cases):
    target = ROOT / f"red/fixtures/{name}.json"
    target.write_text(json.dumps(cases, indent=1, ensure_ascii=False) + "\n")
    print(f"{len(cases)} cases, {sum(len(case['steps']) for case in cases)} commands")
