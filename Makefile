# ARA 975 — Exoplanetas
.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara975 demo
grafico: build
	./bin/ara975 grafico assets/grafico.svg
serve: build
	./bin/ara975 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara975 grafico /tmp/grafico-975.svg
	diff assets/grafico.svg /tmp/grafico-975.svg
	./bin/ara975 demo > /dev/null
	./bin/ara975 analisar exemplo/estrela.json > /dev/null
clean:
	cargo clean
