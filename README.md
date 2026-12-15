# MathMark

A cross-platform engineering calculation notebook. Documents are plain,
Git-friendly Markdown files (`.calc.md`) with first-class physical units,
reactive tables and declarative plots — rendered and computed by a modular Rust
core.

## Status

Working desktop app (Tauri + Svelte) and CLI core: live editor with logical
token pills, smart backtick pairing, KaTeX math preview, click-to-edit text,
formulas and table cells, a mini-spreadsheet table builder, and find bar.
Settings persist themes, fonts, pill styles and cursor animation; the native
menu exposes views, zoom and theme. Unit-aware formulas, generated and explicit
tables, table-backed and expression plots, formula library with favorites and
custom snippets, and HTML / Typst / LaTeX / SVG export. Reactive dependency
graph (DAG) evaluation with cycle diagnostics and affine temperature units.

## Build & test

```sh
make build      # cargo build
make test       # cargo test
make clippy     # cargo clippy --all-targets -- -D warnings
```

## CLI

```sh
make eval    # evaluate definitions   -> mm eval fixtures/weir.calc.md
make table   # evaluate tables        -> mm table fixtures/weir.calc.md
make plot    # render plots as SVG    -> mm plot fixtures/weir.calc.md
make export  # self-contained HTML    -> mm export fixtures/weir.calc.md
make typst   # Typst + CeTZ plots     -> mm typst fixtures/weir.calc.md
make latex   # LaTeX + pgfplots       -> mm latex fixtures/weir.calc.md
```

Example (`fixtures/weir.calc.md`):

```markdown
`b = 12.5 m`
`H = 2.4 m`
`mu = 0.385`
`g = 9.81 m/s^2`
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`

| H [m] | Q [m^3/s] | v [m/s] |
| :--- | :--- | :--- |
| 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` | `= B2 / (b * A2)` |

@plot(Q(H), H = 0..3 m)
```

See [`docs/`](docs/) for the full documentation (product guide and DSL reference).

## Architecture

A Cargo workspace of small, decoupled crates (Zed-style):

- `mm-util` / `mm-text` — source spans and the text buffer.
- `mm-units` — SI dimensions (fractional exponents), units, conversion.
- `mm-lexer` / `mm-parser` — typed tokens ("visual pills") and the AST.
- `mm-eval` — unit-aware expression evaluation, dependency ordering, typeset HTML.
- `mm-graph` — reactive dependency graph (topological order, dirty propagation).
- `mm-table` — table engine with `@col` and `A2` references.
- `mm-plot` — expression and table-backed plot sampling, axis metadata.
- `mm-export` — SVG, HTML, Typst/CeTZ and LaTeX/pgfplots emitters.
- `mm-cli` — command-line interface.
- `src-tauri` + `src/` — Tauri desktop shell and Svelte editor/preview UI.

## License

MIT — Copyright (c) 2026 Jekite1
