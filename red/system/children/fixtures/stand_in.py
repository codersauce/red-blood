#!/usr/bin/env python3
"""A program that misbehaves in one chosen way, for the tests of red/system/children.

    stand_in.py PIDS STEP...

It runs the steps in order and then ends with status 0. PIDS is a file that gets one line per process: "me PID" or
"child PID". A test can so check that exactly these are gone. Each process ends by itself after a minute at the latest.

    echo            copy the input to the output until the input ends
    count           read all input, then print how many bytes it had
    text=T error=T  write T to the output or the errors, with \\n and \\r for line ends
    flood=N         write N bytes to the output and N to the errors, by turns
    frame=N         write a message with a Content-Length header and a body of N bytes
    cut=N           the same, but stop in the middle of the body
    close-output close-errors close-input
    ignore          ignore SIGINT and SIGTERM from now on
    polite          on SIGINT, write "bye" and end with status 7
    child           leave a child behind that holds the output and errors open
    quiet-child     leave a child behind that holds nothing open
    stubborn-child  like child, but it ignores SIGINT and SIGTERM
    outsider        leave a child behind in a session of its own that holds the output open
    move-to-parent  move to the process group of the parent
    wait=MS sleep   wait some milliseconds, or until somebody stops it
    exit=N kill=N   end with a status or a signal
    print-signals   print which signals are blocked or ignored
    print-files     print the numbers of all open files
    print-group     print "own" if this process leads a process group, else "shared"
    print-session   print "own" if this process leads a session, else "shared"
"""
import os
import signal
import sys
import time

LIMIT = 60


def main():
    pids, steps = sys.argv[1], sys.argv[2:]
    signal.alarm(LIMIT)
    note(pids, "me", os.getpid())
    for step in steps:
        name, _, value = step.partition("=")
        run(pids, name, value)


def run(pids, name, value):
    if name == "echo":
        while part := os.read(0, 65536):
            write(1, part)
    elif name == "count":
        total = 0
        while part := os.read(0, 65536):
            total += len(part)
        write(1, b"%d" % total)
    elif name in ("text", "error"):
        write(1 if name == "text" else 2, value.replace("\\n", "\n").replace("\\r", "\r").encode())
    elif name == "flood":
        left = int(value)
        while left:
            size = min(left, 65536)
            write(1, b"o" * size)
            write(2, b"e" * size)
            left -= size
    elif name in ("frame", "cut"):
        size = int(value)
        write(1, b"Content-Length: %d\r\n\r\n" % size + b"x" * (size if name == "frame" else size // 2))
    elif name.startswith("close-"):
        os.close(("input", "output", "errors").index(name[len("close-"):]))
    elif name == "ignore":
        ignore()
    elif name == "polite":
        signal.signal(signal.SIGINT, lambda *_: (write(1, b"bye"), os._exit(7)))
    elif name in ("child", "quiet-child", "stubborn-child", "outsider"):
        leave_child(pids, name)
    elif name == "move-to-parent":
        os.setpgid(0, os.getpgid(os.getppid()))
    elif name == "wait":
        time.sleep(int(value) / 1000)
    elif name == "sleep":
        time.sleep(LIMIT)
    elif name == "exit":
        os._exit(int(value))
    elif name == "kill":
        signal.signal(int(value), signal.SIG_DFL) if int(value) != signal.SIGKILL else None
        os.kill(os.getpid(), int(value))
    elif name == "print-signals":
        # Python itself ignores SIGPIPE and SIGXFSZ. SIGHUP and the real-time signals can be ignored before red starts,
        # by nohup or a container, and programs inherit that. red changes neither.
        blocked = sorted(int(number) for number in signal.pthread_sigmask(signal.SIG_BLOCK, []))
        ignored = [int(n) for n in signal.valid_signals() if n < 32 and signal.getsignal(n) == signal.SIG_IGN]
        write(1, f"blocked {blocked} ignored {sorted(set(ignored) - {signal.SIGPIPE, signal.SIGXFSZ, signal.SIGHUP})}\n".encode())
    elif name == "print-files":
        write(1, " ".join(str(number) for number in range(256) if is_open(number)).encode())
    elif name == "print-group":
        write(1, b"own" if os.getpgrp() == os.getpid() else b"shared")
    elif name == "print-session":
        write(1, b"own" if os.getsid(0) == os.getpid() else b"shared")
    else:
        sys.exit(f"stand_in.py: unknown step {name}")


def leave_child(pids, kind):
    ready, tell = os.pipe()
    child = os.fork()
    if child:
        os.close(tell)
        os.read(ready, 1)  # until the child has set itself up
        os.close(ready)
        note(pids, "child", child)
        return
    signal.alarm(LIMIT)
    os.close(ready)
    if kind == "outsider":
        os.setsid()
    if kind == "stubborn-child":
        ignore()
    else:
        signal.signal(signal.SIGINT, signal.SIG_DFL)
    if kind == "quiet-child":
        for number in (0, 1, 2):
            os.close(number)
    os.write(tell, b"1")
    os.close(tell)
    time.sleep(LIMIT)
    os._exit(0)


def ignore():
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    signal.signal(signal.SIGTERM, signal.SIG_IGN)


def is_open(number):
    try:
        os.fstat(number)
        return True
    except OSError:
        return False


def note(pids, who, number):
    with open(pids, "a", encoding="utf-8") as file:
        file.write(f"{who} {number}\n")


def write(number, data):
    while data:
        data = data[os.write(number, data):]


main()
