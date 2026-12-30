"""The version of red that the port has, for tools that start one. red/editor/onboarding/state.blood is the only place with it."""
import re
from pathlib import Path

import no_browser  # Whoever prepares a home for red starts one.

STATE = Path(__file__).resolve().parent.parent / "red/editor/onboarding/state.blood"
RED_VERSION = re.search(r'^pub const RED_VERSION: str = "([0-9.]+)"$', STATE.read_text(), re.M)[1]
# A home's preferences.json. With another version in it, red opens its release notes over the file, and typed keys go there.
NOTHING_NEW = f'{{"last_seen_version":"{RED_VERSION}","welcome_completed":true}}'
