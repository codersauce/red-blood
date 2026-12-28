#!/usr/bin/env python3
"""The model behind Flare for `tools/check-flare`, which lets red run it as a real program. It never talks to anyone but red.

With `app-server` it speaks as Codex, otherwise as Claude Code. $HOME/answers.json says what it answers, one after the other,
also if red starts it again in between:

    [{"says": [">do window.split_vertical\n", "Done."], "pause": 0.5, "then": "done"}]

`pause` comes before each part. `then` is "done", "ends" (the program is gone in the middle), "silent" (it never finishes),
"deaf" (it doesn't stop either) or "nonsense" (lines that nobody understands, and then the end of the answer). `after` names a
file in $HOME that it waits for first. In a text, `{@shell}` stands for the handle of the window with that terminal.

$HOME/flare.log gets one JSON line for each thing that happens: starts, asks, says, stops, ends. As the agent in red's agent
window it notes what red tells it, and tries to read the terminals that $HOME/reads.json names. It ends when red closes the
input, and after ten minutes at the latest.
"""
import json
import os
import re
import signal
import sys
import threading
import time

HOME = os.environ["HOME"]
CODEX = "app-server" in sys.argv
WRITING = threading.Lock()


def note(**what):
    with WRITING, open(os.path.join(HOME, "flare.log"), "a") as file:
        file.write(json.dumps({"pid": os.getpid(), "at": time.time(), **what}) + "\n")


def noted(word):
    with open(os.path.join(HOME, "flare.log")) as file:
        return sum(word in json.loads(line) for line in file)


def read(name, otherwise):
    try:
        with open(os.path.join(HOME, name)) as file:
            return json.load(file)
    except FileNotFoundError:
        return otherwise


def send(message):
    with WRITING:
        print(json.dumps(message), flush=True)


def with_handles(text, question):
    windows = dict((name, handle) for handle, name in re.findall(r'^- (w\d+): \w+ "([^"]*)"', question, re.M))
    return re.sub(r"\{([^{}]+)\}", lambda found: windows.get(found[1], found[0]), text)


class Turn:
    """One answer, which red can stop."""

    def __init__(self, question, number):
        self.question, self.number, self.stopped, self.deaf, self.over = question, number, threading.Event(), False, False
        self.ending = threading.Lock()
        answers = read("answers.json", [])
        self.plan = answers[number] if number < len(answers) else {"says": ["Yes."]}
        threading.Thread(target=self.run, daemon=True).start()

    def run(self):
        plan, then = self.plan, self.plan.get("then", "done")
        self.deaf = then == "deaf"
        if CODEX:
            send({"method": "turn/started", "params": {"threadId": "thread", "turn": {"id": "turn"}}})
        while "after" in plan and not os.path.exists(os.path.join(HOME, plan["after"])):
            if self.stopped.wait(0.001):
                return
        for part in plan["says"]:
            if self.stopped.wait(plan.get("pause", 0)):
                return
            self.say(with_handles(part, self.question))
        note(says=self.number)
        if then == "ends":
            time.sleep(0.2)
            note(ends="in the middle")
            os._exit(1)
        if then in ("silent", "deaf"):
            return
        if then == "nonsense":
            with WRITING:
                print('this is no JSON\n{"type":\n[1, 2]\n"text"\n{"type": 7, "event": "?"}\n{}', flush=True)
        self.finish("completed")

    def say(self, text):
        if CODEX:
            send({"method": "item/agentMessage/delta", "params": {"threadId": "thread", "turnId": "turn", "itemId": "item", "delta": text}})
        else:
            send({"type": "stream_event", "event": {"type": "content_block_delta", "delta": {"type": "text_delta", "text": text}}})

    def ends_now(self):
        """True for the first one who asks. A stop can come just as the answer ends, and a turn only ends once."""
        with self.ending:
            first, self.over = not self.over, True
        return first

    def finish(self, status):
        if status == "completed" and not self.ends_now():
            return
        if CODEX:
            if status == "completed":
                send({"method": "item/completed", "params": {"threadId": "thread", "item": {"type": "agentMessage", "id": "item"}}})
            send({"method": "turn/completed", "params": {"threadId": "thread", "turn": {"id": "turn", "status": status}}})
        else:
            send({"type": "result", "is_error": status != "completed", "result": ""})

    def stop(self):
        if self.over:  # Red also stops a Codex that has already answered.
            return False
        note(stops=self.number)
        if self.deaf or not self.ends_now():
            return False
        self.stopped.set()
        return True


def claude(message, turn):
    if message.get("type") == "control_request":
        if message["request"]["subtype"] == "initialize":
            send({"type": "control_response", "response": {"subtype": "success", "request_id": message["request_id"]}})
        elif turn and turn.stop():
            send({"type": "control_response", "response": {
                "subtype": "success", "request_id": message["request_id"], "response": {"cancelled": []}}})
            turn.finish("interrupted")
        return turn
    question = message["message"]["content"]
    note(asks=question)
    return Turn(question, noted("asks") - 1)


ANSWERS = {
    "initialize": {"userAgent": "codex/0.0.0 (stand-in)"},
    "account/read": {"account": {"type": "stand-in"}},
    "config/read": {"config": {"mcp_servers": {}}},
    "configRequirements/read": {"requirements": None},
    "thread/start": {"thread": {"id": "thread"}, "approvalPolicy": "on-request", "sandbox": {"type": "workspaceWrite"}},
    "turn/start": {"turn": {"id": "turn"}},
    "turn/interrupt": {},
    "model/list": {"data": [], "nextCursor": None},
}


class Agent:
    """The one in the agent window: it notes what it's told, reads the terminals in reads.json and says that it's done."""

    def __init__(self, told):
        note(agent_told=told)
        self.names = read("reads.json", [])
        self.next()

    def next(self, answer=None):
        if answer:
            text = json.dumps(answer.get("result", answer.get("error")))
            note(agent_read=self.name, answer=text)
        if self.names:
            self.name = self.names.pop(0)
            send({"id": 1000 + len(self.names), "method": "item/tool/call", "params": {
                "threadId": "thread", "turnId": "turn", "callId": f"call-{len(self.names)}", "tool": "read_terminal",
                "arguments": {"terminal": self.name}}})
            return
        send({"method": "item/agentMessage/delta", "params": {
            "threadId": "thread", "turnId": "turn", "itemId": "item", "delta": "Agent done."}})
        send({"method": "turn/completed", "params": {"threadId": "thread", "turn": {"id": "turn", "status": "completed"}}})


def codex(message, turn, state):
    method = message.get("method")
    if method is None:
        if "agent" in state:
            state["agent"].next(message)
        return turn
    if "id" not in message:
        return turn
    if method == "thread/start":
        state["flare"] = message["params"].get("serviceName") == "red-guide"
    if method in ANSWERS:
        send({"id": message["id"], "result": ANSWERS[method]})
    else:
        send({"id": message["id"], "error": {"code": -32601, "message": "the stand-in doesn't know this"}})
    if method == "turn/interrupt" and turn and turn.stop():
        turn.finish("interrupted")
    if method == "turn/start":
        told = "\n".join(item.get("text", "") for item in message["params"]["input"])
        if not state["flare"]:
            state["agent"] = Agent(told)
            return turn
        note(asks=told)
        return Turn(told, noted("asks") - 1)
    return turn


def main():
    signal.alarm(600)
    if "--version" in sys.argv:
        print("codex-cli 9.0.0" if CODEX or "codex" in sys.argv[0] else "9.0.0 (Claude Code)")
        return
    note(starts=sys.argv[1:])
    turn, state = None, {"flare": False}
    for line in sys.stdin:
        message = json.loads(line)
        turn = codex(message, turn, state) if CODEX else claude(message, turn)
    note(ends="with red")


main()
