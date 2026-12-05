# leaf, in hd

A port of [Leaf](https://github.com/RivoLink/leaf), the terminal Markdown
viewer, to [hd-lang](https://github.com/HerringtonDarkholme/hd-lang). In a
terminal it opens a full-screen viewer; piped or with `--inline` it prints
themed, wrapped Markdown as `leaf --inline` does. It also renders git diffs
and a `--toc` outline.

![This README rendered by the hd port, in a light theme](images/preview.png)

## Build

The viewer talks to the terminal through a host capability with a C
provider (`src/term/mod.hd`, `native/src/term.c`). Build it once per
machine, and again after changing the trait:

```sh
hd build          # writes native/include/md-reader.h from the trait
hd run build      # tasks/build.hd compiles native/<target-triple>/libleaf_term.*
```

## Run

```sh
hd run                                   # fuzzy file picker on the current folder
hd run -- docs/                          # picker on a folder (--picker for the browser)
hd run -- --fuzzy guide                  # fuzzy picker with a query typed in advance
hd run -- README.md                      # full-screen viewer in a terminal
hd run -- --inline README.md             # print instead; width from --width / LEAF_WIDTH / COLUMNS / 80
hd run -- --inline plain:60 README.md    # Leaf's inline spec: [ansi|plain][:<width>]
cat notes.md | hd run --
hd run -- --theme forest README.md       # arctic, forest, ocean, solarized-dark, or a custom theme
hd run -- --toc README.md                # the heading outline
hd run -- --diff                         # git diff (working tree); also: cached, <ref>, <ref> <path>
hd run -- changes.patch                  # .diff/.patch files render as a diff
```

### Viewer keys

| Key | Action | Key | Action |
| --- | --- | --- | --- |
| `j`/`k`, arrows, wheel | scroll | `t` | toggle the TOC sidebar |
| `d`/`u`, PgDn/PgUp | 20 lines | `J`/`K` (`D`/`U`) | next / previous heading |
| space | a page | `1`-`9`, `0`+`1`-`9` | jump to a heading, from the start or end |
| `g`/`G`, Home/End | top / bottom | `L` | toggle line numbers |
| `/`, Ctrl+F | find; `n`/`N` next / previous | `M` | toggle mouse capture |
| `:`, Ctrl+L | go to line | `w` / `r` | watch mode / reload |
| `p` | show the file path | `?` | help |
| Ctrl+P | fuzzy file picker | `P` | file browser picker |
| `q`, Ctrl+C | quit | | |

Input comes from `/dev/tty`, so `cat notes.md | hd run --` is still
interactive. The terminal is restored on exit, on a crash and on
SIGTERM/SIGHUP. In the pickers: type to filter (fuzzy), arrows, Ctrl+J/K
or Ctrl+N/P to move, Enter to open, Backspace for the parent folder
(browser), Esc to clear the query or close. Dot files and dot folders are
left out; Ctrl+H shows or hides them. Not yet ported from Leaf: the history picker,
the theme and editor pickers, opening an editor, and link and code-block
selection and copying.

It reads Leaf's own `config.toml` (`$XDG_CONFIG_HOME/leaf/` or
`~/.config/leaf/`), custom theme files, and the `LEAF_*` environment
variables.

## How faithful

`tests/golden/` holds output from the real `leaf --inline` 1.28.3 for each
file in `tests/corpus/`, in plain and ANSI at widths 80 and 40.
`hd test` compares all of them byte for byte (`tests/golden.hd`), and
`tools/golden.sh [plain|ansi]` does the same against the built program.

| Part | Port of | Checked against |
| --- | --- | --- |
| `src/cmark` | pulldown-cmark 0.12.2 | events and byte ranges identical on the CommonMark spec (652/652) and pulldown's extension tests |
| `src/markdown` | Leaf's `markdown/` | the golden corpus: 54/56 per format |
| `src/highlight` | syntect 5.3 colors | 99.2% of corpus code lines identical across five themes |
| `src/latex` | Leaf's `latex.rs` + unicodeit | 160/160 inputs |
| `src/mermaid` | Leaf's `mermaid.rs` + a small mmdflux subset | 454/988 diagrams identical (sequence, pie, top-down chains exact) |
| `src/width` | unicode-width 0.2, unicode-segmentation 1.12 | every grapheme of the corpus |
| `src/diff`, `src/config` | Leaf 1.29's diff parser and config loading | Leaf's ported unit tests |

Known gaps: Mermaid flowcharts with fan-out (mmdflux's layout engine is
~150k lines), syntect's JavaScript grammar quirks, and Leaf's diff view
has no inline oracle.

## Developing

```sh
hd check --tests && hd test
tools/golden.sh ansi
```

For speed, build once and run the precompiled native artifact (release
builds for wasmtime emit `.cwasm`, which starts in ~10 ms):

```sh
hd build --release
hd --cap FsRead=true --cap Env=true --cap Process=git build/release/md-reader.cwasm -- README.md
hd run --release bench -- README.md 200    # steady-state render time, in-process
```

`tools/` holds the Rust oracles used to generate tables and check each part:
`uwdump` (widths), `cmarkdump`, `latexdump`, `mermaiddump`, `syntectdump`.

## License

MIT (`LICENSE`). This is a port of Leaf and several Rust crates; their notices
and licenses are in `NOTICE.md` and `LICENSES/`. The LaTeX symbol table
(`src/latex/tables.hd`) is under `MIT AND LPPL-1.3c`, as its source is.
