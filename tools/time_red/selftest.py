"""Shows that the measurement works: a program against itself comes out as 1.00, and a delay put in on purpose shows up."""
import subprocess
import tempfile
from pathlib import Path

from . import board

# Every write to the terminal takes a millisecond longer, and works during it.
DELAY = """
#include <sys/uio.h>
#include <time.h>
#include <unistd.h>
static void wait_a_little(int file) {
    if (!isatty(file)) return;
    unsigned long long end = clock_gettime_nsec_np(CLOCK_UPTIME_RAW) + 1000000;
    while (clock_gettime_nsec_np(CLOCK_UPTIME_RAW) < end) {}
}
static ssize_t slow_write(int file, const void *bytes, size_t size) { wait_a_little(file); return write(file, bytes, size); }
static ssize_t slow_writev(int file, const struct iovec *parts, int count) { wait_a_little(file); return writev(file, parts, count); }
#define REPLACE(new, old) __attribute__((used, section("__DATA,__interpose"))) static const void *old##_pair[] = {new, old};
REPLACE(slow_write, write)
REPLACE(slow_writev, writev)
"""


def run(binary, names, rounds, at_once):
    with tempfile.TemporaryDirectory() as folder:
        source, library = Path(folder, "delay.c"), Path(folder, "delay.dylib")
        source.write_text(DELAY)
        subprocess.run(["cc", "-O1", "-dynamiclib", "-o", library, source], check=True)
        print("The same program twice. Everything should be 1.00:")
        board.report(board.compare(binary, binary, names, rounds, at_once=at_once))
        print("The second one with a millisecond more for each write to the terminal. Everything should be below 1.00:")
        board.report(board.compare(binary, binary, names, rounds, {"DYLD_INSERT_LIBRARIES": str(library)}, at_once))
