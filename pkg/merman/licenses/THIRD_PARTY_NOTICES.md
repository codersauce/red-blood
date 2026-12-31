# Third-party notices

What the merman 0.13.1 crates that this port follows say about code by others in them. The texts are theirs.

## DOMPurify

Merman selects DOMPurify's Apache-2.0 option for generated sanitizer defaults; the exact upstream Apache-2.0 license file is preserved.

- Version: `3.5.1`
- Source: https://github.com/cure53/DOMPurify.git @ `64db587148c15e3c7be227f360e0c6d2f139e536`
- Relationship: `generated`, `translated`
- License: `(Apache-2.0 OR MPL-2.0)`
- Legal file: `THIRD_PARTY_LICENSES/dompurify/LICENSE`

In: merman-core, merman-markup

## Mermaid

Merman independently implements Mermaid-compatible behavior while translating selected algorithms, generating defaults, copying architecture icon data, and retaining upstream fixtures and snapshots.

- Version: `12.4.1`
- Source: https://github.com/mermaid-js/mermaid.git @ `9667c1be1b0735890aa3d2663b4bc3a9cd5be613`
- Relationship: `behavior-reference`, `copied`, `fixtures`, `generated`, `modified`, `translated`
- License: `MIT`
- Legal file: `THIRD_PARTY_LICENSES/mermaid/LICENSE`

In: merman-ascii, merman-ascii-core, merman-ascii-graph, merman-ascii-sequence, merman-ascii-structured, merman-core, merman-core-flow, merman-core-graph, merman-core-preprocess, merman-core-sequence, merman-core-structured, merman-markup, merman-model

## ZenUML Core

Merman's ZenUML grammar, model, renderer, emoji/icon data, and behavior probes follow the admitted ZenUML Core 3.50.1 source baseline.

- Version: `3.50.1`
- Source: https://github.com/mermaid-js/zenuml-core.git @ `38404ccc14243ed54ab45b804b2eb6f2ca73af36`
- Relationship: `behavior-reference`, `copied`, `modified`, `translated`
- License: `MIT`
- Legal file: `THIRD_PARTY_LICENSES/zenuml-core/LICENSE`

In: merman-core-sequence

## beautiful-mermaid

The ASCII renderer uses this implementation as a behavior and presentation reference; its parser is not embedded.

- Version: `1.1.3`
- Source: https://github.com/lukilabs/beautiful-mermaid @ `2ac8bbbb060ca0a65a6a21f3200bd99b1587b488`
- Relationship: `behavior-reference`
- License: `MIT`
- Legal file: `THIRD_PARTY_LICENSES/beautiful-mermaid/LICENSE`

In: merman-ascii, merman-ascii-core, merman-ascii-graph, merman-ascii-sequence, merman-ascii-structured

## mermaid-ascii

The ASCII renderer translates algorithms and retains a documented set of copied upstream fixtures from this source.

- Version: `git-6fffb8e`
- Source: https://github.com/AlexanderGrooff/mermaid-ascii @ `6fffb8e2714acab2c4cb41c78894fabbc62cee56`
- Relationship: `fixtures`, `modified`, `translated`
- License: `MIT`
- Legal file: `THIRD_PARTY_LICENSES/mermaid-ascii/LICENSE`

In: merman-ascii, merman-ascii-core, merman-ascii-graph, merman-ascii-sequence, merman-ascii-structured

## mermaid-rs-renderer

This Rust renderer is retained as an ASCII and headless rendering behavior reference.

- Version: `0.2.0`
- Source: https://github.com/1jehuang/mermaid-rs-renderer @ `859253415e69dce28bd65cd5a7c1d1ae8b39f4a1`
- Relationship: `behavior-reference`
- License: `MIT`
- Legal file: `THIRD_PARTY_LICENSES/mermaid-rs-renderer/LICENSE`

In: merman-ascii, merman-ascii-core, merman-ascii-graph, merman-ascii-sequence, merman-ascii-structured

## sanitize-url

Merman's URL sanitization behavior is a source-backed Rust translation of sanitize-url.

- Version: `7.1.2`
- Source: https://github.com/braintree/sanitize-url.git @ `206cb8b942b10dad28dd3d31db3bf39e3fcdd7aa`
- Relationship: `modified`, `translated`
- License: `MIT`
- Legal file: `THIRD_PARTY_LICENSES/sanitize-url/LICENSE`

In: merman-core, merman-markup
