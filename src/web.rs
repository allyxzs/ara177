//! Servidor local do ARA 177 (só 127.0.0.1:1770), sem crates.
//! Página: escuro grafite, vidro, neon ciano, mapa de tributos como herói.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::json;
use crate::nucleo::{mapa_tributos, resultado_demo, simular, Cenario};

pub const PORTA: u16 = 1770;

pub fn pagina_html() -> String {
    let cartoes: String = mapa_tributos()
        .iter()
        .map(|t| {
            format!(
                "<article class=\"tributo\"><span class=\"esfera\">{}</span><h3>{}</h3>\
                 <p>Sobre {}</p><p class=\"exemplo\">Ex.: {}</p></article>",
                t.esfera, t.nome, t.sobre_o_que, t.exemplo
            )
        })
        .collect();
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 177 — Impostos Explicados</title>
<style>
*{{box-sizing:border-box}}body{{margin:0;font-family:system-ui,sans-serif;color:#ecfeff;
background:radial-gradient(900px 500px at 50% -15%,#164e63 0,transparent 60%),
linear-gradient(170deg,#101418,#0c1013);min-height:100vh}}
header{{display:flex;align-items:center;gap:14px;padding:22px 30px;flex-wrap:wrap}}
.logo{{width:46px;height:46px;border-radius:14px;background:linear-gradient(135deg,#22d3ee,#0891b2);
display:grid;place-items:center;font-weight:900;font-size:18px;color:#06202b;box-shadow:0 0 28px #22d3ee66}}
h1{{font-size:26px;margin:0}}h1 small{{display:block;font-size:13px;color:#8fb6c4;font-weight:500}}
nav{{margin-left:auto;display:flex;gap:8px}}
nav span{{padding:8px 16px;border-radius:999px;border:1px solid #ffffff22;background:#ffffff0d;backdrop-filter:blur(8px);font-size:13px}}
nav span.ativo{{background:#22d3ee;color:#06202b;font-weight:700;border-color:#22d3ee}}
main{{padding:6px 30px 34px;display:grid;gap:18px}}
.mapa{{display:grid;grid-template-columns:repeat(3,1fr);gap:14px}}
@media(max-width:900px){{.mapa{{grid-template-columns:1fr}}}}
.tributo{{background:#ffffff0a;border:1px solid #ffffff1e;border-radius:20px;padding:18px;backdrop-filter:blur(12px)}}
.tributo h3{{margin:10px 0 6px;font-size:18px}}
.tributo p{{margin:4px 0;color:#b9d6e2;font-size:14px}}
.tributo .exemplo{{color:#67e8f9}}
.esfera{{font-size:11px;letter-spacing:.12em;text-transform:uppercase;color:#06202b;
background:#22d3ee;border-radius:999px;padding:3px 10px;font-weight:800}}
.simulacao{{display:grid;grid-template-columns:380px 1fr;gap:18px}}
@media(max-width:900px){{.simulacao{{grid-template-columns:1fr}}}}
.col{{background:#ffffff0a;border:1px solid #ffffff1e;border-radius:22px;padding:22px;backdrop-filter:blur(12px)}}
.col h2{{margin:0 0 4px;font-size:13px;letter-spacing:.14em;text-transform:uppercase;color:#67e8f9}}
.col p.sub{{margin:0 0 8px;color:#8fb6c4;font-size:13px}}
label{{display:block;font-size:12px;color:#8fb6c4;margin:12px 0 4px}}
input{{width:100%;background:#00000055;border:1px solid #ffffff26;border-radius:12px;color:#ecfeff;padding:10px 12px;font:inherit;font-size:14px}}
input:focus{{outline:2px solid #22d3ee;border-color:transparent}}
button{{margin-top:18px;width:100%;padding:14px;border:0;border-radius:14px;font:inherit;font-weight:800;
background:linear-gradient(90deg,#22d3ee,#0891b2);color:#06202b;cursor:pointer;box-shadow:0 6px 24px #22d3ee55}}
.grande{{font-size:58px;font-weight:900;line-height:1;color:#22d3ee;text-shadow:0 0 32px #22d3ee77}}
.linha{{display:flex;justify-content:space-between;padding:10px 0;border-bottom:1px dashed #ffffff1e;font-size:15px}}
.barra{{height:10px;border-radius:99px;background:#ffffff16;overflow:hidden;margin:4px 0 10px}}
.barra i{{display:block;height:100%;background:linear-gradient(90deg,#0891b2,#67e8f9)}}
.alerta{{background:#22d3ee14;border:1px solid #22d3ee55;border-radius:14px;padding:10px 14px;font-size:13px;margin-top:10px}}
footer{{padding:0 30px 26px;color:#5b7a88;font-size:13px}}
</style></head><body>
<header><div class="logo">177</div>
<h1>Impostos Explicados<small>tributos e declarações em linguagem simples — tudo nesta máquina</small></h1>
<nav><span class="ativo">Mapa</span><span>Simulação</span><span>Declaração</span></nav></header>
<main>
<section class="mapa">{cartoes}</section>
<section class="simulacao">
<div class="col"><h2>Simulação fictícia</h2>
<p class="sub">Alíquotas inventadas para aprender os conceitos — não são as reais.</p>
<label>Rótulo do cenário</label><input id="rotulo" value="pessoa assalariada fictícia">
<label>Renda mensal (R$)</label><input id="renda_mensal" type="number" value="6500">
<label>Deduções mensais (R$)</label><input id="deducoes_mensais" type="number" value="800">
<label>Consumo mensal (R$)</label><input id="consumo_mensal" type="number" value="3200">
<label>Patrimônio (R$)</label><input id="patrimonio" type="number" value="280000">
<button id="simular">Simular carga fictícia</button></div>
<div class="col"><h2>Resultado da simulação</h2><p class="sub">Total mensal fictício e sua composição.</p>
<div class="grande" id="total">–</div>
<p class="sub" id="resumo"></p><div id="linhas"></div><div id="alertas"></div></div>
</section>
</main>
<footer>ARA 177 · local e privado em 127.0.0.1:1770 · conteúdo educacional: não é aconselhamento fiscal; as regras mudam, confira a fonte oficial.</footer>
<script>
const $=id=>document.getElementById(id);
const reais=v=>v.toLocaleString('pt-BR',{{style:'currency',currency:'BRL'}});
async function simular(){{
  const corpo={{rotulo:$('rotulo').value}};
  for(const id of ['renda_mensal','deducoes_mensais','consumo_mensal','patrimonio'])
    corpo[id]=parseFloat($(id).value)||0;
  const r=await fetch('/api/simular',{{method:'POST',headers:{{'Content-Type':'application/json'}},body:JSON.stringify(corpo)}});
  if(!r.ok){{$('alertas').innerHTML='<div class="alerta">'+await r.text()+'</div>';return;}}
  const d=await r.json();
  $('total').textContent=reais(d.total_mensal);
  $('resumo').textContent=d.carga_sobre_renda_pct.toFixed(1)+'% da renda · líquido simulado '+reais(d.liquido_mensal)+' · base '+reais(d.base_renda);
  const partes=[['Imposto de renda (fictício)',d.imposto_renda_ficticio],
    ['Contribuição (fictícia)',d.contribuicao_ficticia],
    ['Consumo embutido (fictício)',d.imposto_consumo_ficticio],
    ['Patrimônio (fictício)',d.imposto_patrimonio_ficticio]];
  const maior=Math.max(...partes.map(p=>p[1]),1);
  $('linhas').innerHTML=partes.map(([n,v])=>'<div class="linha"><span>'+n+'</span><b>'+reais(v)+
    '</b></div><div class="barra"><i style="width:'+(v/maior*100)+'%"></i></div>').join('');
  $('alertas').innerHTML=d.alertas.map(a=>'<div class="alerta">⚠ '+a+'</div>').join('');
}}
$('simular').addEventListener('click',simular);simular();
</script></body></html>"#
    )
}

fn responde(stream: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        tipo,
        corpo.len(),
        corpo
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn atende(mut stream: TcpStream) {
    let mut buffer = [0u8; 16384];
    let lidos = stream.read(&mut buffer).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buffer[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let linha = cabecalho.lines().next().unwrap_or("");
    let mut campos = linha.split_whitespace();
    let metodo = campos.next().unwrap_or("");
    let caminho = campos.next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => responde(
            &mut stream,
            "200 OK",
            "text/html; charset=utf-8",
            &pagina_html(),
        ),
        ("GET", "/api/health") => responde(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara177\",\"porta\":{}}}", PORTA),
        ),
        ("GET", "/api/demo") => responde(
            &mut stream,
            "200 OK",
            "application/json; charset=utf-8",
            &resultado_demo().para_json(),
        ),
        ("POST", "/api/simular") => {
            let cenario = Cenario {
                rotulo: json::texto(corpo, "rotulo"),
                renda_mensal: json::numero(corpo, "renda_mensal"),
                deducoes_mensais: json::numero(corpo, "deducoes_mensais"),
                consumo_mensal: json::numero(corpo, "consumo_mensal"),
                patrimonio: json::numero(corpo, "patrimonio"),
            };
            match simular(&cenario) {
                Ok(r) => responde(
                    &mut stream,
                    "200 OK",
                    "application/json; charset=utf-8",
                    &r.para_json(),
                ),
                Err(erro) => responde(
                    &mut stream,
                    "400 Bad Request",
                    "text/plain; charset=utf-8",
                    &erro,
                ),
            }
        }
        _ => responde(
            &mut stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            "não encontrado",
        ),
    }
}

/// Atende conexões no listener dado (usado também nos testes).
pub fn servir_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            std::thread::spawn(move || atende(stream));
        }
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 177 em http://127.0.0.1:{} (só nesta máquina)", porta);
    servir_em(listener);
    Ok(())
}
