model: ada
effort: high
kind: translate
write: pkg/minisign/
check: blood check && blood lint pkg/minisign && blood test pkg/minisign

# Check the signatures of red's releases

Write the bodies in `pkg/minisign/minisign.blood`. red updates itself only if the checksums of a release carry a signature from its key, so a mistake here lets a stranger install programs. The Rust is in `third_party/minisign-verify`. The tests compare us with it on 1,548 whole and damaged signatures.

- **Cryptography comes from Monocypher,** in `pkg/minisign/vendor`, unchanged: Ed25519 with SHA-512 (`crypto_ed25519_check`) and BLAKE2b. Blood's own isn't audited. Write no cryptography yourself. Declare the C functions in a file of their own, and say how a C mistake in lengths is ruled out.
- **The file format is Blood:** base64, lines, lengths and letters, with the same strictness and the same errors in the same order as the Rust.
- **Fail closed.** Every path that isn't a complete success ends in an error. Both signatures have to be right, the one over the data and the one over the trusted comment.
- Add Monocypher's own test vectors for the two functions if you know them for certain, or RFC 8032's and RFC 7693's, as a test that the C code is linked and called correctly. Say where each comes from.
- `README.md` with an example, and the licences. `pkg/skim` shows the form.

Reply with anything in the Rust that you find questionable, for example signatures that only one of the two Ed25519 implementations accepts.
