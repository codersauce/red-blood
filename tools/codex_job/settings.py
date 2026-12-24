"""Everything you might want to change, in one place."""
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
JOBS = ROOT / ".jobs"  # prompts, replies, logs and each job's checkout. Git ignores it.
JAIL = os.environ.get("CODEX_JAIL", "blood")  # the host name for ssh

MODELS = {"astra": "gpt-6.3-astra", "ada": "gpt-ada"}
EFFORTS = ("low", "medium", "high", "xhigh", "max")  # not "ultra", which starts helper agents
SESSIONS = {"astra": 4, "ada": 2}  # at once. The jail allows 20 jobs, shared with the second session (STATUS.md).
TRIES = 2  # per model and run, before the decision goes back to Claude

# Blood's packages, because workers and checks have no network. `setup` copies them to the folder that BLOOD_PKG_CACHE
# names in the jail. Blood can't make a lock file there, so package.lock is made on this machine and committed first.
BLOOD_PACKAGES = "third_party/blood-packages"
PACKAGES_IN_JAIL = ".tmp/home/.blood/pkgs"

CHECK_MINUTES = 20
CHECK_GB = 16  # of memory, for a check and everything it starts
WAIT_SECONDS = 20  # before trying again when the jail is full or can't be reached
PATIENCE = 15  # how many times to try again
LONG_FILE = 500  # lines. The result mentions longer files, so somebody decides whether to split them.

# The only code outside this project that workers can read.
RUST_SOURCES = {"red": Path.home() / "code/red", "vimlet": Path.home() / "code/vimlet"}

# Workers never change these. Fixtures come from running Rust red or Neovim, and vendor holds unchanged C libraries.
LOCKED_ANYWHERE = {"fixtures", "vendor"}
LOCKED_AT_TOP = {"tasks", "tools", ".claude", ".git", ".jobs",
                 "PLAN.md", "IMPROVEMENTS.md", "PORTING.md", "RESEARCH.md"}
