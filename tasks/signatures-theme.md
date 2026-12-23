model: ada
effort: high
kind: signatures
write: red/theme/
write: red/assets/
check: blood check && blood lint red/theme red/assets

# Declare red's assets and themes in Blood

Write every type and function signature of two packages, so that other workers can fill in the bodies file by file. The Rust is in `rust/red/src`. "Architecture" and "Which Blood files each big Rust file becomes" in `PLAN.md` decide the packages and files.

**`red.assets`**

- `kinds` 1, `resolve` 288 and 624, and `bundled` 321 from `assets.rs`. The part from 406 on (listing and ejecting files) belongs to a later phase and stays out, except for helpers that `resolve` needs. The Husk declarations are out of scope for good.
- The bundled files are in `red/assets/bundled/` and get linked in with `pkg/embed`. Read its README. Set up the generated C file, the package's `ffi` entry and an index that opens once. Think about who owns the index and its cache, because the editor needs bundled files at any moment.
- `config_dir` reads environment variables. In Blood that needs a capability, so decide where it's asked: once at startup is better than all over the program.

**`red.theme`**

- `color`, `layout` and `surface` from the files of the same name.
- `theme` 1, `resolve` 345, `scopes` 544 and `style` 613 from `theme/mod.rs`.
- `vscode/import` 1, `vscode/ui_styles` 413 and `vscode/token_colors` 688 from `theme/vscode.rs`.

**Rules**

- Every type with its fields, variants and doc comments, public or not. Derives, constants and tables are finished code, not signatures.
- Every function with its final signature, including private helpers that more than one file uses. A private helper of one file can wait.
- Each body calls `todo.port("FILE:LINE NAME")`, such as `todo.port("src/color.rs:144 blend_color")`. Bodies of up to three lines can be ported right away.
- `red.ui`, `red.config`, `red.editor` and `red.plugin` will use these packages. Look at how the Rust there uses them before you decide what's public.

**Decisions that matter most**

- **`Style` and `Color` are used for every cell on the screen,** so they should be small and copyable, without any allocation.
- **`Theme` is shared today by cloning it.** Decide what's better in Blood. Improvement 12 passes the theme to dialogs when they get drawn, so nothing else has to keep a copy.
- **`Theme.get_style` walks all token rules for every lookup** and builds lists of scope names. Keep the results, but a signature that allows a cheap lookup is welcome.
- **Settings types** (`StatuslineConfig` and the icons) get read from TOML with the exact names and strictness that the serde attributes describe. Look at `pkg/fields/README.md`, which lists the settings for improvement 10, and at Blood's own TOML package.
- **Errors keep red's texts,** because the user sees them. `red/theme/fixtures/imports.jsonl` records them.
- **One bug gets fixed here:** `parse_rgb` in Rust ends the program for `#1éé1` or `#€€`, because it cuts inside a letter. Report `invalid digit found in string` there instead.

Don't write tests into the project. Reply with the design decisions, each in a few sentences, and with anything in the Rust that you couldn't express.
