.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1791 demo
serve: build
	./bin/ara1791 serve
grafico: build
	./bin/ara1791 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1791 grafico /tmp/ara1791-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1791-grafico-check.svg
	./bin/ara1791 demo > /dev/null
	./bin/ara1791 plan exemplo/exemplo.json > /dev/null
clean:
	cargo clean
