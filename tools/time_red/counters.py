"""What macOS counts for a program: instructions, processor time and memory. It still knows them right after the end."""
import ctypes
import dataclasses

FIELDS = ("user system idle_wakeups interrupt_wakeups pageins wired resident footprint start exit child_user child_system "
          "child_idle_wakeups child_interrupt_wakeups child_pageins child_elapsed disk_read disk_written qos_default "
          "qos_maintenance qos_background qos_utility qos_legacy qos_user_initiated qos_user_interactive billed_system "
          "serviced_system logical_writes max_footprint instructions cycles").split()


class Usage(ctypes.Structure):
    """rusage_info_v4, with room for what later versions add."""
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(name, ctypes.c_uint64) for name in FIELDS] + [("rest", ctypes.c_uint64 * 16)]


class Timebase(ctypes.Structure):
    _fields_ = [("numerator", ctypes.c_uint32), ("denominator", ctypes.c_uint32)]


PROC = ctypes.CDLL("/usr/lib/libproc.dylib")
TIMEBASE = Timebase()
ctypes.CDLL("/usr/lib/libSystem.dylib").mach_timebase_info(ctypes.byref(TIMEBASE))


@dataclasses.dataclass
class Counters:
    instructions: int = 0
    processor_ms: float = 0
    children_ms: float = 0  # programs that it started and that have ended, such as Git

    def __add__(self, other):
        return Counters(*(getattr(self, each.name) + getattr(other, each.name) for each in dataclasses.fields(self)))

    def __sub__(self, other):
        return Counters(*(getattr(self, each.name) - getattr(other, each.name) for each in dataclasses.fields(self)))


def read(pid):
    """The counters since the program's start, and the most memory it had, in MB."""
    usage = Usage()
    if PROC.proc_pid_rusage(pid, 4, ctypes.byref(usage)):
        raise SystemExit(f"can't read the counters of process {pid}")
    ms = TIMEBASE.numerator / TIMEBASE.denominator / 1e6
    counters = Counters(usage.instructions, (usage.user + usage.system) * ms, (usage.child_user + usage.child_system) * ms)
    return counters, usage.max_footprint / 1e6
