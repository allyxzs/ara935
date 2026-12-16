//! Núcleo do pregão SIMULADO de serviços de agentes.
//!
//! Modelo de brinquedo, determinístico e offline: catálogo fictício,
//! casamento oferta×demanda por pontuação documentada, escrow simulado
//! (depositado → liberado, ou retido em "disputa simulada"), taxa da
//! plataforma e cotações por categoria. Nenhum dinheiro real circula.

use std::collections::BTreeSet;

use crate::json::{aspas, num, Json};

pub const TAXA_PADRAO: f64 = 5.0;
pub const LIMIAR_PADRAO: f64 = 3.5;
pub const REFERENCIA: &str = "pregão fictício de referência (data fixa, sem relógio real)";

#[derive(Debug, Clone, PartialEq)]
pub struct Servico {
    pub id: String,
    pub agente: String,
    pub categoria: String,
    pub titulo: String,
    pub preco: f64,
    pub reputacao: f64,
    pub trabalhos_concluidos: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Demanda {
    pub id: String,
    pub comprador: String,
    pub categoria: String,
    pub orcamento_max: f64,
    pub reputacao_minima: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entrada {
    pub catalogo: Vec<Servico>,
    pub demandas: Vec<Demanda>,
    pub taxa_percentual: f64,
    pub limiar_disputa: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Transacao {
    pub numero: usize,
    pub demanda_id: String,
    pub comprador: String,
    pub servico_id: String,
    pub agente: String,
    pub categoria: String,
    pub titulo: String,
    pub preco: f64,
    pub pontuacao: f64,
    pub reputacao: f64,
    pub taxa: f64,
    pub liquido_vendedor: f64,
    pub total_comprador: f64,
    /// "liberado" ou "retido_disputa".
    pub escrow: &'static str,
}

impl Transacao {
    pub fn historico_escrow(&self) -> Vec<&'static str> {
        if self.escrow == "liberado" {
            vec!["depositado", "liberado"]
        } else {
            vec!["depositado", "retido_disputa"]
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemCasamento {
    pub demanda_id: String,
    pub comprador: String,
    pub categoria: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cotacao {
    pub categoria: String,
    pub servicos: usize,
    pub preco_medio: f64,
    pub preco_minimo: f64,
    pub preco_maximo: f64,
    pub fechadas: usize,
    pub preco_medio_fechado: f64,
    /// Variação simulada: (médio fechado − médio do catálogo) / médio do
    /// catálogo × 100. Zero quando nada fechou na categoria.
    pub variacao_simulada_pct: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    pub transacoes: usize,
    pub volume_bruto: f64,
    pub taxas: f64,
    pub escrow_liberado: f64,
    pub escrow_retido: f64,
    pub demandas_sem_casamento: usize,
    pub reputacao_media_vendedores: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub entrada: Entrada,
    pub transacoes: Vec<Transacao>,
    pub sem_casamento: Vec<SemCasamento>,
    pub cotacoes: Vec<Cotacao>,
    pub resumo: Resumo,
}

/// Pontuação do casamento (documentada, determinística):
/// `reputacao*20 − (preco/orcamento_max)*10 + min(trabalhos,50)/10`.
/// Reputação pesa mais; preço perto do teto penaliza; histórico ajuda
/// até o teto de 50 trabalhos. Empate: menor preço, depois menor id.
pub fn pontuacao(s: &Servico, d: &Demanda) -> f64 {
    s.reputacao * 20.0 - (s.preco / d.orcamento_max) * 10.0
        + (s.trabalhos_concluidos.min(50) as f64) / 10.0
}

fn nao_vazio(valor: &str, campo: &str, dono: &str) -> Result<(), String> {
    if valor.trim().is_empty() {
        Err(format!("{}: campo '{}' não pode ser vazio", dono, campo))
    } else {
        Ok(())
    }
}

pub fn validar(e: &Entrada) -> Result<(), String> {
    if e.catalogo.is_empty() {
        return Err("catálogo vazio: informe ao menos um serviço".into());
    }
    if e.demandas.is_empty() {
        return Err("nenhuma demanda: informe ao menos uma demanda".into());
    }
    if !e.taxa_percentual.is_finite() || !(0.0..=100.0).contains(&e.taxa_percentual) {
        return Err(format!(
            "taxa_percentual fora de 0–100: {}",
            e.taxa_percentual
        ));
    }
    if !e.limiar_disputa.is_finite() || !(0.0..=5.0).contains(&e.limiar_disputa) {
        return Err(format!("limiar_disputa fora de 0–5: {}", e.limiar_disputa));
    }
    let mut ids = BTreeSet::new();
    for s in &e.catalogo {
        nao_vazio(&s.id, "id", "serviço")?;
        if !ids.insert(s.id.clone()) {
            return Err(format!("id de serviço duplicado: '{}'", s.id));
        }
        nao_vazio(&s.agente, "agente", &s.id)?;
        nao_vazio(&s.categoria, "categoria", &s.id)?;
        nao_vazio(&s.titulo, "titulo", &s.id)?;
        if !s.preco.is_finite() || s.preco <= 0.0 {
            return Err(format!("serviço '{}': preço deve ser > 0 (veio {})", s.id, s.preco));
        }
        if !s.reputacao.is_finite() || !(0.0..=5.0).contains(&s.reputacao) {
            return Err(format!(
                "serviço '{}': reputação fora de 0–5 (veio {})",
                s.id, s.reputacao
            ));
        }
    }
    let mut ids = BTreeSet::new();
    for d in &e.demandas {
        nao_vazio(&d.id, "id", "demanda")?;
        if !ids.insert(d.id.clone()) {
            return Err(format!("id de demanda duplicado: '{}'", d.id));
        }
        nao_vazio(&d.comprador, "comprador", &d.id)?;
        nao_vazio(&d.categoria, "categoria", &d.id)?;
        if !d.orcamento_max.is_finite() || d.orcamento_max <= 0.0 {
            return Err(format!(
                "demanda '{}': orçamento máximo deve ser > 0 (veio {})",
                d.id, d.orcamento_max
            ));
        }
        if !d.reputacao_minima.is_finite() || !(0.0..=5.0).contains(&d.reputacao_minima) {
            return Err(format!(
                "demanda '{}': reputação mínima fora de 0–5 (veio {})",
                d.id, d.reputacao_minima
            ));
        }
    }
    Ok(())
}

fn motivo_sem_casamento(e: &Entrada, d: &Demanda, vendidos: &BTreeSet<String>) -> String {
    let da_categoria: Vec<&Servico> = e
        .catalogo
        .iter()
        .filter(|s| s.categoria == d.categoria)
        .collect();
    if da_categoria.is_empty() {
        return format!("categoria '{}' sem serviços no catálogo", d.categoria);
    }
    let livres: Vec<&&Servico> = da_categoria
        .iter()
        .filter(|s| !vendidos.contains(&s.id))
        .collect();
    if livres.is_empty() {
        return "todos os serviços da categoria já foram vendidos neste pregão".into();
    }
    let no_orcamento: Vec<&&&Servico> = livres
        .iter()
        .filter(|s| s.preco <= d.orcamento_max)
        .collect();
    if no_orcamento.is_empty() {
        return format!(
            "nenhum serviço livre dentro do orçamento de {}",
            moeda(d.orcamento_max)
        );
    }
    format!(
        "nenhum serviço no orçamento atinge a reputação mínima {}",
        fmt1(d.reputacao_minima)
    )
}

/// Roda o pregão simulado inteiro. Determinístico: demandas na ordem
/// dada, cada serviço vende no máximo uma vez.
pub fn rodar(e: &Entrada) -> Result<Resultado, String> {
    validar(e)?;
    let mut vendidos: BTreeSet<String> = BTreeSet::new();
    let mut transacoes: Vec<Transacao> = Vec::new();
    let mut sem_casamento: Vec<SemCasamento> = Vec::new();

    for d in &e.demandas {
        let mut candidatos: Vec<&Servico> = e
            .catalogo
            .iter()
            .filter(|s| {
                s.categoria == d.categoria
                    && s.preco <= d.orcamento_max
                    && s.reputacao >= d.reputacao_minima
                    && !vendidos.contains(&s.id)
            })
            .collect();
        candidatos.sort_by(|a, b| {
            pontuacao(b, d)
                .partial_cmp(&pontuacao(a, d))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.preco.partial_cmp(&b.preco).unwrap_or(std::cmp::Ordering::Equal))
                .then(a.id.cmp(&b.id))
        });
        match candidatos.first() {
            None => sem_casamento.push(SemCasamento {
                demanda_id: d.id.clone(),
                comprador: d.comprador.clone(),
                categoria: d.categoria.clone(),
                motivo: motivo_sem_casamento(e, d, &vendidos),
            }),
            Some(s) => {
                vendidos.insert(s.id.clone());
                let taxa = s.preco * e.taxa_percentual / 100.0;
                let escrow = if s.reputacao < e.limiar_disputa {
                    "retido_disputa"
                } else {
                    "liberado"
                };
                transacoes.push(Transacao {
                    numero: transacoes.len() + 1,
                    demanda_id: d.id.clone(),
                    comprador: d.comprador.clone(),
                    servico_id: s.id.clone(),
                    agente: s.agente.clone(),
                    categoria: s.categoria.clone(),
                    titulo: s.titulo.clone(),
                    preco: s.preco,
                    pontuacao: pontuacao(s, d),
                    reputacao: s.reputacao,
                    taxa,
                    liquido_vendedor: s.preco - taxa,
                    total_comprador: s.preco,
                    escrow,
                });
            }
        }
    }

    // Cotações por categoria, na ordem de primeira aparição no catálogo.
    let mut categorias: Vec<String> = Vec::new();
    for s in &e.catalogo {
        if !categorias.contains(&s.categoria) {
            categorias.push(s.categoria.clone());
        }
    }
    let cotacoes: Vec<Cotacao> = categorias
        .iter()
        .map(|cat| {
            let servicos: Vec<&Servico> =
                e.catalogo.iter().filter(|s| &s.categoria == cat).collect();
            let precos: Vec<f64> = servicos.iter().map(|s| s.preco).collect();
            let medio = precos.iter().sum::<f64>() / precos.len() as f64;
            let fechadas: Vec<&Transacao> =
                transacoes.iter().filter(|t| &t.categoria == cat).collect();
            let medio_fechado = if fechadas.is_empty() {
                0.0
            } else {
                fechadas.iter().map(|t| t.preco).sum::<f64>() / fechadas.len() as f64
            };
            Cotacao {
                categoria: cat.clone(),
                servicos: servicos.len(),
                preco_medio: medio,
                preco_minimo: precos.iter().cloned().fold(f64::INFINITY, f64::min),
                preco_maximo: precos.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
                fechadas: fechadas.len(),
                preco_medio_fechado: medio_fechado,
                variacao_simulada_pct: if fechadas.is_empty() {
                    0.0
                } else {
                    (medio_fechado - medio) / medio * 100.0
                },
            }
        })
        .collect();

    let resumo = Resumo {
        transacoes: transacoes.len(),
        volume_bruto: transacoes.iter().map(|t| t.preco).sum(),
        taxas: transacoes.iter().map(|t| t.taxa).sum(),
        escrow_liberado: transacoes
            .iter()
            .filter(|t| t.escrow == "liberado")
            .map(|t| t.liquido_vendedor)
            .sum(),
        escrow_retido: transacoes
            .iter()
            .filter(|t| t.escrow == "retido_disputa")
            .map(|t| t.liquido_vendedor)
            .sum(),
        demandas_sem_casamento: sem_casamento.len(),
        reputacao_media_vendedores: if transacoes.is_empty() {
            0.0
        } else {
            transacoes.iter().map(|t| t.reputacao).sum::<f64>() / transacoes.len() as f64
        },
    };

    Ok(Resultado {
        entrada: e.clone(),
        transacoes,
        sem_casamento,
        cotacoes,
        resumo,
    })
}

// ---------- formatação pt-BR ----------

/// 1234.5 -> "1.234,50"
pub fn fmt2(n: f64) -> String {
    let sinal = if n < 0.0 { "-" } else { "" };
    let texto = format!("{:.2}", n.abs());
    let (inteiro, decimal) = texto.split_once('.').unwrap();
    let mut agrupado = String::new();
    for (i, c) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i) % 3 == 0 {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    format!("{}{},{}", sinal, agrupado, decimal)
}

pub fn fmt1(n: f64) -> String {
    format!("{:.1}", n).replace('.', ",")
}

/// Unidade fictícia do pregão — nunca dinheiro real.
pub fn moeda(n: f64) -> String {
    format!("{} cf", fmt2(n))
}

fn sinal_pct(n: f64) -> String {
    if n > 0.0 {
        format!("+{}%", fmt2(n))
    } else {
        format!("{}%", fmt2(n))
    }
}

pub fn relatorio(r: &Resultado) -> String {
    let e = &r.entrada;
    let mut out = String::new();
    out.push_str("ARA 935 · Mercados de Agentes — pregão de serviços entre agentes\n");
    out.push_str("SIMULAÇÃO / modelo de brinquedo: catálogo fictício, créditos fictícios (cf),\n");
    out.push_str("nenhum dinheiro real, nenhuma conta, nenhuma recomendação de investimento.\n");
    out.push_str(&format!(
        "{}. Taxa da plataforma: {}% · limiar de disputa (escrow retido): reputação < {}\n\n",
        REFERENCIA,
        fmt1(e.taxa_percentual),
        fmt1(e.limiar_disputa)
    ));

    out.push_str(&format!(
        "CATÁLOGO FICTÍCIO ({} serviços)\n",
        e.catalogo.len()
    ));
    for s in &e.catalogo {
        out.push_str(&format!(
            "  {:<4} {:<16} {:<10} {:<34} {:>10}  rep {} · {} trabalhos\n",
            s.id,
            s.agente,
            s.categoria,
            s.titulo,
            moeda(s.preco),
            fmt1(s.reputacao),
            s.trabalhos_concluidos
        ));
    }
    out.push_str(&format!("\nDEMANDAS FICTÍCIAS ({})\n", e.demandas.len()));
    for d in &e.demandas {
        out.push_str(&format!(
            "  {:<4} {:<20} {:<10} orçamento até {:>10} · reputação mínima {}\n",
            d.id,
            d.comprador,
            d.categoria,
            moeda(d.orcamento_max),
            fmt1(d.reputacao_minima)
        ));
    }

    out.push_str("\nFITA DO PREGÃO — transações (escrow simulado: depositado → liberado/retido)\n");
    if r.transacoes.is_empty() {
        out.push_str("  (nenhuma transação fechou)\n");
    }
    for t in &r.transacoes {
        let estado = if t.escrow == "liberado" {
            "escrow liberado"
        } else {
            "escrow RETIDO — disputa simulada (reputação abaixo do limiar)"
        };
        out.push_str(&format!(
            "  #{:<3} {} comprou de {} · {} ({}) · {} · pontuação {}\n       taxa {} · líquido do vendedor {} · total do comprador {} · {}\n",
            t.numero,
            t.comprador,
            t.agente,
            t.titulo,
            t.categoria,
            moeda(t.preco),
            fmt2(t.pontuacao),
            moeda(t.taxa),
            moeda(t.liquido_vendedor),
            moeda(t.total_comprador),
            estado
        ));
    }
    for s in &r.sem_casamento {
        out.push_str(&format!(
            "  sem casamento: {} ({}, {}) — {}\n",
            s.demanda_id, s.comprador, s.categoria, s.motivo
        ));
    }

    out.push_str("\nCOTAÇÕES POR CATEGORIA (variação simulada vs. média de abertura do catálogo)\n");
    for c in &r.cotacoes {
        let fechado = if c.fechadas == 0 {
            "sem fechamento".to_string()
        } else {
            format!(
                "médio fechado {} ({})",
                moeda(c.preco_medio_fechado),
                sinal_pct(c.variacao_simulada_pct)
            )
        };
        out.push_str(&format!(
            "  {:<10} {} serviços · médio {} · mín {} · máx {} · {} fechada(s) · {}\n",
            c.categoria,
            c.servicos,
            moeda(c.preco_medio),
            moeda(c.preco_minimo),
            moeda(c.preco_maximo),
            c.fechadas,
            fechado
        ));
    }

    let x = &r.resumo;
    out.push_str(&format!(
        "\nRESUMO DO PREGÃO (simulado)\n  transações: {} · volume bruto: {} · taxas da plataforma: {}\n  escrow liberado (líquido): {} · escrow retido em disputa simulada (líquido): {}\n  demandas sem casamento: {} · reputação média dos vendedores que fecharam: {}\n",
        x.transacoes,
        moeda(x.volume_bruto),
        moeda(x.taxas),
        moeda(x.escrow_liberado),
        moeda(x.escrow_retido),
        x.demandas_sem_casamento,
        fmt2(x.reputacao_media_vendedores)
    ));
    out
}

pub fn relatorio_cotacoes(r: &Resultado) -> String {
    let mut out = String::new();
    out.push_str("ARA 935 · Cotações do pregão SIMULADO (créditos fictícios, variação simulada)\n");
    for c in &r.cotacoes {
        out.push_str(&format!(
            "  {:<10} {} serviços · médio {} · mín {} · máx {} · {} fechada(s) · médio fechado {} · variação simulada {}\n",
            c.categoria,
            c.servicos,
            moeda(c.preco_medio),
            moeda(c.preco_minimo),
            moeda(c.preco_maximo),
            c.fechadas,
            moeda(c.preco_medio_fechado),
            sinal_pct(c.variacao_simulada_pct)
        ));
    }
    out
}

// ---------- entrada/saída JSON ----------

fn campo_texto(obj: &Json, campo: &str, dono: &str) -> Result<String, String> {
    obj.campo(campo)
        .and_then(|v| v.texto())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("{}: campo '{}' (texto) é obrigatório", dono, campo))
}

fn campo_numero(obj: &Json, campo: &str, dono: &str) -> Result<f64, String> {
    obj.campo(campo)
        .and_then(|v| v.numero())
        .ok_or_else(|| format!("{}: campo '{}' (número) é obrigatório", dono, campo))
}

pub fn entrada_de_json(doc: &Json) -> Result<Entrada, String> {
    let catalogo_json = doc
        .campo("catalogo")
        .and_then(|v| v.lista())
        .ok_or("campo 'catalogo' (lista) é obrigatório")?;
    let demandas_json = doc
        .campo("demandas")
        .and_then(|v| v.lista())
        .ok_or("campo 'demandas' (lista) é obrigatório")?;
    let mut catalogo = Vec::new();
    for (i, item) in catalogo_json.iter().enumerate() {
        let dono = format!("catalogo[{}]", i);
        let trabalhos = campo_numero(item, "trabalhos_concluidos", &dono)?;
        if trabalhos < 0.0 || trabalhos.fract() != 0.0 || trabalhos > u32::MAX as f64 {
            return Err(format!(
                "{}: 'trabalhos_concluidos' deve ser inteiro >= 0",
                dono
            ));
        }
        catalogo.push(Servico {
            id: campo_texto(item, "id", &dono)?,
            agente: campo_texto(item, "agente", &dono)?,
            categoria: campo_texto(item, "categoria", &dono)?,
            titulo: campo_texto(item, "titulo", &dono)?,
            preco: campo_numero(item, "preco", &dono)?,
            reputacao: campo_numero(item, "reputacao", &dono)?,
            trabalhos_concluidos: trabalhos as u32,
        });
    }
    let mut demandas = Vec::new();
    for (i, item) in demandas_json.iter().enumerate() {
        let dono = format!("demandas[{}]", i);
        demandas.push(Demanda {
            id: campo_texto(item, "id", &dono)?,
            comprador: campo_texto(item, "comprador", &dono)?,
            categoria: campo_texto(item, "categoria", &dono)?,
            orcamento_max: campo_numero(item, "orcamento_max", &dono)?,
            reputacao_minima: campo_numero(item, "reputacao_minima", &dono)?,
        });
    }
    let taxa = doc
        .campo("taxa_percentual")
        .or_else(|| doc.campo("taxa"))
        .and_then(|v| v.numero())
        .unwrap_or(TAXA_PADRAO);
    let limiar = doc
        .campo("limiar_disputa")
        .or_else(|| doc.campo("limiar"))
        .and_then(|v| v.numero())
        .unwrap_or(LIMIAR_PADRAO);
    let entrada = Entrada {
        catalogo,
        demandas,
        taxa_percentual: taxa,
        limiar_disputa: limiar,
    };
    validar(&entrada)?;
    Ok(entrada)
}

pub fn entrada_de_texto(texto: &str) -> Result<Entrada, String> {
    entrada_de_json(&crate::json::analisar(texto)?)
}

fn servico_json(s: &Servico) -> String {
    format!(
        "{{\"id\":{},\"agente\":{},\"categoria\":{},\"titulo\":{},\"preco\":{},\"reputacao\":{},\"trabalhos_concluidos\":{}}}",
        aspas(&s.id),
        aspas(&s.agente),
        aspas(&s.categoria),
        aspas(&s.titulo),
        num(s.preco),
        num(s.reputacao),
        s.trabalhos_concluidos
    )
}

fn demanda_json(d: &Demanda) -> String {
    format!(
        "{{\"id\":{},\"comprador\":{},\"categoria\":{},\"orcamento_max\":{},\"reputacao_minima\":{}}}",
        aspas(&d.id),
        aspas(&d.comprador),
        aspas(&d.categoria),
        num(d.orcamento_max),
        num(d.reputacao_minima)
    )
}

pub fn resultado_json(r: &Resultado) -> String {
    let e = &r.entrada;
    let catalogo: Vec<String> = e.catalogo.iter().map(servico_json).collect();
    let demandas: Vec<String> = e.demandas.iter().map(demanda_json).collect();
    let transacoes: Vec<String> = r
        .transacoes
        .iter()
        .map(|t| {
            let hist: Vec<String> = t.historico_escrow().iter().map(|h| aspas(h)).collect();
            format!(
                "{{\"numero\":{},\"demanda_id\":{},\"comprador\":{},\"servico_id\":{},\"agente\":{},\"categoria\":{},\"titulo\":{},\"preco\":{},\"pontuacao\":{},\"reputacao\":{},\"taxa\":{},\"liquido_vendedor\":{},\"total_comprador\":{},\"escrow\":{},\"historico_escrow\":[{}]}}",
                t.numero,
                aspas(&t.demanda_id),
                aspas(&t.comprador),
                aspas(&t.servico_id),
                aspas(&t.agente),
                aspas(&t.categoria),
                aspas(&t.titulo),
                num(t.preco),
                num(t.pontuacao),
                num(t.reputacao),
                num(t.taxa),
                num(t.liquido_vendedor),
                num(t.total_comprador),
                aspas(t.escrow),
                hist.join(",")
            )
        })
        .collect();
    let sem: Vec<String> = r
        .sem_casamento
        .iter()
        .map(|s| {
            format!(
                "{{\"demanda_id\":{},\"comprador\":{},\"categoria\":{},\"motivo\":{}}}",
                aspas(&s.demanda_id),
                aspas(&s.comprador),
                aspas(&s.categoria),
                aspas(&s.motivo)
            )
        })
        .collect();
    let cotacoes: Vec<String> = r
        .cotacoes
        .iter()
        .map(|c| {
            format!(
                "{{\"categoria\":{},\"servicos\":{},\"preco_medio\":{},\"preco_minimo\":{},\"preco_maximo\":{},\"fechadas\":{},\"preco_medio_fechado\":{},\"variacao_simulada_pct\":{}}}",
                aspas(&c.categoria),
                c.servicos,
                num(c.preco_medio),
                num(c.preco_minimo),
                num(c.preco_maximo),
                c.fechadas,
                num(c.preco_medio_fechado),
                num(c.variacao_simulada_pct)
            )
        })
        .collect();
    let x = &r.resumo;
    format!(
        "{{\"simulacao\":true,\"aviso\":\"simulação / modelo de brinquedo — nenhum dinheiro real\",\"referencia\":{},\"taxa_percentual\":{},\"limiar_disputa\":{},\"catalogo\":[{}],\"demandas\":[{}],\"transacoes\":[{}],\"sem_casamento\":[{}],\"cotacoes\":[{}],\"resumo\":{{\"transacoes\":{},\"volume_bruto\":{},\"taxas\":{},\"escrow_liberado\":{},\"escrow_retido\":{},\"demandas_sem_casamento\":{},\"reputacao_media_vendedores\":{}}}}}",
        aspas(REFERENCIA),
        num(e.taxa_percentual),
        num(e.limiar_disputa),
        catalogo.join(","),
        demandas.join(","),
        transacoes.join(","),
        sem.join(","),
        cotacoes.join(","),
        x.transacoes,
        num(x.volume_bruto),
        num(x.taxas),
        num(x.escrow_liberado),
        num(x.escrow_retido),
        x.demandas_sem_casamento,
        num(x.reputacao_media_vendedores)
    )
}
