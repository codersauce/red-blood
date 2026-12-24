#!/usr/bin/env python3
"""A small language server for red/lsp/live_tests.blood, which runs it as a real program.

    stand_in_server.py LOG [HABIT...]

It keeps the texts of open files from the changes it gets, and answers from them:

    hover              the word at the position
    documentSymbol     the whole text, as the name of one symbol
    completion         always "standing"
    references         as many places as the line number says
    foldingRange       ends the program with status 3, without an answer
    diagnostics        one for each line with "bad", after each open and change

LOG gets one line per message: the method, or "answer" for the answer to a question. After didChangeWatchedFiles come the
files, such as "deleted:a.zz". The first line is the process id.
Habits: "noisy" writes to the errors, "deaf" stops reading after the first file is open, "stubborn" ignores shutdown and
signals, "late" does nothing as long as there is a file LOG.wait, and "busy" reports progress from the first file on until a
file changes. It ends by itself after a minute at the latest.
"""
import json
import os
import re
import signal
import sys
import time

LOG, HABITS = sys.argv[1], sys.argv[2:]


def read():
    size = 0
    while line := sys.stdin.buffer.readline().strip():
        name, _, value = line.partition(b":")
        if name.lower() == b"content-length":
            size = int(value)
    return json.loads(sys.stdin.buffer.read(size)) if size else None


def send(**message):
    body = json.dumps({"jsonrpc": "2.0", **message}, ensure_ascii=False).encode()
    sys.stdout.buffer.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
    sys.stdout.buffer.flush()


def note(text):
    with open(LOG, "a") as log:
        log.write(text + "\n")


def offset(text, position):
    """Where a position is in the text. Positions count UTF-16 units."""
    lines = text.split("\n")
    line = lines[position["line"]].encode("utf-16-le")
    before = len(line[: position["character"] * 2].decode("utf-16-le"))
    return sum(len(line) + 1 for line in lines[: position["line"]]) + before


def change(text, changes):
    for part in changes:
        if "range" in part:
            start, end = (offset(text, part["range"][at]) for at in ("start", "end"))
            text = text[:start] + part["text"] + text[end:]
        else:
            text = part["text"]
    return text


def place(line, start, end):
    return {"start": {"line": line, "character": start}, "end": {"line": line, "character": end}}


def publish(document, text):
    found = [
        {"range": place(number, 0, 3), "severity": 1, "message": line}
        for number, line in enumerate(text.split("\n")) if "bad" in line
    ]
    send(method="textDocument/publishDiagnostics",
         params={"uri": document["uri"], "version": document["version"], "diagnostics": found})


def progress(**value):
    send(method="$/progress", params={"token": "work", "value": value})


def answer(method, params, texts):
    if method == "initialize":
        return {"capabilities": {
            "textDocumentSync": 2, "hoverProvider": True, "documentSymbolProvider": True, "referencesProvider": True,
            "foldingRangeProvider": True, "completionProvider": {}}}
    if method == "shutdown":
        return None
    uri = params["textDocument"]["uri"]
    text = texts.get(uri, "")
    if method == "textDocument/hover":
        at = offset(text, params["position"])
        words = [word.group() for word in re.finditer(r"\w+", text) if word.start() <= at < word.end()]
        return {"contents": words[0] if words else ""}
    if method == "textDocument/documentSymbol":
        lines = text.count("\n") + 1
        return [{"name": text, "kind": 1, "range": place(lines, 0, 0), "selectionRange": place(lines, 0, 0)}]
    if method == "textDocument/completion":
        return [{"label": "standing"}]
    if method == "textDocument/references":
        return [{"uri": uri, "range": place(line, 0, 1)} for line in range(params["position"]["line"])]
    if method == "textDocument/foldingRange":
        os._exit(3)


def main():
    signal.alarm(60)
    note(str(os.getpid()))
    if "stubborn" in HABITS:
        signal.signal(signal.SIGINT, signal.SIG_IGN)
        signal.signal(signal.SIGTERM, signal.SIG_IGN)
    while "late" in HABITS and os.path.exists(LOG + ".wait"):
        time.sleep(0.02)
    texts = {}
    while (message := read()) is not None:
        method, params = message.get("method"), message.get("params") or {}
        changes = params.get("changes", []) if method == "workspace/didChangeWatchedFiles" else []
        kinds = ["", "created", "changed", "deleted"]
        note(" ".join([method or "answer", *(f"{kinds[one['type']]}:{one['uri'].rsplit('/', 1)[1]}" for one in changes)]))
        if method == "textDocument/didOpen":
            document = params["textDocument"]
            texts[document["uri"]] = document["text"]
            publish(document, document["text"])
            if "noisy" in HABITS:
                sys.stderr.write("error: only for the log\nfatal: the stand-in says hello\n")
                sys.stderr.flush()
            if "busy" in HABITS:
                progress(kind="begin", title="Indexing", percentage=0)
            if "deaf" in HABITS:
                time.sleep(60)
        elif method == "textDocument/didChange":
            document = params["textDocument"]
            texts[document["uri"]] = change(texts[document["uri"]], params["contentChanges"])
            publish(document, texts[document["uri"]])
            if "busy" in HABITS:
                progress(kind="end", message="done")
        elif method == "exit":
            if "stubborn" not in HABITS:
                break
        elif "id" in message and method:
            if method == "shutdown" and "stubborn" in HABITS:
                continue
            send(id=message["id"], result=answer(method, params, texts))
    if "stubborn" in HABITS:
        time.sleep(60)


main()
