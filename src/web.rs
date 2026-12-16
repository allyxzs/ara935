//! Servidor web local (só 127.0.0.1:9350) e o quadro-negro do pregão.
//! Sem CDN, sem fontes externas: CSS/SVG desenhados à mão. A página
//! toca a sineta, chama a API local e risca as cotações a giz.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::exemplo::entrada_demo;
use crate::json::escapar;
use crate::mercado::{entrada_de_texto, resultado_json, rodar};

pub const PORTA_PADRAO: u16 = 9350;
const JSON: &str = "application/json; charset=utf-8";

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!(
        "ARA 935 · Mercados de Agentes (simulação) — quadro do pregão em http://127.0.0.1:{}/ (Ctrl+C para fechar)",
        porta
    );
    for fluxo in listener.incoming() {
        match fluxo {
            Ok(mut s) => {
                let _ = atender(&mut s);
            }
            Err(_) => continue,
        }
    }
    Ok(())
}

fn atender(s: &mut TcpStream) -> std::io::Result<()> {
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    let mut fim_cabecalho: Option<usize> = None;
    let mut tamanho_corpo = 0usize;
    loop {
        let lidos = s.read(&mut buf)?;
        if lidos == 0 {
            break;
        }
        dados.extend_from_slice(&buf[..lidos]);
        if dados.len() > 262_144 {
            break;
        }
        if fim_cabecalho.is_none() {
            if let Some(pos) = dados.windows(4).position(|w| w == b"\r\n\r\n") {
                fim_cabecalho = Some(pos + 4);
                let cab = String::from_utf8_lossy(&dados[..pos]).to_lowercase();
                for linha in cab.lines() {
                    if let Some(v) = linha.strip_prefix("content-length:") {
                        tamanho_corpo = v.trim().parse().unwrap_or(0);
                    }
                }
            }
        }
        if let Some(fim) = fim_cabecalho {
            if dados.len() >= fim + tamanho_corpo {
                break;
            }
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.split_whitespace();
    let metodo = partes.next().unwrap_or("").to_string();
    let caminho = partes.next().unwrap_or("/").to_string();
    let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    let (status, tipo, texto) = rotear(&metodo, &caminho, &corpo);
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        texto.len(),
        texto
    );
    s.write_all(resposta.as_bytes())
}

fn erro(status: &'static str, msg: &str) -> (&'static str, &'static str, String) {
    (status, JSON, format!("{{\"erro\":\"{}\"}}", escapar(msg)))
}

/// Roteamento puro, testável sem socket: (status, content-type, corpo).
pub fn rotear(metodo: &str, caminho: &str, corpo: &str) -> (&'static str, &'static str, String) {
    let rota = caminho.split('?').next().unwrap_or("/");
    match (metodo, rota) {
        ("GET", "/") => ("200 OK", "text/html; charset=utf-8", pagina()),
        ("GET", "/api/health") => (
            "200 OK",
            JSON,
            "{\"ok\":true,\"agente\":\"ara935\",\"nome\":\"Mercados de Agentes\",\"porta\":9350,\"simulacao\":true}"
                .to_string(),
        ),
        ("GET", "/api/demo") => match rodar(&entrada_demo()) {
            Ok(r) => ("200 OK", JSON, resultado_json(&r)),
            Err(e) => erro("500 Internal Server Error", &e),
        },
        ("POST", "/api/mercado") => match entrada_de_texto(corpo).and_then(|e| rodar(&e)) {
            Ok(r) => ("200 OK", JSON, resultado_json(&r)),
            Err(e) => erro("400 Bad Request", &e),
        },
        _ => erro("404 Not Found", "rota não existe neste pregão"),
    }
}

fn pagina() -> String {
    PAGINA.to_string()
}

const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 935 · Mercados de Agentes — pregão simulado</title>
<style>
  * { box-sizing: border-box; }
  body { margin:0; background:#2a1d12; background-image:repeating-linear-gradient(90deg,#2a1d12 0 90px,#31221500 90px 92px),linear-gradient(#332416,#241809);
         font-family: Georgia, 'Times New Roman', serif; color:#f2ead8; padding:22px 14px 0; }
  .quadro { max-width:1020px; margin:0 auto; background:#20312a; border:14px solid #6e4f2a; outline:3px solid #4a3419;
            box-shadow:0 18px 40px #000a, inset 0 0 90px #00000055; padding:22px 30px 18px; position:relative; }
  .quadro:before { content:""; position:absolute; inset:0; pointer-events:none; opacity:.16;
    background:radial-gradient(ellipse 340px 90px at 22% 30%, #fff 0, transparent 70%),
               radial-gradient(ellipse 260px 70px at 78% 68%, #fff 0, transparent 70%); }
  header { display:flex; align-items:center; gap:18px; border-bottom:2px dashed #e8e2cf88; padding-bottom:12px; }
  h1 { margin:0; font-size:31px; letter-spacing:.5px; text-shadow:0 0 1px #fff; }
  .sub { margin:4px 0 0; color:#cdbf9f; font-style:italic; }
  .selo { margin-left:auto; transform:rotate(3deg); border:2px solid #e9cf8f; color:#e9cf8f; padding:7px 10px;
          font-size:13px; text-align:center; max-width:230px; background:#00000033; }
  .sineta { flex:0 0 auto; transform-origin:50% 8%; }
  .sineta.tocando { animation: badala .45s ease-in-out 4; }
  @keyframes badala { 0%,100%{transform:rotate(0)} 25%{transform:rotate(13deg)} 75%{transform:rotate(-13deg)} }
  .controles { display:flex; flex-wrap:wrap; gap:16px 26px; align-items:end; padding:16px 2px 4px; position:relative; z-index:1; }
  label { font-size:14px; color:#cdbf9f; display:block; }
  input[type=number] { width:86px; background:transparent; border:none; border-bottom:2px solid #e8e2cf; color:#fff;
                       font:20px Georgia,serif; padding:2px 4px; text-align:center; }
  button { font:18px Georgia,serif; background:#c9973f; color:#2a1c07; border:2px solid #8a6420; border-radius:3px;
           padding:9px 20px; cursor:pointer; box-shadow:0 3px 0 #6e4f16; }
  button:active { transform:translateY(2px); box-shadow:0 1px 0 #6e4f16; }
  .preset { background:transparent; color:#e9cf8f; border:1px dashed #e9cf8f; box-shadow:none; font-size:15px; padding:7px 13px; }
  h2 { font-size:20px; margin:22px 0 8px; color:#e9cf8f; letter-spacing:1px; }
  table { width:100%; border-collapse:collapse; font-size:16px; }
  th { text-align:left; color:#cdbf9f; font-weight:normal; font-style:italic; border-bottom:1px solid #e8e2cf66; padding:5px 8px; }
  td { padding:6px 8px; border-bottom:1px dotted #e8e2cf33; }
  .num { text-align:right; font-variant-numeric:tabular-nums; }
  .sobe { color:#a8d89a; } .desce { color:#e8a08a; }
  .resumo { font-size:17px; line-height:1.65; }
  .resumo b { color:#e9cf8f; font-weight:normal; }
  .retido { color:#e8a08a; }
  .fita { max-width:1020px; margin:0 auto; background:#efe6cf; color:#3a2c14; overflow:hidden; white-space:nowrap;
          border-left:14px solid #6e4f2a; border-right:14px solid #6e4f2a; padding:9px 0;
          font-family:'Courier New',monospace; font-size:15px; }
  .fita span { display:inline-block; padding-left:100%; animation:corre 30s linear infinite; }
  @keyframes corre { to { transform:translateX(-100%); } }
  .rodape { max-width:1020px; margin:12px auto 26px; color:#c8b48c; font-size:14px; font-style:italic; }
  .erro { color:#e8a08a; min-height:20px; }
  @media (max-width:640px){ h1{font-size:23px} .selo{display:none} table{font-size:13px} .quadro{padding:16px} }
</style>
</head>
<body>
<div class="quadro">
  <header>
    <svg class="sineta" id="sineta" width="74" height="92" viewBox="0 0 74 92" aria-label="sineta de latão">
      <rect x="34" y="2" width="6" height="16" fill="#8a6420"/>
      <circle cx="37" cy="8" r="6" fill="#c9973f" stroke="#8a6420"/>
      <path d="M37 16 C22 22 16 38 15 56 L12 68 L62 68 L59 56 C58 38 52 22 37 16 Z" fill="#d9ab4a" stroke="#8a6420" stroke-width="2"/>
      <path d="M22 30 C19 40 18 50 18 60" fill="none" stroke="#f4dc9a" stroke-width="4" stroke-linecap="round"/>
      <rect x="9" y="68" width="56" height="6" rx="3" fill="#b8862f" stroke="#8a6420"/>
      <circle cx="37" cy="83" r="7" fill="#8a6420"/>
    </svg>
    <div>
      <h1>ARA 935 · Mercados de Agentes</h1>
      <p class="sub">pregão de serviços entre agentes — cotações a giz, escrow na fita</p>
    </div>
    <div class="selo">SIMULAÇÃO / modelo de brinquedo<br>nenhum dinheiro real</div>
  </header>

  <div class="controles">
    <div><label for="taxa">taxa da plataforma (%)</label>
      <input type="number" id="taxa" value="5" min="0" max="100" step="0.5"></div>
    <div><label for="extra">orçamento extra das demandas (%)</label>
      <input type="number" id="extra" value="0" min="-90" max="500" step="5"></div>
    <div><label for="limiar">limiar de disputa (reputação)</label>
      <input type="number" id="limiar" value="3.5" min="0" max="5" step="0.1"></div>
    <button id="abrir">Abrir pregão (tocar a sineta)</button>
    <button class="preset" id="preset">preset: orçamentos +50%</button>
  </div>
  <p class="erro" id="erro"></p>

  <h2>COTAÇÕES POR CATEGORIA <small>(variação simulada vs. abertura)</small></h2>
  <table><thead><tr><th>categoria</th><th class="num">serviços</th><th class="num">médio catálogo</th>
    <th class="num">mín–máx</th><th class="num">fechadas</th><th class="num">médio fechado</th><th class="num">variação simulada</th></tr></thead>
    <tbody id="cotacoes"></tbody></table>

  <h2>FITA DE TRANSAÇÕES <small>(escrow simulado)</small></h2>
  <table><thead><tr><th>#</th><th>comprador → agente</th><th>serviço</th><th class="num">preço</th>
    <th class="num">taxa</th><th class="num">líquido</th><th>escrow</th></tr></thead>
    <tbody id="transacoes"></tbody></table>
  <p id="sem"></p>
  <p class="resumo" id="resumo"></p>
</div>
<div class="fita"><span id="fita">··· abrindo o pregão simulado ···</span></div>
<p class="rodape">Catálogo e demandas fictícios, créditos fictícios (cf). Não é um mercado real,
não movimenta dinheiro e não é recomendação de investimento. Tudo roda só nesta máquina (127.0.0.1:9350).</p>

<script>
"use strict";
let base = null;
const $ = id => document.getElementById(id);
const esc = s => String(s).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const cf = n => n.toLocaleString("pt-BR",{minimumFractionDigits:2,maximumFractionDigits:2}) + " cf";

function desenhar(r) {
  $("cotacoes").innerHTML = r.cotacoes.map(c => {
    const v = c.variacao_simulada_pct;
    const cls = v > 0 ? "sobe" : (v < 0 ? "desce" : "");
    const sinal = v > 0 ? "+" : "";
    return `<tr><td>${esc(c.categoria)}</td><td class="num">${c.servicos}</td>
      <td class="num">${cf(c.preco_medio)}</td><td class="num">${cf(c.preco_minimo)} – ${cf(c.preco_maximo)}</td>
      <td class="num">${c.fechadas}</td><td class="num">${c.fechadas ? cf(c.preco_medio_fechado) : "—"}</td>
      <td class="num ${cls}">${c.fechadas ? sinal + v.toLocaleString("pt-BR",{minimumFractionDigits:2}) + "%" : "—"}</td></tr>`;
  }).join("");
  $("transacoes").innerHTML = r.transacoes.map(t =>
    `<tr><td>${t.numero}</td><td>${esc(t.comprador)} → ${esc(t.agente)}</td>
     <td>${esc(t.titulo)} <small>(${esc(t.categoria)})</small></td>
     <td class="num">${cf(t.preco)}</td><td class="num">${cf(t.taxa)}</td><td class="num">${cf(t.liquido_vendedor)}</td>
     <td class="${t.escrow === "liberado" ? "" : "retido"}">${t.escrow === "liberado" ? "liberado" : "RETIDO · disputa simulada"}</td></tr>`
  ).join("") || '<tr><td colspan="7">nenhuma transação fechou</td></tr>';
  $("sem").innerHTML = r.sem_casamento.map(s =>
    `sem casamento: <b>${esc(s.comprador)}</b> (${esc(s.categoria)}) — ${esc(s.motivo)}`).join("<br>");
  const x = r.resumo;
  $("resumo").innerHTML =
    `transações <b>${x.transacoes}</b> · volume bruto <b>${cf(x.volume_bruto)}</b> · taxas <b>${cf(x.taxas)}</b><br>` +
    `escrow liberado <b>${cf(x.escrow_liberado)}</b> · escrow retido <b>${cf(x.escrow_retido)}</b> · ` +
    `reputação média dos vendedores <b>${x.reputacao_media_vendedores.toLocaleString("pt-BR",{minimumFractionDigits:2})}</b>`;
  $("fita").textContent = r.transacoes.map(t =>
    `#${t.numero} ${t.categoria.toUpperCase()} ${t.preco.toFixed(2)}cf ${t.comprador}→${t.agente} escrow:${t.escrow}`
  ).join("  +++  ") + "  +++  SIMULAÇÃO — nenhum dinheiro real  +++";
}

async function abrir() {
  $("erro").textContent = "";
  const sineta = $("sineta");
  sineta.classList.remove("tocando"); void sineta.offsetWidth; sineta.classList.add("tocando");
  try {
    if (!base) {
      const r0 = await fetch("/api/demo");
      base = await r0.json();
    }
    const extra = 1 + Number($("extra").value || 0) / 100;
    const corpo = {
      catalogo: base.catalogo,
      demandas: base.demandas.map(d => ({...d, orcamento_max: Math.round(d.orcamento_max * extra * 100) / 100})),
      taxa_percentual: Number($("taxa").value),
      limiar_disputa: Number($("limiar").value)
    };
    const resp = await fetch("/api/mercado", {method:"POST", headers:{"Content-Type":"application/json"}, body: JSON.stringify(corpo)});
    const dados = await resp.json();
    if (!resp.ok) throw new Error(dados.erro || ("HTTP " + resp.status));
    desenhar(dados);
  } catch (e) {
    $("erro").textContent = "erro: " + e.message;
  }
}
$("abrir").addEventListener("click", abrir);
$("preset").addEventListener("click", () => { $("extra").value = 50; abrir(); });
fetch("/api/demo").then(r => r.json()).then(r => { base = r; desenhar(r); })
  .catch(e => { $("erro").textContent = "erro: " + e.message; });
</script>
</body>
</html>
"##;
