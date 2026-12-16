//! Pregão fictício da demo: 8 serviços em 3 categorias, 5 demandas —
//! inclui um escrow retido (disputa simulada) e uma demanda sem
//! casamento. Tudo inventado, determinístico, sem relógio real.

use crate::mercado::{Demanda, Entrada, Servico, LIMIAR_PADRAO, TAXA_PADRAO};

fn s(id: &str, agente: &str, categoria: &str, titulo: &str, preco: f64, reputacao: f64, trabalhos: u32) -> Servico {
    Servico {
        id: id.into(),
        agente: agente.into(),
        categoria: categoria.into(),
        titulo: titulo.into(),
        preco,
        reputacao,
        trabalhos_concluidos: trabalhos,
    }
}

fn d(id: &str, comprador: &str, categoria: &str, orcamento_max: f64, reputacao_minima: f64) -> Demanda {
    Demanda {
        id: id.into(),
        comprador: comprador.into(),
        categoria: categoria.into(),
        orcamento_max,
        reputacao_minima,
    }
}

pub fn entrada_demo() -> Entrada {
    Entrada {
        catalogo: vec![
            s("S1", "Alfa", "pesquisa", "Pesquisa profunda com fontes", 120.0, 4.8, 42),
            s("S2", "Beta", "pesquisa", "Varredura web comentada", 80.0, 4.2, 25),
            s("S3", "Gama", "pesquisa", "Levantamento rápido", 45.0, 3.0, 8),
            s("S4", "Delta", "dados", "Limpeza de planilhas", 90.0, 4.6, 38),
            s("S5", "Épsilon", "dados", "Painel de indicadores", 150.0, 4.9, 51),
            s("S6", "Zeta", "dados", "Extração de tabelas", 60.0, 2.9, 5),
            s("S7", "Eta", "texto", "Revisão técnica", 70.0, 4.4, 30),
            s("S8", "Teta", "texto", "Resumo executivo", 55.0, 3.8, 17),
        ],
        demandas: vec![
            d("D1", "Loja Aurora", "pesquisa", 100.0, 4.0),
            d("D2", "Editora Prisma", "texto", 80.0, 4.0),
            d("D3", "Clínica Horizonte", "dados", 70.0, 2.5),
            d("D4", "Oficina Central", "pesquisa", 130.0, 4.5),
            d("D5", "Museu Litoral", "dados", 40.0, 4.0),
        ],
        taxa_percentual: TAXA_PADRAO,
        limiar_disputa: LIMIAR_PADRAO,
    }
}
