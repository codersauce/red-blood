"""Reads a task file and builds the worker's prompt from it."""
import os
import re
import subprocess
from dataclasses import dataclass, field
from pathlib import Path

from .common import Stop
from .settings import EFFORTS, LOCKED_ANYWHERE, LOCKED_AT_TOP, MODELS, ROOT

BLOOD = Path.home() / ".blood"
BLOOD_REFERENCE = ("SKILL.md", "references/language.md", "references/traps.md", "references/errors.md")
BLOOD_GUIDES = ("style", "naming")
WORKER_RULES = Path(__file__).with_name("worker-rules.md")


@dataclass
class Task:
    name: str
    body: str
    model: str = "astra"
    effort: str = "high"
    kind: str = "-"
    on: str = ""
    check: str = ""
    write: list = field(default_factory=list)

    @property
    def title(self):
        return self.body.splitlines()[0].lstrip("# ").strip()[:72]

    def allows(self, name):
        """Whether the worker may change this file. An entry that ends in / covers a whole folder."""
        listed = any(name == entry or (entry.endswith("/") and name.startswith(entry)) for entry in self.write)
        return listed and not is_locked(name)


def is_locked(name):
    parts = Path(name).parts
    return parts[0] in LOCKED_AT_TOP or not LOCKED_ANYWHERE.isdisjoint(parts)


def read_task(path):
    if not path.is_file():
        raise Stop(2, f"No task file at {path}")
    head, _, body = path.read_text(encoding="utf-8").partition("\n\n")
    task = Task(name=path.stem, body=body.strip())
    for line in head.splitlines():
        key, _, value = (part.strip() for part in line.partition(":"))
        if key not in ("model", "effort", "kind", "on", "check", "write") or not value:
            raise Stop(2, f"{path.name}: can't read the header line {line!r}")
        if key == "write":
            # A folder needs the slash, or nothing in it counts as allowed.
            is_folder = not value.endswith("/") and (ROOT / value).is_dir()
            task.write.append(value + "/" if is_folder else value)
        else:
            setattr(task, key, value)
    if problem := find_problem(task):
        raise Stop(2, f"{path.name}: {problem}")
    return task


def find_problem(task):
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]*", task.name):
        return "use only letters, digits, dashes and underscores in the file name"
    if not task.body:
        return "there are no instructions after the header"
    if task.model not in MODELS:
        return f"model must be one of: {', '.join(MODELS)}"
    if task.effort not in EFFORTS:
        return f"effort must be one of: {', '.join(EFFORTS)}"
    if bool(task.write) != bool(task.check):
        return "`write` and `check` go together, so that every change gets checked"
    for name in task.write:
        if "," in name or " " in name:
            return f"give each file or folder a `write:` line of its own, not {name!r}"
        if name.startswith("/") or ".." in Path(name).parts or is_locked(name):
            return f"workers can't change {name}"
    return ""


def build_prompt(task, tree, folder, problem):
    """The parts that rarely change come first, so the model provider can reuse its cache."""
    parts = [WORKER_RULES.read_text(encoding="utf-8")]
    parts += [section(f"Blood reference: {name}", text) for name, text in blood_reference()]
    guide = tree / "PORTING.md"
    if guide.is_file():
        parts.append(section("Porting guide", guide.read_text(encoding="utf-8")))
    parts.append(section("Your folder", f"`{folder}`, inside the folder you start in. Run every command from there."))
    parts.append(section("Your task", task.body))
    if task.write:
        files = "\n".join(f"- `{name}`" + (" and anything in it" if name.endswith("/") else "") for name in task.write)
        parts.append(section("Files you may change", files))
        parts.append(section("Check", f"This must exit with 0 when you're done:\n\n    {task.check}"))
    else:
        parts.append(section("Your reply", "Answer in Markdown. Files you write aren't kept."))
    if problem:
        parts.append(section("The previous attempt failed", f"Its files are in your folder. Fix this:\n\n{problem}"))
    return "".join(parts)


def section(title, text):
    return f"\n\n######## {title} ########\n\n{text.strip()}\n"


def blood_reference():
    skill = BLOOD / "default/share/skill"
    for name in BLOOD_REFERENCE:
        yield name, (skill / name).read_text(encoding="utf-8")
    for topic in BLOOD_GUIDES:
        command = [os.fspath(BLOOD / "bin/blood"), "guide", topic]
        yield f"{topic} guide", subprocess.run(command, capture_output=True, text=True, check=True).stdout
