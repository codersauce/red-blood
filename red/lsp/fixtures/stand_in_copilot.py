#!/usr/bin/env python3
"""Plays Copilot's program for tools/check-editor.

    stand_in_copilot.py LOG

It suggests "together" after any text, and "SOLO-CODE" is the code of its sign-in. LOG gets one line per message: the
method, or "answer" for the answer to a question. The first line is the process id. It ends by itself after a minute at
the latest.
"""
import json
import os
import signal
import sys

FINISH, TAKEN = "github.copilot.finishDeviceFlow", "github.copilot.didAcceptCompletionItem"


def read():
    size = 0
    while line := sys.stdin.buffer.readline().strip():
        name, _, value = line.partition(b":")
        if name.lower() == b"content-length":
            size = int(value)
    return json.loads(sys.stdin.buffer.read(size)) if size else None


def send(**message):
    body = json.dumps({"jsonrpc": "2.0", **message}).encode()
    sys.stdout.buffer.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
    sys.stdout.buffer.flush()


def note(text):
    with open(sys.argv[1], "a") as log:
        log.write(text + "\n")


signal.alarm(60)
note(str(os.getpid()))
while message := read():
    method = message.get("method", "answer")
    note(message["params"]["command"] if method == "workspace/executeCommand" else method)
    if method == "textDocument/inlineCompletion":
        send(id=message["id"], result={"items": [{"insertText": "together", "command": {"command": TAKEN}}]})
    elif method == "signIn":
        send(id=message["id"], result={"userCode": "SOLO-CODE", "command": {"command": FINISH}})
    elif "id" in message and "method" in message:
        send(id=message["id"], result={"capabilities": {}} if method == "initialize" else None)
note("end")
