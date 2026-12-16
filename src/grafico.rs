//! Gráfico SVG determinístico gerado pelo próprio código: por categoria,
//! preço médio do catálogo (giz) × preço médio fechado (latão).

use crate::mercado::{fmt2, Resultado};

fn escapar_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub fn grafico_svg(r: &Resultado) -> String {
    let largura = 860;
    let altura = 120 + r.cotacoes.len() * 92 + 40;
    let maximo = r
        .cotacoes
        .iter()
        .map(|c| c.preco_medio.max(c.preco_medio_fechado))
        .fold(1.0f64, f64::max);
    let x0 = 170.0;
    let largura_max = 560.0;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        largura, altura, largura, altura
    ));
    out.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#20312a\"/>\n");
    out.push_str(&format!("<rect x=\"10\" y=\"10\" width=\"840\" height=\"{}\" fill=\"none\" stroke=\"#7a5a34\" stroke-width=\"6\"/>\n", altura - 20));
    out.push_str("<text x=\"430\" y=\"48\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"26\" fill=\"#f2ead8\">ARA 935 · Cotações do pregão simulado</text>\n");
    out.push_str("<text x=\"430\" y=\"76\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#cdbf9f\">preço médio por categoria — catálogo (giz) × fechado (latão) · créditos fictícios</text>\n");
    for (i, c) in r.cotacoes.iter().enumerate() {
        let y = 110.0 + i as f64 * 92.0;
        let w_cat = c.preco_medio / maximo * largura_max;
        let w_fec = c.preco_medio_fechado / maximo * largura_max;
        out.push_str(&format!(
            "<text x=\"160\" y=\"{:.0}\" text-anchor=\"end\" font-family=\"Georgia,serif\" font-size=\"19\" fill=\"#f2ead8\">{}</text>\n",
            y + 22.0,
            escapar_xml(&c.categoria)
        ));
        out.push_str(&format!(
            "<rect x=\"{:.0}\" y=\"{:.0}\" width=\"{:.1}\" height=\"22\" fill=\"#e8e2cf\"/>\n",
            x0, y, w_cat
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#f2ead8\">{} cf</text>\n",
            x0 + w_cat + 8.0,
            y + 17.0,
            fmt2(c.preco_medio)
        ));
        out.push_str(&format!(
            "<rect x=\"{:.0}\" y=\"{:.0}\" width=\"{:.1}\" height=\"22\" fill=\"#c9973f\"/>\n",
            x0,
            y + 30.0,
            w_fec
        ));
        let rotulo = if c.fechadas == 0 {
            "sem fechamento".to_string()
        } else {
            format!("{} cf ({}{}%)", fmt2(c.preco_medio_fechado), if c.variacao_simulada_pct > 0.0 { "+" } else { "" }, fmt2(c.variacao_simulada_pct))
        };
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.0}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#e9cf8f\">{}</text>\n",
            x0 + w_fec + 8.0,
            y + 47.0,
            escapar_xml(&rotulo)
        ));
    }
    out.push_str(&format!(
        "<text x=\"430\" y=\"{}\" text-anchor=\"middle\" font-family=\"Georgia,serif\" font-size=\"14\" fill=\"#cdbf9f\">simulação / modelo de brinquedo — nenhum dinheiro real</text>\n</svg>\n",
        altura - 22
    ));
    out
}
