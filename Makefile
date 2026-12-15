CARGO ?= cargo

.PHONY: build test test-ui run eval weir fmt clippy clean

build:
	$(CARGO) build

test:
	$(CARGO) test

test-ui:
	node scripts/contrast-check.mjs
	pnpm check

run:
	$(CARGO) run -p mm-cli -- $(ARGS)

# Evaluate definitions in the weir fixture.
eval:
	$(CARGO) run -p mm-cli -- eval fixtures/weir.calc.md

# Print buffer stats for the weir fixture.
weir:
	$(CARGO) run -p mm-cli -- fixtures/weir.calc.md

# Evaluate tables in the weir fixture.
table:
	$(CARGO) run -p mm-cli -- table fixtures/weir.calc.md

# Render plots from the weir fixture as SVG.
plot:
	$(CARGO) run -p mm-cli -- plot fixtures/weir.calc.md

# Render a self-contained HTML document.
export:
	$(CARGO) run -p mm-cli -- export fixtures/weir.calc.md

# Emit a Typst document (with CeTZ plots).
typst:
	$(CARGO) run -p mm-cli -- typst fixtures/weir.calc.md

# Emit a LaTeX document (with pgfplots figures).
latex:
	$(CARGO) run -p mm-cli -- latex fixtures/weir.calc.md

fmt:
	$(CARGO) fmt

clippy:
	$(CARGO) clippy --all-targets -- -D warnings

clean:
	$(CARGO) clean
