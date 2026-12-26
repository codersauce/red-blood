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
