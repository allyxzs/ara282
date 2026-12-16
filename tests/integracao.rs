use ara282::grafico::grafico_svg;
use ara282::json::{analisar_json, Valor};
use ara282::nucleo::{analisar_demo, mascarar, organizar, para_json, relatorio};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

#[test]
fn demo_resumo_e_ordem() {
    let a = analisar_demo();
    assert_eq!(a.recados.len(), 5);
    assert_eq!(a.urgentes, 2);
    assert_eq!(a.pendentes, 42);
    assert!((a.taxa_confirmacao - 69.8).abs() < 0.05);
    // urgentes primeiro, prazo mais curto na frente
    assert_eq!(a.recados[0].titulo, "Autorização da visita ao museu");
    assert_eq!(a.reunioes[0].em_dias, 1);
    assert_eq!(a.lembretes.len(), 2);
    assert!(a.lembretes[0].contains("não enviado"));
}

#[test]
fn relatorio_e_json_da_demo() {
    let a = analisar_demo();
    let texto = relatorio(&a);
    assert!(texto.contains("Pais & Escola"));
    assert!(texto.contains("69.8%"));
    let json = analisar_json(&para_json(&a)).unwrap();
    assert_eq!(json.get("resumo").unwrap().get("pendentes").unwrap().inteiro(), 42);
}

#[test]
fn mascaramento_de_contato_e_segredo() {
    assert_eq!(mascarar("fale com maria.silva@exemplo.com hoje"),
               "fale com m•••@exemplo.com hoje");
    assert!(!mascarar("ligar (11) 98765-4321").contains("98765"));
    assert!(!mascarar("token=abc123secreto").contains("abc123"));
}

#[test]
fn validacao_de_confirmacoes() {
    let v = analisar_json(
        r#"{"recados":[{"titulo":"x","confirmacoes_esperadas":2,"confirmacoes_recebidas":3}]}"#)
        .unwrap();
    assert!(organizar(&v).is_err());
    assert!(organizar(&Valor::Lista(vec![])).is_err());
    let vazio = organizar(&analisar_json("{}").unwrap()).unwrap();
    assert_eq!(vazio.taxa_confirmacao, 100.0);
    assert!(relatorio(&vazio).contains("caixa de entrada em dia"));
}

#[test]
fn json_parser_com_acentos_e_escapes() {
    let v = analisar_json(r#"{"a":"reunião \u00e7","b":[1,2.5,true,null]}"#).unwrap();
    assert_eq!(v.get("a").unwrap().texto(), "reunião ç");
    assert_eq!(v.get("b").unwrap().lista().len(), 4);
    assert!(analisar_json("{quebrado").is_err());
}

#[test]
fn grafico_deterministico() {
    let a = analisar_demo();
    assert_eq!(grafico_svg(&a), grafico_svg(&analisar_demo()));
    assert!(grafico_svg(&a).contains("9º A"));
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = listener.local_addr().unwrap().port();
    std::thread::spawn(move || ara282::web::servir_em(listener));

    let health = requisicao(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara282\""));
    assert!(health.contains("\"porta\":2820"));

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("Pais"));

    let demo = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("taxa_confirmacao_pct"));

    let corpo = r#"{"recados":[{"turma":"8º C","titulo":"Passeio","confirmacoes_esperadas":10,"confirmacoes_recebidas":4,"prazo_dias":1}]}"#;
    let post = requisicao(porta, &format!(
        "POST /api/organizar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        corpo.len(), corpo));
    assert!(post.contains("\"pendentes\":6"));
}
