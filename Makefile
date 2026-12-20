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

.PHONY: web web-test playground
web:
	python3 web/build.py
playground: web
	cp target/web/index.html playground.html
web-test: web
	python3 tools/playground.py
	python3 tools/web.py
