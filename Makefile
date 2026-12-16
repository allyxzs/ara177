# ARA 177 — Impostos Explicados
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara177 demo

serve: build
	./bin/ara177 serve

grafico: build
	./bin/ara177 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara177 grafico /tmp/ara177-grafico-check.svg
	diff assets/grafico.svg /tmp/ara177-grafico-check.svg
	./bin/ara177 demo > /dev/null
	./bin/ara177 simular exemplo/cenario-exemplo.json > /dev/null

clean:
	cargo clean
