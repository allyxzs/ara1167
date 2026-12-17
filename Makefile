.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1167 demo
serve: build
	./bin/ara1167 serve
grafico: build
	./bin/ara1167 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1167 grafico /tmp/ara1167-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1167-grafico-check.svg
	./bin/ara1167 demo > /dev/null
	./bin/ara1167 summarize exemplo/diario.json > /dev/null
clean:
	cargo clean
