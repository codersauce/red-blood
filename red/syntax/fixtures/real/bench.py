#!/usr/bin/env python3
"""Measure user-visible typing, search, and picker latency through a PTY.

Examples:
    python3 scripts/interaction_bench.py typing
    python3 scripts/interaction_bench.py search --cycles 20 --delay-ms 10
    python3 scripts/interaction_bench.py picker --root ../codex \
        --file ../codex/codex-rs/tui/src/bottom_pane/chat_composer.rs \
        --query chat_composer.rs
    python3 scripts/interaction_bench.py signature --root ../codex \
        --file ../codex/codex-rs/tui/src/bottom_pane/chat_composer.rs
"""

import argparse
from collections import defaultdict
import fcntl
import json
import os
import re
from pathlib import Path
import pty
import struct
import subprocess
import sys
import tempfile
import termios
import threading
import time

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from perf_trace import STARTUP, TIMING


ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "target" / "release" / "red"


def percentile(samples, value):
    return samples[(len(samples) - 1) * value // 100]


def send_keys(master, keys, delay):
    for key in keys:
        os.write(master, bytes([key]))
        time.sleep(delay)


def run(args):
    binary = Path(args.binary).resolve()
    if not binary.is_file():
        raise SystemExit("build the release binary first: cargo build --locked --release")

    file_path = Path(args.file).resolve()
    root = Path(args.root).resolve()
    if not file_path.is_file():
        raise SystemExit(f"benchmark file does not exist: {file_path}")
    if not root.is_dir():
        raise SystemExit(f"benchmark root does not exist: {root}")

    with tempfile.TemporaryDirectory(prefix="red-interaction-perf-") as temp:
        temp = Path(temp)
        config_dir = temp / "red"
        config_dir.mkdir()
        log = temp / "red.log"
        signature_events = temp / "signature-events.jsonl"
        config_text = (
            f"log_file = {json.dumps(str(log))}\n"
            "show_whats_new = false\nfetch_release_notes = false\n"
        )
        typing = args.scenario in ("typing", "signature")
        if typing:
            # The saved copy verifies that both editing models applied the workload.
            original = file_path.read_bytes()
            file_path = temp / file_path.name
            file_path.write_bytes(original)
        if args.scenario == "signature":
            server_args = [
                str(ROOT / "tests" / "fixtures" / "signature_help_lsp.py"),
                str(signature_events),
            ]
            config_text += (
                "disable_ai = true\n"
                "[completion]\nauto_trigger = false\nbuffer_words = false\n"
                "[signature_help]\ndebounce_ms = 120\n"
                "[lsp.servers.rust]\n"
                f"command = {json.dumps(sys.executable)}\n"
                f"args = {json.dumps(server_args)}\n"
                'language_id = "rust"\nfile_extensions = ["rs"]\nroot_markers = []\n'
            )
        (config_dir / "config.toml").write_text(config_text, encoding="utf-8")

        master, slave = pty.openpty()
        fcntl.ioctl(
            slave,
            termios.TIOCSWINSZ,
            struct.pack("HHHH", args.rows, args.cols, 0, 0),
        )
        argv = [
            str(binary),
            "--root",
            str(root),
            "--config-override",
            "lsp.enabled = true" if args.scenario == "signature" else "lsp.enabled = false",
        ]
        for override in args.config_override:
            argv.extend(["--config-override", override])
        if typing:
            argv.extend(["--config-override", "formatting.on_save=false"])
        argv.append(str(file_path))

        launched = time.monotonic()
        process = subprocess.Popen(
            argv,
            stdin=slave,
            stdout=slave,
            stderr=subprocess.DEVNULL,
            env=dict(os.environ, RED_PERF="trace", XDG_CONFIG_HOME=str(temp)),
            close_fds=True,
        )
        os.close(slave)
        drained = [0]
        await_signature = threading.Event()
        painted_signature = threading.Event()

        def drain():
            tail = b""
            while True:
                try:
                    data = os.read(master, 1 << 20)
                except OSError:
                    return
                if not data:
                    return
                drained[0] += len(data)
                if await_signature.is_set() and not painted_signature.is_set():
                    tail = (tail + data)[-65536:]
                    visible = re.sub(rb"\x1b\[[0-?]*[ -/]*[@-~]", b"", tail)
                    if b"fn outer(" in visible and b"y: f32" in visible:
                        painted_signature.set()

        threading.Thread(target=drain, daemon=True).start()

        deadline = launched + args.startup_timeout
        while time.monotonic() < deadline:
            if log.exists() and STARTUP.search(log.read_text(
                encoding="utf-8", errors="replace"
            )):
                break
            if process.poll() is not None:
                raise SystemExit(f"editor exited before first paint: {process.returncode}")
            time.sleep(0.02)
        else:
            process.kill()
            process.wait(timeout=5)
            raise SystemExit(
                f"editor did not produce a first frame within {args.startup_timeout:g}s"
            )

        first_paint_ms = (time.monotonic() - launched) * 1000
        time.sleep(0.4)
        if args.scenario != "signature":
            os.write(master, b"100j")
            time.sleep(0.25)
        if args.scenario == "signature":
            deadline = time.monotonic() + args.startup_timeout
            while time.monotonic() < deadline:
                if signature_events.exists() and (
                    '"method": "initialized"'
                    in signature_events.read_text(encoding="utf-8", errors="replace")
                ):
                    break
                if process.poll() is not None:
                    raise SystemExit("editor exited before signature server initialized")
                time.sleep(0.02)
            else:
                process.kill()
                process.wait(timeout=5)
                raise SystemExit("signature benchmark server did not initialize")
            await_signature.set()
            os.write(master, b"ggiouter(")
            deadline = time.monotonic() + args.startup_timeout
            while time.monotonic() < deadline:
                if signature_events.exists() and (
                    '"method": "textDocument/signatureHelp"'
                    in signature_events.read_text(encoding="utf-8", errors="replace")
                ):
                    break
                time.sleep(0.02)
            else:
                process.kill()
                process.wait(timeout=5)
                raise SystemExit("signature benchmark did not request parameter help")
            if not painted_signature.wait(timeout=args.startup_timeout):
                process.kill()
                process.wait(timeout=5)
                raise SystemExit("signature benchmark received no painted parameter label")
        if args.scenario == "typing" and args.typing_context != "source":
            if args.typing_context == "heading":
                position = b"0f 8l"
