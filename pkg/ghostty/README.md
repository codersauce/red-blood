# ghostty

A terminal without a window: it takes what a program prints, keeps the screen and the history, and turns keys, the mouse and pastes into bytes. The work is done by [libghostty-vt 1.0.1](library.txt), the library that red's Rust version uses. The example is at the top of [ghostty.blood](ghostty.blood).

- **Fetch the library first:** `pkg/ghostty/fetch-library pkg/ghostty/lib`. macOS gets the finished one of the release, Linux builds it with Zig 0.17.1. Git ignores `lib/`.
- **One handle:** a `Terminal` owns everything that belongs to it, and the compiler finds a missing `close`.
- **C never calls Blood.** What a program asks for waits in a list until `take_events`.
- **Only numbers and bytes cross over.** The files in `c/` fill Ghostty's structs, so the C compiler checks them against Ghostty's headers.

| Check | What it shows |
|---|---|
| `blood test pkg/ghostty` | Each function once, and what Ghostty refuses |
| `blood test --asan pkg/ghostty` | The same with the address sanitizer |
| `pkg/ghostty/check-memory` | 1,500 terminals with random input: no bad access and no leak in the C files |

## Licences

The finished library contains more than Ghostty, and `tools/package` puts all these texts into the archive. They ask to be named, and nothing else. macOS and both Linux libraries contain the same.

| In the library | Used for | Licence |
|---|---|---|
| [Ghostty](licenses/ghostty/) | The terminal | MIT |
| [Highway](licenses/highway/) | Fast searching and decoding | Apache 2.0 or BSD |
| [simdutf](licenses/simdutf/), with [a part of PyTorch](licenses/simdutf/LICENSE-PYTORCH) | UTF-8 and base64 | Apache 2.0 or MIT, BSD |
| [Wuffs](licenses/wuffs/) | Compressed pictures | Apache 2.0 or MIT |
| [uucode](licenses/uucode/), with Unicode's tables | Widths and joined characters | MIT, Unicode |
| [Zig](licenses/zig/), with parts of [musl](licenses/musl/), [Go](licenses/go/) and [LLVM](licenses/llvm/) | Zig's standard library and arithmetic | MIT, BSD, Apache 2.0 |
| [X11's rgb.txt](licenses/x11-rgb/) | Names of colors | MIT |
| [foot](licenses/foot/) | The table of keys | MIT |

**For a new version, do this again.** `deps/libghostty-vt-third-party.json` in the source archive names what's `linked`, with the folders of the licences. It leaves out Zig and what Ghostty copied into its own files: `llvm-dwarfdump --debug-line` lists Zig's files in the library, and their first lines say where they come from.
