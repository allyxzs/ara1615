.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1615 demo
grafico: build
	./bin/ara1615 grafico assets/grafico.svg
serve: build
	./bin/ara1615 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1615 grafico /tmp/ara1615-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1615-grafico-check.svg
	./bin/ara1615 demo > /dev/null
	./bin/ara1615 calculate exemplo/input.json > /dev/null
clean:
	cargo clean
