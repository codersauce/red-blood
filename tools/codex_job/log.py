"""Records every attempt, and shows how well each model does on each kind of task."""
import datetime
import json
import statistics

from .common import say
from .settings import JOBS

LOG = JOBS / "log.jsonl"


def record(task, attempt, session, passed):
    entry = {
        "time": datetime.datetime.now().isoformat(timespec="seconds"),
        "job": task.name, "kind": task.kind, "model": task.model, "effort": task.effort,
        "attempt": attempt, "passed": passed, "seconds": session.seconds,
        "tokens_in": session.tokens_in, "tokens_cached": session.tokens_cached, "tokens_out": session.tokens_out,
    }
    with LOG.open("a", encoding="utf-8") as log:
        log.write(json.dumps(entry) + "\n")


def show():
    entries = [json.loads(line) for line in LOG.read_text(encoding="utf-8").splitlines()] if LOG.exists() else []
    groups = {}
    for entry in entries:
        groups.setdefault((entry["kind"], entry["model"], entry["effort"]), []).append(entry)
    say(f"{'kind':12} {'model':6} {'effort':7} {'jobs':>5} {'first try':>10} {'later':>6} {'not yet':>8} "
        f"{'seconds':>8} {'tokens out':>11}")
    for (kind, model, effort), attempts in sorted(groups.items()):
        results = {}
        for attempt in attempts:
            results.setdefault(attempt["job"], []).append(attempt["passed"])
        first = sum(passed[0] for passed in results.values())
        later = sum(any(passed) for passed in results.values()) - first
        seconds = statistics.median(attempt["seconds"] for attempt in attempts)
        tokens = statistics.median(attempt["tokens_out"] for attempt in attempts)
        say(f"{kind:12} {model:6} {effort:7} {len(results):5} {first:10} {later:6} {len(results) - first - later:8} "
            f"{seconds:8.0f} {tokens:11,.0f}")
    say("\nSeconds and tokens are the median of one attempt.")
