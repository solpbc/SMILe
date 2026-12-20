.PHONY: install ci format test clean
install:
	cargo fetch --locked
test:
	cargo test --locked
	python3 tools/cases.py
	python3 tools/notices.py
	cargo run --quiet --locked --bin check -- art/*.svg
ci:
	cargo fmt --check
	cargo clippy --locked --all-targets -- -D warnings
	$(MAKE) test
format:
	cargo fmt
clean:
	cargo clean
