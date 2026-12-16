# ARA 935 — Mercados de Agentes (pregão simulado)
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara935 demo

grafico: build
	./bin/ara935 grafico assets/grafico.svg

serve: build
	./bin/ara935 serve

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara935 grafico /tmp/grafico-935.svg
	diff assets/grafico.svg /tmp/grafico-935.svg
	./bin/ara935 demo > /dev/null
	./bin/ara935 mercado exemplo/mercado.json > /dev/null
	./bin/ara935 cotacoes exemplo/mercado.json > /dev/null

clean:
	cargo clean
