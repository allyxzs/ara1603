.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1603 demo
serve: build
	./bin/ara1603 serve
grafico: build
	./bin/ara1603 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1603 grafico /tmp/ara1603-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1603-grafico-check.svg
	./bin/ara1603 demo > /dev/null
	./bin/ara1603 ph exemplo/ph.json > /dev/null
clean:
	cargo clean
