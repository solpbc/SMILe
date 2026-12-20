.PHONY: install ci format test clean
install:
	cargo fetch --locked
test:
	cargo test --locked
ci:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	$(MAKE) test
format:
	cargo fmt
clean:
	cargo clean
