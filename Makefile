CARGO ?= cargo

.PHONY: build test run weir fmt clippy clean

build:
	$(CARGO) build

test:
	$(CARGO) test

run:
	$(CARGO) run -p mm-cli -- $(ARGS)

# Run the weir fixture through the CLI.
weir:
	$(CARGO) run -p mm-cli -- fixtures/weir.calc.md

fmt:
	$(CARGO) fmt

clippy:
	$(CARGO) clippy --all-targets -- -D warnings

clean:
	$(CARGO) clean
