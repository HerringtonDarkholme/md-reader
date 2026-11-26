# Third-party notices

This project is an hd-lang port of other people's work. The port itself is
under the MIT license (`LICENSE`). The material below keeps its own
licenses; full texts are in `LICENSES/`.

| Source | Used for | License | Text |
| --- | --- | --- | --- |
| [Leaf](https://github.com/RivoLink/leaf) 1.28.3, © 2026 Rivo Link | The renderer, CLI, config and diff code are ports of it; `tests/corpus/` holds its README, CHANGELOG and demo documents; `tests/golden/` holds its output; `tests/fixtures/` holds its diff fixtures, default config and gruvbox theme | MIT | `LICENSES/leaf-MIT.txt` |
| [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) 0.12.2, © 2015 Google Inc. | `src/cmark/` ports its parser; `src/cmark/tables.hd` is generated from its entity table | MIT | `LICENSES/pulldown-cmark-MIT.txt` |
| [syntect](https://github.com/trishume/syntect) 5.3, © 2017 Tristan Hume, Keith Hall, Google Inc and contributors | `src/highlight/themes.hd` and `syntaxes.hd` are generated from its bundled default themes and syntax table | MIT | `LICENSES/syntect-MIT.txt` |
| [mmdflux](https://crates.io/crates/mmdflux) 2.6.1, © 2026 Kevin Swiber | `src/mermaid/` reimplements a subset of its text layouts | MIT | `LICENSES/mmdflux-MIT.txt` |
| [unicodeit](https://github.com/svenkreiss/unicodeit) data via [unicodeit.rs](https://crates.io/crates/unicodeit) 0.2.1, © 2020 Sven Kreiss, Kyle Cranmer and contributors; © 2025 Techcable | `src/latex/tables.hd` is converted from its `src/data.rs` (format changed, content unchanged) | MIT AND LPPL-1.3c | `LICENSES/unicodeit-MIT.txt`, `LICENSES/unicodeit-rs-MIT.md`, `LICENSES/LPPL-1.3c.txt` |
| [unicode-width](https://github.com/unicode-rs/unicode-width) 0.2 and [unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation) 1.12, © 2015 The Rust Project Developers | `src/width/tables.hd` is generated from their tables | MIT OR Apache-2.0 (used under MIT) | `LICENSES/unicode-width-MIT.txt`, `LICENSES/unicode-segmentation-MIT.txt` |
