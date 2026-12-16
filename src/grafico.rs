//! Gráfico SVG determinístico: confirmações por turma.
use crate::nucleo::{confirmacoes_por_turma, Analise, DATA_REFERENCIA};

pub fn grafico_svg(a: &Analise) -> String {
    let turmas = confirmacoes_por_turma(a);
    let linhas = if turmas.is_empty() { vec![("—".into(), 0, 0)] } else { turmas };
    let maximo = linhas.iter().map(|t| t.2).max().unwrap_or(1).max(1);
    let altura = 96 + 52 * linhas.len();
    let mut s = String::new();
    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"{altura}\" viewBox=\"0 0 720 {altura}\" font-family=\"sans-serif\">\n"));
    s.push_str(&format!(
        "<rect width=\"720\" height=\"{altura}\" rx=\"18\" fill=\"#081a33\"/>\n"));
    s.push_str("<text x=\"28\" y=\"40\" fill=\"#eaf6ff\" font-size=\"20\" font-weight=\"700\">Confirmações por turma — Pais &amp; Escola</text>\n");
    s.push_str(&format!(
        "<text x=\"28\" y=\"62\" fill=\"#8fb8dd\" font-size=\"13\">recebidas × esperadas · {DATA_REFERENCIA} · ARA 282</text>\n"));
    for (i, (turma, recebidas, esperadas)) in linhas.iter().enumerate() {
        let y = 84 + 52 * i;
        let largura_esp = (420.0 * *esperadas as f64 / maximo as f64) as i64;
        let largura_rec = (420.0 * *recebidas as f64 / maximo as f64) as i64;
        s.push_str(&format!(
            "<text x=\"28\" y=\"{}\" fill=\"#d7ecff\" font-size=\"14\">{turma}</text>\n", y + 17));
        s.push_str(&format!(
            "<rect x=\"130\" y=\"{y}\" width=\"{largura_esp}\" height=\"24\" rx=\"12\" fill=\"#1d4ed8\" opacity=\"0.45\"/>\n"));
        s.push_str(&format!(
            "<rect x=\"130\" y=\"{y}\" width=\"{largura_rec}\" height=\"24\" rx=\"12\" fill=\"#38bdf8\"/>\n"));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"{}\" fill=\"#eaf6ff\" font-size=\"14\" font-weight=\"700\">{recebidas}/{esperadas}</text>\n",
            142 + largura_esp, y + 17));
    }
    s.push_str("</svg>\n");
    s
}
