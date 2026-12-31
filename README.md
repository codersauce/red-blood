# red-blood

[Red](https://github.com/codersauce/red), the Vim-style editor for your terminal, ported from Rust to [Blood](https://github.com/anomalyco/blood).

Someone on X said I had to rewrite it in Blood. I'd already started.

**This is a beta.** I use it every day, but there's no release to download yet. If you just want the editor, get Red: `brew install codersauce/tap/red`.

## What works

Editing, search, language servers, Git, Lua plugins, themes, Markdown with images, terminals, sessions that survive a crash, Flare, and Codex and Claude Code in the agent pane. Helix mode and Mermaid diagrams have just arrived.

**Not here:** Revide, the desktop version, stays in Rust. So do Windows and Intel Macs.

## How it's checked

The port replays recordings of the Rust editor: same keys, same files, same screen. Where the two differ on purpose, [PLAN.md](PLAN.md) and [BUGS.md](BUGS.md) say why.

## Is it faster?

Not yet. On 29 December both took about the same time overall. Blood was ahead at scrolling and searching, Rust at starting up. [SPEED.md](SPEED.md) has every number.

## Build it

You need macOS 15 on Apple silicon, or Linux with glibc 2.34, plus Blood 0.0.28 and Clang 16 or newer. On Linux, the terminal library also needs Zig 0.17.1.

```sh
git clone https://github.com/codersauce/red-blood
cd red-blood
pkg/ghostty/fetch-library pkg/ghostty/lib
export BLOOD_PKG_CACHE=$(tools/blood-packages)
blood build red.main --release --lto thin -o red-blood
./red-blood
```

It keeps its settings in `~/.config/red-blood`, so it can sit next to your normal Red.

## The other files

The notes are working notes: plans, open questions and bugs, as we wrote them. Codex and Claude wrote most of the code.

MIT licensed, like Red. Licences of everything it includes are in [`licenses`](licenses), in [`third_party`](third_party) and next to the packages in [`pkg`](pkg).
