//! CLI do ARA 935 · Mercados de Agentes (pregão SIMULADO):
//! demo, mercado, cotacoes, grafico, serve, --version/--help.

use std::process::ExitCode;

use ara935::exemplo::entrada_demo;
use ara935::grafico::grafico_svg;
use ara935::mercado::{entrada_de_texto, relatorio, relatorio_cotacoes, rodar, Entrada, Resultado};
use ara935::web::{servir, PORTA_PADRAO};

const VERSAO: &str = "ara935 1.0.0";

const AJUDA: &str = "\
ARA 935 · Mercados de Agentes — pregão de serviços entre agentes
SIMULAÇÃO / modelo de brinquedo: catálogo fictício, créditos fictícios,
escrow simulado. Nenhum dinheiro real, nenhuma recomendação de investimento.

Uso:
  ara935 demo                          pregão fictício de demonstração
  ara935 mercado [arquivo.json]        roda o pregão (padrão: a demo)
  ara935 cotacoes [arquivo.json]       só o quadro de cotações por categoria
  ara935 grafico [arquivo.json] [saida.svg]
                                       barras catálogo × fechado em SVG
                                       (padrão: demo -> assets/grafico.svg)
  ara935 serve [porta]                 quadro-negro em http://127.0.0.1:9350/
  ara935 --version                     versão
  ara935 --help                        esta ajuda

Formato do arquivo JSON:
  {\"catalogo\": [{\"id\":\"S1\",\"agente\":\"Alfa\",\"categoria\":\"pesquisa\",
                 \"titulo\":\"Pesquisa profunda\",\"preco\":120,
                 \"reputacao\":4.8,\"trabalhos_concluidos\":42}],
   \"demandas\": [{\"id\":\"D1\",\"comprador\":\"Loja Aurora\",\"categoria\":\"pesquisa\",
                 \"orcamento_max\":130,\"reputacao_minima\":4.0}],
   \"taxa_percentual\": 5, \"limiar_disputa\": 3.5}

Casamento: categoria igual, preço <= orçamento, reputação >= mínima,
cada serviço vende uma vez; vence a maior pontuação
reputacao*20 - (preco/orcamento)*10 + min(trabalhos,50)/10.
Escrow simulado: depositado -> liberado, ou retido em disputa simulada
se a reputação do vendedor ficar abaixo do limiar. Taxa descontada do
vendedor; o comprador paga o preço.

Exemplos:
  ara935 mercado exemplo/mercado.json
  ara935 cotacoes exemplo/mercado.json
  ara935 grafico exemplo/mercado.json /tmp/cotacoes.svg

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1 e não há rede,
contas nem telemetria. Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {}", msg);
    ExitCode::from(2)
}

fn carregar(arquivo: Option<&str>) -> Result<Entrada, String> {
    match arquivo {
        None => Ok(entrada_demo()),
        Some(caminho) => {
            let texto = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não consegui ler '{}': {}", caminho, e))?;
            entrada_de_texto(&texto)
        }
    }
}

fn rodar_arquivo(arquivo: Option<&str>) -> Result<Resultado, String> {
    rodar(&carregar(arquivo)?)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto: Vec<&str> = if args.is_empty() {
        Vec::new()
    } else {
        args[1..].iter().map(|s| s.as_str()).collect()
    };

    match comando {
        "--help" | "-h" | "help" => {
            println!("{}", AJUDA);
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("{}", VERSAO);
            ExitCode::SUCCESS
        }
        "demo" => match rodar(&entrada_demo()) {
            Ok(r) => {
                print!("{}", relatorio(&r));
                ExitCode::SUCCESS
            }
            Err(e) => erro(&e),
        },
        "mercado" | "cotacoes" => match rodar_arquivo(resto.first().copied()) {
            Ok(r) => {
                print!(
                    "{}",
                    if comando == "mercado" {
                        relatorio(&r)
                    } else {
                        relatorio_cotacoes(&r)
                    }
                );
                ExitCode::SUCCESS
            }
            Err(e) => erro(&e),
        },
        "grafico" => {
            // grafico [arquivo.json] [saida.svg] — um .svg solto é a saída.
            let (arquivo, saida) = match resto.as_slice() {
                [] => (None, "assets/grafico.svg"),
                [um] if um.ends_with(".svg") => (None, *um),
                [um] => (Some(*um), "assets/grafico.svg"),
                [a, b, ..] => (Some(*a), *b),
            };
            match rodar_arquivo(arquivo) {
                Ok(r) => match std::fs::write(saida, grafico_svg(&r)) {
                    Ok(()) => {
                        println!("quadro de cotações gravado em {}", saida);
                        ExitCode::SUCCESS
                    }
                    Err(e) => erro(&format!("não consegui gravar '{}': {}", saida, e)),
                },
                Err(e) => erro(&e),
            }
        }
        "serve" => {
            let porta = match resto.first() {
                None => PORTA_PADRAO,
                Some(v) => match v.parse::<u16>() {
                    Ok(p) => p,
                    Err(_) => return erro(&format!("porta inválida: '{}'", v)),
                },
            };
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&format!("não consegui subir o servidor: {}", e)),
            }
        }
        outro => erro(&format!(
            "comando desconhecido: '{}' (tente ara935 --help)",
            outro
        )),
    }
}
