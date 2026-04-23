.PHONY: build test clean

build:
	cargo build

test:
	cargo test
	@set -e; for f in $$(ls scripts/*.sh 2>/dev/null | sort); do \
		printf '==> %s\n' "$$f"; \
		bash "$$f"; \
	done

clean:
	cargo clean
	rm -f test/token/*
