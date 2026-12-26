# red-blood, beta 1

This is red, ported from Rust to Blood. It does what Rust red does, except for two things that aren't ported yet: terminals inside of red, and Flare. Red says so when it starts.

It runs on macOS 15 or newer with an Apple processor, and on Linux with glibc 2.34 or newer, on x86-64 (with AVX2, so from about 2013 on) and on arm64.

**Install it** with `install.sh` and this archive, or copy `red-blood` to a folder in your `PATH`. The licences of everything that's in it are in `licenses`.

**It never touches your red.** The program is called `red-blood`, and it has a folder of its own, `~/.config/red-blood`. The first time it starts, it copies your settings, themes and single-file plugins there. Sessions, histories, plugin packages and language packs stay with your red, so you install packages and packs again. The message at the first start says how, and names up to three of each kind. It doesn't look for updates.

**Remove it** by deleting the program and `~/.config/red-blood`. That folder also has the sessions with text you haven't saved, so look there first.
