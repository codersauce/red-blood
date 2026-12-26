"""A noisy program for a terminal inside of red, like a build that says a lot.

    printer.py steady    30 lines every 10 ms, for a minute. Rust red can take in about 70 on an M3 Max, so nothing piles up
    printer.py 20        20 megabytes, as fast as the terminal takes them, and then the sign that they're done
"""
import sys
import time

DONE = "\u00a7"  # nothing else in these scenarios shows it
LINE = "\x1b[32m   Compiling\x1b[0m part {0:07} of the project, with \x1b[1;33mwarning {0:07}\x1b[0m: the value is never read\r\n"


def steady():
    began = time.perf_counter()
    for tick in range(6000):
        write("".join(LINE.format(tick * 30 + number) for number in range(30)))
        time.sleep(max(0, began + (tick + 1) / 100 - time.perf_counter()))


def at_once(megabytes):
    part = "".join(LINE.format(number) for number in range(1000))
    for _ in range(round(megabytes * 1e6 / len(part))):
        write(part)
    write(DONE + "\r\n")
    time.sleep(60)  # a program that has ended would freeze its window


def write(text):
    sys.stdout.write(text)
    sys.stdout.flush()


if __name__ == "__main__":
    steady() if sys.argv[1] == "steady" else at_once(float(sys.argv[1]))
