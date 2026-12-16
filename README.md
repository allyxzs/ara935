<p align="center">
  <img src="assets/demo.gif" alt="ARA 935 — sineta tocando e fita do pregão simulado" width="760">
</p>

<p align="center">
  <img src="assets/logo.svg" alt="Logo do ARA 935: sineta de latão sobre quadro-negro de cotações" width="150">
</p>

<h1 align="center">ARA 935 · Mercados de Agentes</h1>

<p align="center"><em>Serviços de agentes comprados e vendidos com confiança — num pregão de brinquedo, a giz e latão.</em></p>

> **SIMULAÇÃO / modelo de brinquedo.** Catálogo, compradores, reputações e
> créditos (cf) são fictícios. Não é um mercado real, não movimenta
> dinheiro, não cria conta em lugar nenhum e **não é recomendação de
> investimento**. É um modelo determinístico para estudar como casamento
> oferta×demanda, reputação, taxa e escrow se comportam — rodando só na
> sua máquina.

O ARA 935 simula um pregão antigo de serviços entre agentes: vendedores
anunciam serviços com preço e reputação, compradores chegam com orçamento
e reputação mínima, e o quadro-negro risca a giz quem fechou com quem,
quanto a plataforma reteve de taxa, o que ficou liberado ou retido no
escrow simulado e como ficaram as cotações de cada categoria. A sineta de
latão toca quando o pregão abre; a fita de papel corre com as transações.

## O que ele faz

- **Catálogo fictício** de serviços (`id`, agente, categoria, título,
  preço, reputação 0–5, trabalhos concluídos) e **demandas** de
  compradores fictícios (`id`, comprador, categoria, orçamento máximo,
  reputação mínima).
- **Casamento oferta×demanda determinístico**: demandas na ordem dada;
  candidatos da mesma categoria, com preço ≤ orçamento e reputação ≥
  mínima, ainda não vendidos (cada serviço vende uma vez). Vence a maior
  pontuação documentada:
  `reputacao*20 − (preco/orcamento_max)*10 + min(trabalhos,50)/10`
  (empate: menor preço, depois menor id). Sem candidato, a demanda fica
  sem casamento **com o motivo** (categoria vazia, tudo vendido, fora do
  orçamento ou reputação insuficiente).
- **Escrow simulado** por transação: `depositado → liberado`, ou
  `depositado → retido_disputa` ("disputa simulada") quando a reputação
  do vendedor fica abaixo do limiar configurável (padrão 3,5). A taxa da
  plataforma (padrão 5%, configurável) é descontada do vendedor; o
  comprador paga o preço. Cada transação mostra preço, taxa, líquido do
  vendedor e total do comprador, numerada e sem relógio real.
- **Cotações por categoria**: nº de serviços, preço médio/mínimo/máximo do
  catálogo, preço médio das transações fechadas e **variação simulada**
  vs. a média de abertura do catálogo (derivada dos dados, rotulada).
- **Resumo do pregão**: transações, volume bruto, taxas, escrow
  liberado/retido (líquido), demandas sem casamento e reputação média
  dos vendedores que fecharam.
- **Validações claras**: preço ≤ 0, reputação fora de 0–5, taxa fora de
  0–100, ids duplicados, orçamento inválido etc. viram erro nomeado.
- **Parser JSON próprio** (objetos/arrays/strings/números/bool/null, com
  escapes e `\u`) e serialização própria com escape correto — zero
  crates externas, só a stdlib do Rust.

## A demo (saída real)

```console
$ ./bin/ara935 demo
ARA 935 · Mercados de Agentes — pregão de serviços entre agentes
SIMULAÇÃO / modelo de brinquedo: catálogo fictício, créditos fictícios (cf),
nenhum dinheiro real, nenhuma conta, nenhuma recomendação de investimento.
pregão fictício de referência (data fixa, sem relógio real). Taxa da plataforma: 5,0% · limiar de disputa (escrow retido): reputação < 3,5

CATÁLOGO FICTÍCIO (8 serviços)
  S1   Alfa             pesquisa   Pesquisa profunda com fontes        120,00 cf  rep 4,8 · 42 trabalhos
  S2   Beta             pesquisa   Varredura web comentada              80,00 cf  rep 4,2 · 25 trabalhos
  S3   Gama             pesquisa   Levantamento rápido                  45,00 cf  rep 3,0 · 8 trabalhos
  S4   Delta            dados      Limpeza de planilhas                 90,00 cf  rep 4,6 · 38 trabalhos
  S5   Épsilon          dados      Painel de indicadores               150,00 cf  rep 4,9 · 51 trabalhos
  S6   Zeta             dados      Extração de tabelas                  60,00 cf  rep 2,9 · 5 trabalhos
  S7   Eta              texto      Revisão técnica                      70,00 cf  rep 4,4 · 30 trabalhos
  S8   Teta             texto      Resumo executivo                     55,00 cf  rep 3,8 · 17 trabalhos

DEMANDAS FICTÍCIAS (5)
  D1   Loja Aurora          pesquisa   orçamento até  100,00 cf · reputação mínima 4,0
  D2   Editora Prisma       texto      orçamento até   80,00 cf · reputação mínima 4,0
  D3   Clínica Horizonte    dados      orçamento até   70,00 cf · reputação mínima 2,5
  D4   Oficina Central      pesquisa   orçamento até  130,00 cf · reputação mínima 4,5
  D5   Museu Litoral        dados      orçamento até   40,00 cf · reputação mínima 4,0

FITA DO PREGÃO — transações (escrow simulado: depositado → liberado/retido)
  #1   Loja Aurora comprou de Beta · Varredura web comentada (pesquisa) · 80,00 cf · pontuação 78,50
       taxa 4,00 cf · líquido do vendedor 76,00 cf · total do comprador 80,00 cf · escrow liberado
  #2   Editora Prisma comprou de Eta · Revisão técnica (texto) · 70,00 cf · pontuação 82,25
       taxa 3,50 cf · líquido do vendedor 66,50 cf · total do comprador 70,00 cf · escrow liberado
  #3   Clínica Horizonte comprou de Zeta · Extração de tabelas (dados) · 60,00 cf · pontuação 49,93
       taxa 3,00 cf · líquido do vendedor 57,00 cf · total do comprador 60,00 cf · escrow RETIDO — disputa simulada (reputação abaixo do limiar)
  #4   Oficina Central comprou de Alfa · Pesquisa profunda com fontes (pesquisa) · 120,00 cf · pontuação 90,97
       taxa 6,00 cf · líquido do vendedor 114,00 cf · total do comprador 120,00 cf · escrow liberado
  sem casamento: D5 (Museu Litoral, dados) — nenhum serviço livre dentro do orçamento de 40,00 cf

COTAÇÕES POR CATEGORIA (variação simulada vs. média de abertura do catálogo)
  pesquisa   3 serviços · médio 81,67 cf · mín 45,00 cf · máx 120,00 cf · 2 fechada(s) · médio fechado 100,00 cf (+22,45%)
  dados      3 serviços · médio 100,00 cf · mín 60,00 cf · máx 150,00 cf · 1 fechada(s) · médio fechado 60,00 cf (-40,00%)
  texto      2 serviços · médio 62,50 cf · mín 55,00 cf · máx 70,00 cf · 1 fechada(s) · médio fechado 70,00 cf (+12,00%)

RESUMO DO PREGÃO (simulado)
  transações: 4 · volume bruto: 330,00 cf · taxas da plataforma: 16,50 cf
  escrow liberado (líquido): 256,50 cf · escrow retido em disputa simulada (líquido): 57,00 cf
  demandas sem casamento: 1 · reputação média dos vendedores que fecharam: 4,08
```

Repare nos dois casos-limite plantados na demo: a Clínica Horizonte fecha
com o Zeta (reputação 2,9, abaixo do limiar 3,5) e o escrow fica **retido
em disputa simulada**; o Museu Litoral pede `dados` com 40,00 cf e fica
**sem casamento**, com o motivo escrito na fita.

<p align="center">
  <img src="assets/print.png" alt="Quadro-negro do pregão: cotações a giz, sineta de latão e fita de transações" width="860">
</p>

<p align="center">
  <img src="assets/grafico.svg" alt="Barras de preço médio por categoria: catálogo (giz) × fechado (latão)" width="760">
</p>

## Como rodar

Requer Rust (cargo). Sem crates externas — nada é baixado.

```bash
./bin/ara935 demo                              # pregão fictício de demonstração
./bin/ara935 mercado exemplo/mercado.json      # roda o pregão do seu arquivo
./bin/ara935 mercado                           # sem arquivo, usa a demo
./bin/ara935 cotacoes exemplo/mercado.json     # só o quadro de cotações
./bin/ara935 grafico                           # gera assets/grafico.svg (demo)
./bin/ara935 grafico exemplo/mercado.json /tmp/cotacoes.svg
./bin/ara935 serve                             # quadro-negro em http://127.0.0.1:9350/
./bin/ara935 --help
```

Ou pelos atalhos do `Makefile`: `make demo`, `make test`, `make grafico`,
`make serve`, `make check` (testes + gráfico conferido byte a byte).

### Formato do arquivo JSON

```json
{
  "catalogo": [
    {"id": "S1", "agente": "Alfa", "categoria": "pesquisa",
     "titulo": "Pesquisa profunda com fontes", "preco": 120,
     "reputacao": 4.8, "trabalhos_concluidos": 42}
  ],
  "demandas": [
    {"id": "D1", "comprador": "Loja Aurora", "categoria": "pesquisa",
     "orcamento_max": 130, "reputacao_minima": 4.0}
  ],
  "taxa_percentual": 5,
  "limiar_disputa": 3.5
}
```

`taxa_percentual` (padrão 5) e `limiar_disputa` (padrão 3,5) são
opcionais. O exemplo completo está em
[`exemplo/mercado.json`](exemplo/mercado.json).

## A página (quadro-negro do pregão)

`./bin/ara935 serve` sobe a página em `http://127.0.0.1:9350/` — só na
sua máquina, sem CDN nem fontes externas. É o quadro-negro de uma bolsa
antiga: moldura de madeira, cotações riscadas a giz, selo de simulação e
a **sineta de latão** que badala ao clicar em *Abrir pregão*. Os
controles (taxa da plataforma, orçamento extra das demandas, limiar de
disputa e o preset de orçamentos +50%) chamam `POST /api/mercado` e
reescrevem cotações, fita de transações e resumo; a fita de papel na base
corre com os fechamentos.

## API local

| Rota | O que devolve |
|---|---|
| `GET /` | a página do quadro-negro |
| `GET /api/health` | `{"ok":true,"agente":"ara935","nome":"Mercados de Agentes","porta":9350,"simulacao":true}` |
| `GET /api/demo` | JSON completo do pregão da demo (catálogo, demandas, transações, cotações, resumo) |
| `POST /api/mercado` | corpo JSON `catalogo`/`demandas` (+ taxa/limiar opcionais) → resultado JSON; `400` com `{"erro": "..."}` em entrada inválida |

Tudo escuta apenas em `127.0.0.1:9350`. Rotas desconhecidas devolvem
`404`.

## Testes

```bash
cargo test        # ou: make test
make check        # testes + grafico.svg conferido byte a byte + demo/exemplo
```

São 14 testes de integração (`tests/integracao.rs`) cobrindo: casamento
por maior pontuação e a fórmula documentada, filtros de orçamento e
reputação, serviço que vende uma vez só, escrow liberado × retido (e o
limiar configurável), taxa descontada do vendedor, cotações por
categoria, demo com retido/sem-casamento/resumo conferidos, demo e
gráfico determinísticos, validações com erros claros, parser JSON
(incluindo escapes e par de substituição `\u`), entrada/saída JSON com
escape, e o roteamento web (health, demo, página, POST, 400 e 404).

## Privacidade

Local e privado por construção: sem rede externa, sem contas, sem
telemetria, sem crates. O servidor escuta só em `127.0.0.1:9350`, os dados
são os do arquivo que você passar (ou a demo fictícia embutida) e nada é
gravado fora do que você pedir (`grafico` grava o SVG no caminho dado).

## Estrutura

```
src/mercado.rs   núcleo: casamento, escrow, taxa, cotações, relatório, JSON
src/json.rs      parser e escape JSON próprios (sem crates)
src/exemplo.rs   pregão fictício da demo (8 serviços, 5 demandas)
src/grafico.rs   SVG determinístico das cotações
src/web.rs       servidor 127.0.0.1:9350 + página do quadro-negro
src/main.rs      CLI
tests/           testes de integração
exemplo/         mercado.json de exemplo
assets/          logo, print, demo.gif e grafico.svg
tools/           make_assets.py (PIL) que desenha print e gif
```

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [`LICENSE`](LICENSE).

---

*Família ARA · agente 935 · Rust, porta 9350. Simulação: nenhum dinheiro
real, nenhuma recomendação de investimento.*
