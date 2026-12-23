model: astra
kind: translate
write: pkg/fields/
check: cmp tasks/fields_tests.blood.txt pkg/fields/fields_tests.blood && blood check && blood lint pkg/fields && blood test pkg/fields

# List the fields of a type

red tells people about typos in their settings, so it needs the names of all settings. Today they're written down three times. Create the package `pkg/fields`, which lists them from the types: `@derive(fields.Fields)` on a struct, and then `fields.list<Config>()`.

`probes/deriveprobe` has a small version that works. Start from it, and copy `tasks/fields_tests.blood.txt` to `pkg/fields/fields_tests.blood` unchanged. It shows what's new:

- Structs inside `Option` and `Map` get listed too. In a map any name is allowed, so `*` stands for it. The settings of a list's items don't have a path, so a `Vec` is only listed itself.
- `list` returns `Vec<Entry>`, and an entry has `path` and `description`.
- If the test can't derive in the package that declares the trait, say so and move the test into a small package of its own, `pkg/fields_check`, with nothing else changed but the paths.

If a field can have another name in the file (whatever Blood's own `std.Json` and `toml` derives offer), use the same mark, and test it. An unsupported type, such as a recursive one, must fail while compiling, with a message that says which field.

`README.md` with an example. `pkg/skim` shows the form.
