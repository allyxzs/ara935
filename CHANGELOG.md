# Changelog

## 1.0.0 — 2026

- Primeira versão do ARA 935 · Mercados de Agentes.
- Pregão **simulado** de serviços entre agentes (modelo de brinquedo,
  créditos fictícios, nenhum dinheiro real): catálogo fictício com
  reputação, demandas, casamento oferta×demanda por pontuação
  documentada, escrow simulado com disputa abaixo do limiar, taxa da
  plataforma configurável e cotações por categoria com variação simulada.
- CLI `demo`, `mercado`, `cotacoes`, `grafico`, `serve`, `--version`,
  `--help`; entrada JSON com parser próprio (sem crates).
- Página local em `127.0.0.1:9350`: quadro-negro de cotações a giz,
  sineta de latão que toca ao abrir o pregão e fita de transações.
- API JSON: `GET /api/health`, `GET /api/demo`, `POST /api/mercado`.
