//! Servidor local do ARA 282 (somente 127.0.0.1) e página azul-vidro.
use crate::json::analisar_json;
use crate::nucleo::{analisar_demo, organizar, para_json};
use crate::PORTA;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 282 · Pais &amp; Escola</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#eaf6ff;
background:radial-gradient(900px 520px at 90% -10%,#0ea5e955,transparent),
radial-gradient(760px 460px at -10% 110%,#2563eb44,transparent),#081a33}
main{max-width:1140px;margin:0 auto;padding:28px 20px 48px}
.pilulas{display:flex;gap:8px;flex-wrap:wrap}.pilula{padding:7px 14px;border-radius:999px;
border:1px solid #ffffff30;background:#ffffff14;font-size:13px;backdrop-filter:blur(8px)}
.pilula.ativa{background:#38bdf8;color:#04263b;font-weight:700;border-color:transparent}
h1{font-size:42px;margin:14px 0 4px;letter-spacing:-.02em}h1 em{color:#38bdf8;font-style:normal}
.sub{color:#8fb8dd;margin:0 0 22px}
.vidro{background:linear-gradient(150deg,#ffffff24,#ffffff0a);border:1px solid #ffffff2e;
border-radius:24px;padding:20px;backdrop-filter:blur(14px);box-shadow:0 18px 40px #0006}
.numeros{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:14px}
.num b{font-size:40px;display:block;line-height:1}.num span{color:#8fb8dd;font-size:13px}
.num.destaque b{color:#38bdf8}
.colunas{display:grid;grid-template-columns:1.5fr 1fr;gap:16px;margin-top:16px}
@media(max-width:820px){.colunas{grid-template-columns:1fr}}
h2{margin:4px 0 14px;font-size:19px}
.recado{border:1px solid #ffffff22;background:#0b274a99;border-radius:18px;padding:14px 16px;margin-bottom:10px}
.recado.urgente{border-color:#f43f5e88}.recado p{margin:4px 0 8px;font-size:16px}
.etiqueta{font-size:11px;font-weight:700;text-transform:uppercase;letter-spacing:.08em;color:#38bdf8}
.urgente .etiqueta{color:#fda4af}
.barra{height:9px;background:#ffffff1c;border-radius:99px;overflow:hidden}
.barra i{display:block;height:100%;background:linear-gradient(90deg,#2563eb,#38bdf8);border-radius:99px}
small{color:#8fb8dd}
.linha{display:flex;gap:12px;padding:10px 0;border-bottom:1px solid #ffffff1a}
.linha:last-child{border:0}.quando{background:#38bdf8;color:#04263b;font-weight:800;border-radius:14px;
min-width:56px;text-align:center;padding:8px 4px;height:fit-content}
textarea{width:100%;min-height:120px;border-radius:16px;border:1px solid #ffffff30;
background:#051226;color:#eaf6ff;padding:14px;font-family:ui-monospace,monospace}
button{background:#38bdf8;color:#04263b;border:0;border-radius:999px;padding:11px 22px;
font-weight:700;cursor:pointer;margin-top:10px}
pre{white-space:pre-wrap;background:#051226;border-radius:16px;padding:16px;color:#bae6fd}
footer{color:#8fb8dd;font-size:13px;margin-top:30px}
</style></head><body><main>
<nav class="pilulas"><span class="pilula ativa">Recados</span><span class="pilula">Reuniões</span>
<span class="pilula">Confirmações</span><span class="pilula">127.0.0.1:2820 · local</span></nav>
<h1>Pais <em>&amp; Escola</em></h1>
<p class="sub">Comunicação clara entre famílias e escola: quem confirmou, quem falta, o que vence.</p>
<section class="numeros" id="numeros"></section>
<div class="colunas">
<section class="vidro"><h2>✉️ Recados (urgentes primeiro)</h2><div id="recados"></div></section>
<section class="vidro"><h2>🗓️ Reuniões próximas</h2><div id="reunioes"></div>
<h2 style="margin-top:20px">🔔 Lembretes a preparar</h2><div id="lembretes"></div></section>
</div>
<section class="vidro" style="margin-top:16px"><h2>Organizar os seus comunicados (JSON)</h2>
<textarea id="entrada" aria-label="JSON de recados e reuniões"></textarea>
<button id="organizar">Organizar comunicados</button>
<pre id="saida">Carregando a demo…</pre></section>
<footer>ARA 282 · lembretes são simulação local — nada é enviado sem endereço indicado por você</footer>
</main><script>
const esc=s=>String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
function desenha(a){const r=a.resumo;
 numeros.innerHTML=[[r.taxa_confirmacao_pct+"%","confirmações recebidas","destaque"],
  [r.pendentes,"confirmações pendentes",""],[r.urgentes,"recados urgentes",""],
  [r.reunioes,"reuniões marcadas","destaque"]].map(
  n=>`<div class="vidro num ${n[2]}"><b>${n[0]}</b><span>${n[1]}</span></div>`).join("");
 recados.innerHTML=a.recados.map(x=>`<article class="recado ${x.urgente?"urgente":""}">
  <span class="etiqueta">${x.urgente?"⚠ urgente · ":""}${esc(x.turma)} · ${esc(x.tipo)}</span>
  <p>${esc(x.titulo)}</p><div class="barra"><i style="width:${x.taxa}%"></i></div>
  <small>${x.recebidas}/${x.esperadas} confirmadas · ${x.pendentes} pendentes · prazo em ${x.prazo_dias}d</small></article>`).join("")
  ||"<p>Nenhum recado.</p>";
 reunioes.innerHTML=a.reunioes.map(x=>`<div class="linha"><div class="quando">${x.em_dias}d</div>
  <div><b>${esc(x.titulo)}</b><br><small>${esc(x.turma)} · ${esc(x.local)} ·
  ${x.confirmados}/${x.convidados} confirmados</small></div></div>`).join("");
 lembretes.innerHTML=a.lembretes.map(l=>`<p><small>${esc(l)}</small></p>`).join("")
  ||"<p><small>Nenhum lembrete necessário.</small></p>";
}
fetch("/api/demo").then(r=>r.json()).then(a=>{desenha(a);
 saida.textContent="Demo carregada. Cole o JSON dos seus comunicados e clique em Organizar.";});
organizar.onclick=async()=>{try{
 const r=await fetch("/api/organizar",{method:"POST",headers:{"Content-Type":"application/json"},
  body:entrada.value||"{}"});const a=await r.json();
 if(!r.ok)throw new Error(a.erro||r.status);desenha(a);
 saida.textContent=JSON.stringify(a.resumo,null,2);
}catch(e){saida.textContent="Erro: "+e.message;}};
</script></body></html>
"#;

fn responder(stream: &mut TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = match codigo {
        200 => "200 OK",
        400 => "400 Bad Request",
        _ => "404 Not Found",
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len());
    let _ = stream.write_all(resposta.as_bytes());
}

fn atender(mut stream: TcpStream) {
    let mut buffer = Vec::new();
    let mut pedaco = [0u8; 4096];
    let mut cabecalho_fim = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buffer.extend_from_slice(&pedaco[..n]);
                if cabecalho_fim.is_none() {
                    if let Some(pos) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                        cabecalho_fim = Some(pos + 4);
                        let cab = String::from_utf8_lossy(&buffer[..pos]).to_lowercase();
                        for linha in cab.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(fim) = cabecalho_fim {
                    if buffer.len() >= fim + tamanho_corpo {
                        break;
                    }
                }
                if buffer.len() > 1_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buffer).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/");

    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara282\",\"porta\":{PORTA}}}")),
        ("GET", "/api/demo") => responder(
            &mut stream, 200, "application/json; charset=utf-8",
            &para_json(&analisar_demo())),
        ("POST", "/api/organizar") => {
            let resultado = analisar_json(if corpo.is_empty() { "{}" } else { corpo })
                .and_then(|v| organizar(&v));
            match resultado {
                Ok(a) => responder(&mut stream, 200,
                                    "application/json; charset=utf-8", &para_json(&a)),
                Err(e) => responder(&mut stream, 400,
                                     "application/json; charset=utf-8",
                                     &format!("{{\"erro\":{}}}", crate::json::escapar(&e))),
            }
        }
        _ => responder(&mut stream, 404, "application/json; charset=utf-8",
                       "{\"erro\":\"rota não encontrada\"}"),
    }
}

pub fn servir_em(listener: TcpListener) {
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atender(s));
        }
    }
}

pub fn servir() -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", PORTA))
        .map_err(|e| format!("não consegui abrir 127.0.0.1:{PORTA}: {e}"))?;
    println!("ARA 282 · Pais & Escola em http://127.0.0.1:{PORTA} (Ctrl+C para sair)");
    servir_em(listener);
    Ok(())
}
