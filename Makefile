.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1719 demo
serve: build
	./bin/ara1719 serve
grafico: build
	./bin/ara1719 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1719 grafico /tmp/ara1719-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1719-grafico-check.svg
	./bin/ara1719 demo > /dev/null
	./bin/ara1719 assess exemplo/assess.json > /dev/null
clean:
	cargo clean
