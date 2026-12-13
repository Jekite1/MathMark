# MathMark

A cross-platform engineering calculation notebook. Documents are plain,
Git-friendly Markdown files (`.calc.md`) with first-class physical units,
reactive tables and declarative plots — rendered and computed by a modular Rust
core.

## Status

Working CLI core (no UI yet): parse `.calc.md`, evaluate unit-aware formulas,
compute tables with `@col`/`A2` cell references, and render plots to SVG.

## Build & test

```sh
make build      # cargo build
make test       # cargo test
make clippy     # cargo clippy --all-targets -- -D warnings
```

## CLI

```sh
make eval    # evaluate definitions   -> mathmark eval fixtures/weir.calc.md
make table   # evaluate tables        -> mathmark table fixtures/weir.calc.md
make plot    # render plots as SVG    -> mathmark plot fixtures/weir.calc.md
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

See `docs/format.md` for the source format.

## Architecture

A Cargo workspace of small, decoupled crates (Zed-style):

- `mm-util` / `mm-text` — source spans and the text buffer.
- `mm-units` — SI dimensions (fractional exponents), units, conversion.
- `mm-lexer` / `mm-parser` — typed tokens ("visual pills") and the AST.
- `mm-eval` — unit-aware expression evaluation.
- `mm-graph` — reactive dependency graph (DAG).
- `mm-table` — table engine with `@col` and `A2` references.
- `mm-plot` — plot sampling and axis metadata.
- `mm-export` — SVG emitter (Typst/LaTeX planned).
- `mm-cli` — command-line interface.

## License

MIT — Copyright (c) 2026 Jekite1
