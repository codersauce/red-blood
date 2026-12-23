"""Everything you might want to change, in one place."""
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
JOBS = ROOT / ".jobs"  # prompts, replies, logs and each job's checkout. Git ignores it.
JAIL = os.environ.get("CODEX_JAIL", "blood")  # the host name for ssh

MODELS = {"astra": "gpt-6.3-astra", "ada": "gpt-ada"}
EFFORTS = ("low", "medium", "high", "xhigh", "max")  # not "ultra", which starts helper agents
SESSIONS = {"astra": 4, "ada": 2}  # at once. The jail allows 8 jobs, counting Git and other tools.
TRIES = 2  # per model and run, before the decision goes back to Claude

# Blood's packages, because workers and checks have no network. `setup` copies them to where Blood looks for them
# in the jail, whose workers have their home folder in .tmp/home.
BLOOD_PACKAGES = "third_party/blood-packages"
PACKAGES_IN_JAIL = ".tmp/home/.cache/blood/pkgs"

CHECK_MINUTES = 20
WAIT_SECONDS = 20  # before trying again when the jail is full or can't be reached
PATIENCE = 15  # how many times to try again
LONG_FILE = 500  # lines. The result mentions longer files, so somebody decides whether to split them.

# The only code outside this project that workers can read.
RUST_SOURCES = {"red": Path.home() / "code/red", "vimlet": Path.home() / "code/vimlet"}

# Workers never change these. Fixtures come from running Rust red or Neovim, not from a model.
LOCKED_ANYWHERE = {"fixtures"}
LOCKED_AT_TOP = {"tasks", "tools", ".claude", ".git", ".jobs",
                 "PLAN.md", "IMPROVEMENTS.md", "PORTING.md", "RESEARCH.md"}
