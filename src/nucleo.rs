//! Núcleo do ARA 282: recados, reuniões, confirmações e lembretes
//! simulados localmente (nenhum envio real sem endereço do usuário).
use crate::json::{analisar_json, escapar, Valor};
use std::collections::BTreeMap;

pub const DATA_REFERENCIA: &str = "2026-12-16";

#[derive(Debug, Clone, PartialEq)]
pub struct Recado {
    pub turma: String,
    pub titulo: String,
    pub tipo: String,
    pub urgente: bool,
    pub esperadas: i64,
    pub recebidas: i64,
    pub prazo_dias: i64,
}

impl Recado {
    pub fn pendentes(&self) -> i64 {
        (self.esperadas - self.recebidas).max(0)
    }
    pub fn taxa(&self) -> f64 {
        if self.esperadas > 0 {
            100.0 * self.recebidas as f64 / self.esperadas as f64
        } else {
            100.0
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reuniao {
    pub titulo: String,
    pub turma: String,
    pub em_dias: i64,
    pub local: String,
    pub convidados: i64,
    pub confirmados: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub recados: Vec<Recado>,
    pub reunioes: Vec<Reuniao>,
    pub lembretes: Vec<String>,
    pub taxa_confirmacao: f64,
    pub pendentes: i64,
    pub urgentes: usize,
}

/// Mascara e-mails, telefones e segredos: contato nunca sai por inteiro.
pub fn mascarar(texto: &str) -> String {
    let mut saida: Vec<String> = Vec::new();
    for palavra in texto.split_whitespace() {
        let minuscula = palavra.to_lowercase();
        if palavra.contains('@') {
            let (antes, depois) = palavra.split_once('@').unwrap();
            let inicial = antes.chars().next().unwrap_or('*');
            saida.push(format!("{inicial}•••@{depois}"));
        } else if minuscula.starts_with("token=")
            || minuscula.starts_with("senha=")
            || minuscula.starts_with("password=")
        {
            let (chave, _) = palavra.split_once('=').unwrap();
            saida.push(format!("{chave}=•••"));
        } else if palavra.chars().filter(|c| c.is_ascii_digit()).count() >= 8
            && palavra.chars().all(|c| c.is_ascii_digit() || "+()-".contains(c))
        {
            let ultimos: String = palavra.chars().rev().take(2).collect::<String>()
                .chars().rev().collect();
            saida.push(format!("•••{ultimos}"));
        } else if palavra.len() >= 24
            && palavra.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
        {
            saida.push("•••".to_string());
        } else {
            saida.push(palavra.to_string());
        }
    }
    saida.join(" ")
}

pub fn demo_json() -> &'static str {
    r#"{
  "recados": [
    {"turma":"9º A","titulo":"Autorização da visita ao museu","tipo":"autorização","urgente":true,"confirmacoes_esperadas":28,"confirmacoes_recebidas":21,"prazo_dias":1},
    {"turma":"9º B","titulo":"Reunião de responsáveis do bimestre","tipo":"reunião","urgente":false,"confirmacoes_esperadas":26,"confirmacoes_recebidas":26,"prazo_dias":5},
    {"turma":"1º EM","titulo":"Mudança no horário da sexta-feira","tipo":"horário","urgente":true,"confirmacoes_esperadas":31,"confirmacoes_recebidas":18,"prazo_dias":2},
    {"turma":"9º A","titulo":"Lista de materiais do próximo ano","tipo":"material","urgente":false,"confirmacoes_esperadas":28,"confirmacoes_recebidas":12,"prazo_dias":14},
    {"turma":"9º B","titulo":"Festa de encerramento: prato coletivo","tipo":"evento","urgente":false,"confirmacoes_esperadas":26,"confirmacoes_recebidas":20,"prazo_dias":4}
  ],
  "reunioes": [
    {"titulo":"Conselho de classe aberto","turma":"9º A","em_dias":3,"local":"Sala 12","convidados":28,"confirmados":19},
    {"titulo":"Plantão de dúvidas com coordenação","turma":"todas","em_dias":1,"local":"Online (link da escola)","convidados":85,"confirmados":40},
    {"titulo":"Apresentação dos projetos finais","turma":"1º EM","em_dias":9,"local":"Auditório","convidados":31,"confirmados":27}
  ]
}"#
}

fn campo_texto(v: &Valor, chave: &str) -> String {
    v.get(chave).map(|x| x.texto().to_string()).unwrap_or_default()
}
fn campo_int(v: &Valor, chave: &str, padrao: i64) -> i64 {
    v.get(chave).map(|x| x.inteiro()).unwrap_or(padrao)
}

pub fn organizar(entrada: &Valor) -> Result<Analise, String> {
    if !matches!(entrada, Valor::Objeto(_)) {
        return Err("entrada deve ser um objeto JSON".into());
    }
    let mut recados = Vec::new();
    for r in entrada.get("recados").map(|v| v.lista()).unwrap_or(&[]) {
        let titulo = campo_texto(r, "titulo");
        if titulo.is_empty() {
            return Err("cada recado precisa de 'titulo'".into());
        }
        let esperadas = campo_int(r, "confirmacoes_esperadas", 0);
        let recebidas = campo_int(r, "confirmacoes_recebidas", 0);
        if esperadas < 0 || recebidas < 0 || recebidas > esperadas {
            return Err(format!(
                "confirmações inválidas no recado '{titulo}': recebidas não podem passar das esperadas"));
        }
        recados.push(Recado {
            turma: campo_texto(r, "turma"),
            titulo: mascarar(&titulo),
            tipo: {
                let t = campo_texto(r, "tipo");
                if t.is_empty() { "geral".into() } else { t }
            },
            urgente: r.get("urgente").map(|v| v.bool()).unwrap_or(false),
            esperadas,
            recebidas,
            prazo_dias: campo_int(r, "prazo_dias", 999),
        });
    }
    // urgentes e prazos curtos primeiro; desempate estável pelo título
    recados.sort_by(|a, b| {
        b.urgente.cmp(&a.urgente)
            .then(a.prazo_dias.cmp(&b.prazo_dias))
            .then(a.titulo.cmp(&b.titulo))
    });

    let mut reunioes = Vec::new();
    for r in entrada.get("reunioes").map(|v| v.lista()).unwrap_or(&[]) {
        let titulo = campo_texto(r, "titulo");
        if titulo.is_empty() {
            return Err("cada reunião precisa de 'titulo'".into());
        }
        reunioes.push(Reuniao {
            titulo: mascarar(&titulo),
            turma: campo_texto(r, "turma"),
            em_dias: campo_int(r, "em_dias", 999),
            local: mascarar(&campo_texto(r, "local")),
            convidados: campo_int(r, "convidados", 0),
            confirmados: campo_int(r, "confirmados", 0),
        });
    }
    reunioes.sort_by(|a, b| a.em_dias.cmp(&b.em_dias).then(a.titulo.cmp(&b.titulo)));

    let esperadas: i64 = recados.iter().map(|r| r.esperadas).sum();
    let recebidas: i64 = recados.iter().map(|r| r.recebidas).sum();
    let taxa = if esperadas > 0 {
        (1000.0 * recebidas as f64 / esperadas as f64).round() / 10.0
    } else {
        100.0
    };
    // Lembrete é simulação local: nada é enviado sem endereço do usuário.
    let lembretes: Vec<String> = recados.iter()
        .filter(|r| r.pendentes() > 0 && r.prazo_dias <= 2)
        .map(|r| format!(
            "lembrete (simulado, não enviado) → {} família(s) do {}: \"{}\" vence em {}d",
            r.pendentes(), r.turma, r.titulo, r.prazo_dias))
        .collect();

    Ok(Analise {
        urgentes: recados.iter().filter(|r| r.urgente).count(),
        pendentes: recados.iter().map(|r| r.pendentes()).sum(),
        recados,
        reunioes,
        lembretes,
        taxa_confirmacao: taxa,
    })
}

pub fn analisar_demo() -> Analise {
    organizar(&analisar_json(demo_json()).expect("demo válida")).expect("demo válida")
}

/// Confirmações recebidas por turma, para o gráfico.
pub fn confirmacoes_por_turma(a: &Analise) -> Vec<(String, i64, i64)> {
    let mut mapa: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for r in &a.recados {
        let e = mapa.entry(r.turma.clone()).or_default();
        e.0 += r.recebidas;
        e.1 += r.esperadas;
    }
    let mut v: Vec<_> = mapa.into_iter().map(|(t, (rec, esp))| (t, rec, esp)).collect();
    v.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    v
}

pub fn relatorio(a: &Analise) -> String {
    let mut s = String::new();
    s.push_str(&format!("Pais & Escola — comunicados de {DATA_REFERENCIA}\n"));
    s.push_str(&format!(
        "Recados: {} ({} urgentes) · confirmações: {:.1}% · pendentes: {}\n",
        a.recados.len(), a.urgentes, a.taxa_confirmacao, a.pendentes));
    s.push_str("\nRecados (urgentes e prazos curtos primeiro):\n");
    if a.recados.is_empty() {
        s.push_str("  nenhum recado — caixa de entrada em dia\n");
    }
    for r in &a.recados {
        s.push_str(&format!(
            "  {}[{} · {}] {} — {}/{} confirmadas ({:.0}%), prazo em {}d\n",
            if r.urgente { "⚠ " } else { "" },
            r.turma, r.tipo, r.titulo, r.recebidas, r.esperadas, r.taxa(), r.prazo_dias));
    }
    s.push_str("\nReuniões próximas:\n");
    for r in &a.reunioes {
        s.push_str(&format!(
            "  em {}d · {} ({}) — {}, {}/{} confirmados\n",
            r.em_dias, r.titulo, r.turma, r.local, r.confirmados, r.convidados));
    }
    s.push_str("\nLembretes a preparar:\n");
    if a.lembretes.is_empty() {
        s.push_str("  nenhum — tudo confirmado ou sem prazo curto\n");
    }
    for l in &a.lembretes {
        s.push_str(&format!("  {l}\n"));
    }
    s
}

pub fn para_json(a: &Analise) -> String {
    let recados: Vec<String> = a.recados.iter().map(|r| format!(
        "{{\"turma\":{},\"titulo\":{},\"tipo\":{},\"urgente\":{},\"esperadas\":{},\"recebidas\":{},\"pendentes\":{},\"taxa\":{:.1},\"prazo_dias\":{}}}",
        escapar(&r.turma), escapar(&r.titulo), escapar(&r.tipo), r.urgente,
        r.esperadas, r.recebidas, r.pendentes(), r.taxa(), r.prazo_dias)).collect();
    let reunioes: Vec<String> = a.reunioes.iter().map(|r| format!(
        "{{\"titulo\":{},\"turma\":{},\"em_dias\":{},\"local\":{},\"convidados\":{},\"confirmados\":{}}}",
        escapar(&r.titulo), escapar(&r.turma), r.em_dias, escapar(&r.local),
        r.convidados, r.confirmados)).collect();
    let lembretes: Vec<String> = a.lembretes.iter().map(|l| escapar(l)).collect();
    format!(
        "{{\"data_referencia\":{},\"resumo\":{{\"recados\":{},\"urgentes\":{},\"taxa_confirmacao_pct\":{:.1},\"pendentes\":{},\"reunioes\":{},\"lembretes\":{}}},\"recados\":[{}],\"reunioes\":[{}],\"lembretes\":[{}]}}",
        escapar(DATA_REFERENCIA), a.recados.len(), a.urgentes, a.taxa_confirmacao,
        a.pendentes, a.reunioes.len(), a.lembretes.len(),
        recados.join(","), reunioes.join(","), lembretes.join(","))
}
