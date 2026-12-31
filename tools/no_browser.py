"""Whoever imports this can start red without a page opening in this Mac's browser. A key typed at the wrong moment is enough
for that: in "What's new", `o` opens red's release page, and on 2026-12-30 a check did that over a dozen times."""
import os
from pathlib import Path

STAND_INS = Path(__file__).resolve().parent / "stand_ins"
# For a red that gets a short PATH of its own.
SYSTEM_PATH = f"{STAND_INS}:/usr/bin:/bin"

os.environ["PATH"] = f"{STAND_INS}:{os.environ['PATH']}"
