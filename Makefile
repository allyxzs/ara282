# ARA 282 — Pais & Escola
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara282 demo

serve: build
	./bin/ara282 serve

grafico: build
	./bin/ara282 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara282 demo > /dev/null
	./bin/ara282 organizar exemplo/comunicados.json > /dev/null
	./bin/ara282 grafico /tmp/grafico-282.svg
	diff assets/grafico.svg /tmp/grafico-282.svg

clean:
	cargo clean
