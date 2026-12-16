//! Testes de integração do ARA 935: núcleo do pregão simulado, parser
//! JSON, demo/gráfico determinísticos e roteamento web.

use ara935::exemplo::entrada_demo;
use ara935::grafico::grafico_svg;
use ara935::json::{analisar, escapar, Json};
use ara935::mercado::{
    entrada_de_texto, pontuacao, relatorio, resultado_json, rodar, Demanda, Entrada, Servico,
};
use ara935::web::rotear;

fn servico(id: &str, categoria: &str, preco: f64, reputacao: f64, trabalhos: u32) -> Servico {
    Servico {
        id: id.into(),
        agente: format!("Agente {}", id),
        categoria: categoria.into(),
        titulo: format!("Serviço {}", id),
        preco,
        reputacao,
        trabalhos_concluidos: trabalhos,
    }
}

fn demanda(id: &str, categoria: &str, orcamento: f64, rep_min: f64) -> Demanda {
    Demanda {
        id: id.into(),
        comprador: format!("Comprador {}", id),
        categoria: categoria.into(),
        orcamento_max: orcamento,
        reputacao_minima: rep_min,
    }
}

fn entrada(catalogo: Vec<Servico>, demandas: Vec<Demanda>) -> Entrada {
    Entrada {
        catalogo,
        demandas,
        taxa_percentual: 5.0,
        limiar_disputa: 3.5,
    }
}

#[test]
fn casamento_vence_maior_pontuacao() {
    // Barato mas reputação 4,0: 80 - 5 + 0 = 75. Caro reputação 5,0: 100 - 9 + 5 = 96.
    let e = entrada(
        vec![
            servico("S1", "dados", 50.0, 4.0, 0),
            servico("S2", "dados", 90.0, 5.0, 80),
        ],
        vec![demanda("D1", "dados", 100.0, 3.0)],
    );
    let r = rodar(&e).unwrap();
    assert_eq!(r.transacoes.len(), 1);
    assert_eq!(r.transacoes[0].servico_id, "S2");
    assert!((r.transacoes[0].pontuacao - 96.0).abs() < 1e-9);
}

#[test]
fn pontuacao_formula_documentada() {
    let s = servico("S1", "dados", 80.0, 4.2, 25);
    let d = demanda("D1", "dados", 100.0, 4.0);
    // 4,2*20 - 0,8*10 + 25/10 = 84 - 8 + 2,5 = 78,5
    assert!((pontuacao(&s, &d) - 78.5).abs() < 1e-9);
    // Trabalhos têm teto de 50 na pontuação.
    let veterano = servico("S2", "dados", 80.0, 4.2, 500);
    assert!((pontuacao(&veterano, &d) - 81.0).abs() < 1e-9);
}

#[test]
fn orcamento_e_reputacao_filtram() {
    let e = entrada(
        vec![
            servico("S1", "dados", 200.0, 5.0, 10), // fora do orçamento
            servico("S2", "dados", 50.0, 2.0, 10),  // reputação abaixo do mínimo
            servico("S3", "texto", 50.0, 5.0, 10),  // outra categoria
        ],
        vec![demanda("D1", "dados", 100.0, 4.0)],
    );
    let r = rodar(&e).unwrap();
    assert!(r.transacoes.is_empty());
    assert_eq!(r.sem_casamento.len(), 1);
    assert!(r.sem_casamento[0].motivo.contains("reputação mínima"));
}

#[test]
fn servico_vende_uma_vez_so() {
    let e = entrada(
        vec![servico("S1", "dados", 50.0, 5.0, 10)],
        vec![
            demanda("D1", "dados", 100.0, 4.0),
            demanda("D2", "dados", 100.0, 4.0),
        ],
    );
    let r = rodar(&e).unwrap();
    assert_eq!(r.transacoes.len(), 1);
    assert_eq!(r.transacoes[0].demanda_id, "D1");
    assert_eq!(r.sem_casamento.len(), 1);
    assert!(r.sem_casamento[0].motivo.contains("já foram vendidos"));
}

#[test]
fn escrow_liberado_e_taxa_descontada_do_vendedor() {
    let mut e = entrada(
        vec![servico("S1", "dados", 200.0, 4.8, 10)],
        vec![demanda("D1", "dados", 250.0, 4.0)],
    );
    e.taxa_percentual = 10.0;
    let r = rodar(&e).unwrap();
    let t = &r.transacoes[0];
    assert_eq!(t.escrow, "liberado");
    assert_eq!(t.historico_escrow(), vec!["depositado", "liberado"]);
    assert!((t.taxa - 20.0).abs() < 1e-9);
    assert!((t.liquido_vendedor - 180.0).abs() < 1e-9);
    assert!((t.total_comprador - 200.0).abs() < 1e-9);
    assert!((r.resumo.escrow_liberado - 180.0).abs() < 1e-9);
    assert_eq!(r.resumo.escrow_retido, 0.0);
}

#[test]
fn escrow_retido_abaixo_do_limiar() {
    let e = entrada(
        vec![servico("S1", "dados", 60.0, 2.9, 5)],
        vec![demanda("D1", "dados", 70.0, 2.5)],
    );
    let r = rodar(&e).unwrap();
    let t = &r.transacoes[0];
    assert_eq!(t.escrow, "retido_disputa");
    assert_eq!(t.historico_escrow(), vec!["depositado", "retido_disputa"]);
    assert!((r.resumo.escrow_retido - 57.0).abs() < 1e-9); // 60 - 5%
    // Limiar configurável: com limiar 2,0 o mesmo vendedor libera.
    let mut e2 = e.clone();
    e2.limiar_disputa = 2.0;
    assert_eq!(rodar(&e2).unwrap().transacoes[0].escrow, "liberado");
}

#[test]
fn cotacoes_por_categoria() {
    let r = rodar(&entrada_demo()).unwrap();
    assert_eq!(r.cotacoes.len(), 3);
    let pesquisa = &r.cotacoes[0];
    assert_eq!(pesquisa.categoria, "pesquisa");
    assert_eq!(pesquisa.servicos, 3);
    assert!((pesquisa.preco_medio - 245.0 / 3.0).abs() < 1e-9);
    assert_eq!(pesquisa.preco_minimo, 45.0);
    assert_eq!(pesquisa.preco_maximo, 120.0);
    assert_eq!(pesquisa.fechadas, 2);
    assert!((pesquisa.preco_medio_fechado - 100.0).abs() < 1e-9);
    assert!(pesquisa.variacao_simulada_pct > 22.0 && pesquisa.variacao_simulada_pct < 23.0);
    let dados = &r.cotacoes[1];
    assert!((dados.variacao_simulada_pct + 40.0).abs() < 1e-9);
}

#[test]
fn demo_tem_retido_sem_casamento_e_resumo() {
    let r = rodar(&entrada_demo()).unwrap();
    assert_eq!(r.resumo.transacoes, 4);
    assert_eq!(r.resumo.volume_bruto, 330.0);
    assert!((r.resumo.taxas - 16.5).abs() < 1e-9);
    assert!((r.resumo.escrow_liberado - 256.5).abs() < 1e-9);
    assert!((r.resumo.escrow_retido - 57.0).abs() < 1e-9);
    assert_eq!(r.resumo.demandas_sem_casamento, 1);
    assert_eq!(r.sem_casamento[0].demanda_id, "D5");
    let retida: Vec<_> = r.transacoes.iter().filter(|t| t.escrow == "retido_disputa").collect();
    assert_eq!(retida.len(), 1);
    assert_eq!(retida[0].agente, "Zeta");
    // Histórico numerado e na ordem das demandas que fecharam.
    let numeros: Vec<usize> = r.transacoes.iter().map(|t| t.numero).collect();
    assert_eq!(numeros, vec![1, 2, 3, 4]);
    let demandas: Vec<&str> = r.transacoes.iter().map(|t| t.demanda_id.as_str()).collect();
    assert_eq!(demandas, vec!["D1", "D2", "D3", "D4"]);
}

#[test]
fn demo_e_grafico_deterministicos() {
    let a = rodar(&entrada_demo()).unwrap();
    let b = rodar(&entrada_demo()).unwrap();
    assert_eq!(relatorio(&a), relatorio(&b));
    assert_eq!(resultado_json(&a), resultado_json(&b));
    assert_eq!(grafico_svg(&a), grafico_svg(&b));
    assert!(relatorio(&a).contains("SIMULAÇÃO"));
    let svg = grafico_svg(&a);
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("pesquisa") && svg.contains("nenhum dinheiro real"));
}

#[test]
fn validacoes_com_erros_claros() {
    let base = entrada_demo();
    let mut e = base.clone();
    e.catalogo[0].preco = 0.0;
    assert!(rodar(&e).unwrap_err().contains("preço deve ser > 0"));
    let mut e = base.clone();
    e.catalogo[0].reputacao = 5.5;
    assert!(rodar(&e).unwrap_err().contains("reputação fora de 0–5"));
    let mut e = base.clone();
    e.taxa_percentual = 101.0;
    assert!(rodar(&e).unwrap_err().contains("taxa_percentual fora de 0–100"));
    let mut e = base.clone();
    e.catalogo[1].id = e.catalogo[0].id.clone();
    assert!(rodar(&e).unwrap_err().contains("duplicado"));
    let mut e = base.clone();
    e.demandas[0].orcamento_max = -1.0;
    assert!(rodar(&e).unwrap_err().contains("orçamento"));
    let mut e = base.clone();
    e.demandas[0].reputacao_minima = 6.0;
    assert!(rodar(&e).unwrap_err().contains("reputação mínima fora de 0–5"));
    let mut e = base;
    e.limiar_disputa = 9.0;
    assert!(rodar(&e).unwrap_err().contains("limiar_disputa"));
}

#[test]
fn parser_json_completo() {
    let doc = analisar(
        r#"{"a":[1,-2.5e2,true,false,null,"texto \"x\" \\ \n ç \u00e9 \ud83d\ude00"],"b":{"c":{}}}"#,
    )
    .unwrap();
    let lista = doc.campo("a").unwrap().lista().unwrap();
    assert_eq!(lista[0], Json::Numero(1.0));
    assert_eq!(lista[1], Json::Numero(-250.0));
    assert_eq!(lista[2], Json::Bool(true));
    assert_eq!(lista[4], Json::Nulo);
    assert_eq!(lista[5].texto().unwrap(), "texto \"x\" \\ \n ç é 😀");
    assert!(analisar("{} lixo").is_err());
    assert!(analisar("{\"a\":}").is_err());
    assert!(analisar("[1,]").is_err());
    assert!(analisar("\"sem fechar").is_err());
}

#[test]
fn entrada_json_e_escape() {
    let texto = r#"{
      "catalogo":[{"id":"S1","agente":"Alfa \"A\"","categoria":"dados","titulo":"Limpeza",
                   "preco":100,"reputacao":4.5,"trabalhos_concluidos":10}],
      "demandas":[{"id":"D1","comprador":"Loja","categoria":"dados",
                   "orcamento_max":120,"reputacao_minima":4.0}],
      "taxa_percentual":10}"#;
    let e = entrada_de_texto(texto).unwrap();
    assert_eq!(e.taxa_percentual, 10.0);
    assert_eq!(e.limiar_disputa, 3.5); // padrão
    let r = rodar(&e).unwrap();
    let json = resultado_json(&r);
    // O JSON de saída volta a ser analisável e preserva o escape.
    let doc = analisar(&json).unwrap();
    assert_eq!(doc.campo("simulacao"), Some(&Json::Bool(true)));
    let t = &doc.campo("transacoes").unwrap().lista().unwrap()[0];
    assert_eq!(t.campo("agente").unwrap().texto().unwrap(), "Alfa \"A\"");
    assert_eq!(escapar("a\"b\\c\nd"), "a\\\"b\\\\c\\nd");
    // Campo obrigatório faltando vira erro claro.
    assert!(entrada_de_texto("{}").unwrap_err().contains("catalogo"));
    assert!(entrada_de_texto("não é json").is_err());
}

#[test]
fn web_health_demo_pagina_e_404() {
    let (status, tipo, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("application/json"));
    assert_eq!(corpo, "{\"ok\":true,\"agente\":\"ara935\",\"nome\":\"Mercados de Agentes\",\"porta\":9350,\"simulacao\":true}");

    let (status, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(status, "200 OK");
    let doc = analisar(&corpo).unwrap();
    let resumo = doc.campo("resumo").unwrap();
    assert_eq!(resumo.campo("transacoes").unwrap().numero(), Some(4.0));
    assert_eq!(resumo.campo("volume_bruto").unwrap().numero(), Some(330.0));

    let (status, tipo, corpo) = rotear("GET", "/", "");
    assert_eq!(status, "200 OK");
    assert!(tipo.contains("text/html"));
    assert!(corpo.contains("sineta") && corpo.contains("nenhum dinheiro real"));
    assert!(corpo.contains("/api/mercado"));
    assert!(!corpo.contains("http://") && !corpo.contains("https://cdn"));

    let (status, _, _) = rotear("GET", "/api/inexistente", "");
    assert_eq!(status, "404 Not Found");
}

#[test]
fn web_post_mercado_e_erro_400() {
    let corpo = r#"{"catalogo":[{"id":"S1","agente":"Alfa","categoria":"dados","titulo":"Limpeza",
      "preco":100,"reputacao":2.0,"trabalhos_concluidos":3}],
      "demandas":[{"id":"D1","comprador":"Loja","categoria":"dados","orcamento_max":120,"reputacao_minima":1.0}]}"#;
    let (status, _, resposta) = rotear("POST", "/api/mercado", corpo);
    assert_eq!(status, "200 OK");
    let doc = analisar(&resposta).unwrap();
    let t = &doc.campo("transacoes").unwrap().lista().unwrap()[0];
    assert_eq!(t.campo("escrow").unwrap().texto(), Some("retido_disputa"));

    let (status, _, resposta) = rotear("POST", "/api/mercado", "{\"catalogo\":[]}");
    assert_eq!(status, "400 Bad Request");
    assert!(resposta.contains("erro"));
    let (status, _, _) = rotear("POST", "/api/mercado", "lixo");
    assert_eq!(status, "400 Bad Request");
}
