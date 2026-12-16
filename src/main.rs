use ara282::grafico::grafico_svg;
use ara282::json::analisar_json;
use ara282::nucleo::{analisar_demo, organizar, relatorio};
use ara282::{web, VERSAO};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 282 · Pais & Escola — comunicação clara entre famílias e escola

Uso:
  ara282 demo                        comunicados fictícios determinísticos (offline)
  ara282 organizar <arquivo.json>    organiza recados/reuniões do arquivo
  ara282 grafico [saida.svg]         gráfico de confirmações por turma
  ara282 serve                       página local em http://127.0.0.1:2820
  ara282 --version                   versão
";

fn executar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        None | Some("-h") | Some("--help") | Some("ajuda") => {
            print!("{AJUDA}");
            Ok(())
        }
        Some("--version") => {
            println!("ara282 {VERSAO}");
            Ok(())
        }
        Some("demo") => {
            print!("{}", relatorio(&analisar_demo()));
            Ok(())
        }
        Some("organizar") => {
            let caminho = args.get(1).ok_or("uso: ara282 organizar <arquivo.json>")?;
            let conteudo = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
            let analise = organizar(&analisar_json(&conteudo)?)?;
            print!("{}", relatorio(&analise));
            Ok(())
        }
        Some("grafico") => {
            let svg = grafico_svg(&analisar_demo());
            match args.get(1) {
                Some(caminho) => {
                    std::fs::write(caminho, svg)
                        .map_err(|e| format!("não consegui salvar {caminho}: {e}"))?;
                    println!("gráfico salvo em {caminho}");
                }
                None => print!("{svg}"),
            }
            Ok(())
        }
        Some("serve") => web::servir(),
        Some(outro) => Err(format!("comando desconhecido: {outro}\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    match executar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
