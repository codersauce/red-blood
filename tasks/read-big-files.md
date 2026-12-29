# Room for the whole file from the start

`read_to_end` in `red/system/file_io.blood` gives files up to 256 MB all their room at once (`FIRST_ROOM`), because since Blood 0.0.25 a buffer that grows keeps the memory that it grew out of. The entry in `BUGS.md` has the reason and the numbers.

## Measured

M3 Max, alone, five rounds in turns, 2026-12-28: 7cea2354 against c904247b, both with Blood 0.0.25. Above 1.00, the bigger room is better.

| | Instructions | Time | Most memory, MB | With 0.0.22 |
|---|---|---|---|---|
| Start with a text file | 1.00 (1.00 to 1.01) | 0.95 (0.86 to 1.06) | 18 → 18 | 18 |
| Start with 60 MB of text | 1.03 (1.03 to 1.03) | 1.02 (1.00 to 1.03) | **321 → 271** | 271 |
| Start with 300 MB of text | 1.07 (1.06 to 1.08) | 1.07 (1.04 to 1.16) | **1,792 → 1,570** | not measured |
| Jump around in 60 MB of text | 1.00 (1.00 to 1.00) | 0.99 (0.81 to 1.08) | **448 → 397** | 397 |
| Save the session twice with 60 MB of text | 1.00 (1.00 to 1.00) | 0.99 (0.84 to 1.11) | **819 → 769** | 769 |

- **Up to 256 MB,** the memory is the same as with 0.0.22 again.
- **300 MB still grow once,** from 256 to 512 MB, so some of the additional memory stays there.
- **The start with a text file** was measured first, right after the build, at a load of 14 to 16. Its time says little, but its instructions are the same. **Measured again** with the finished programs, 85945c8a against e703b840, alone, 15 rounds: time 0.99 (0.86 to 1.12), and 1.01 (0.86 to 1.08) for the second start. So small files start as fast as before.

## Linux

**Unused room takes no memory there either, so `FIRST_ROOM` stays at 256 MB.** The program below ran twice in the container of 85945c8a's complete round (x86-64, Blood 0.0.25):

| Command | `VmHWM`, the most memory |
|---|---|
| `./room four 256` | 1.8 and 1.6 MB |
| `./room sixty 256` | 60.3 MB both times |
| `./room sixty 16` | 93.1 and 93.0 MB, so growing costs memory there too |

On the user's Mac, the finished program needs at most 262 MB to open a 60 MB file. It was 310 to 311 with the eleventh package and 263 with the tenth.

## How Linux was checked

On macOS, unused room takes no memory: with 256 MB of room, a tiny file leaves the program at 1.5 MB. Linux should do the same, because it only hands out memory that gets written to. This program shows it.

`main.blood`:

```blood
namespace app

/// app FILE MB: reads FILE into a buffer with room for MB megabytes, as red does, and prints how much memory it takes.
pub fn main() needs { std.sys.Stdio, std.sys.Fs, std.sys.Env } fails { std.sys.IoError, std.Malformed } {
    let file = std.sys.Fs.open_os(std.path.OsPath.from_str(std.sys.Env.arg(0) ?? "missing"), .ReadNonBlock)?
    defer std.sys.Fs.close_quiet(move file)
    let room = if std.sys.Env.arg(1) == .Some("256") { 256u64 } else { 16 }
    let contents = std.bytes.Bytes.with_capacity(room * 1024 * 1024 + std.sys.READ_SPARE)
    while std.sys.Fs.read_some_max(file, mut contents, std.u64.MAX)? > 0 {}
    std.sys.Stdio.write_out("room $room MB, read ${contents.len()} bytes, room now ${contents.cap()}\n")?
    for line in std.sys.Fs.read_text("/proc/self/status")?.lines() {
        if line.starts_with("VmHWM") || line.starts_with("VmRSS") { std.sys.Stdio.write_out("$line\n")? }
    }
}
```

In an empty folder outside of the checkout, with Blood 0.0.25:

```sh
blood new app && cp main.blood app/ && (cd app && blood build --release -o ../room)
printf text > four; head -c 60000000 /dev/zero | tr '\0' a > sixty
./room four 256; ./room sixty 256; ./room sixty 16
```

| Command | What would be right on Linux | macOS, most memory |
|---|---|---|
| `./room four 256` | `VmHWM` and `VmRSS` of a few MB, far below 256 | 1.5 MB |
| `./room sixty 256` | about 60 MB more than the first | 62 MB |
| `./room sixty 16` | shows whether growing costs memory there too: about the same as the second if not, up to 48 MB more if so | 112 MB |

On macOS the program ends with an error after its first line, because there's no `/proc`. The numbers there are from `/usr/bin/time -l`.
