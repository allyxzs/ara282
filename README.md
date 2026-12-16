<p align="center"><img src="assets/demo.gif" alt="ARA 282 Pais & Escola em ação" width="820"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 282" width="96"></p>

# ARA 282 · Pais & Escola

> **Quem confirmou, quem falta, o que vence.**
> Comunicação clara entre famílias e escola — local, privada, sem nuvem.

Família **2xx Comunicação & Comunidades** · Rust (só biblioteca padrão,
zero crates) · servidor apenas em `127.0.0.1:2820`.

## O que faz

- **Recados na ordem certa**: urgentes e prazos curtos primeiro, com barra
  de confirmações por recado (recebidas × esperadas).
- **Taxa de confirmação da escola**: um número grande para saber se a
  comunicação está chegando às famílias (na demo, 69,8% e 42 pendentes).
- **Reuniões próximas** com confirmados × convidados, em ordem de data.
- **Lembretes a preparar**: recados com prazo curto e confirmações
  pendentes geram a lista de lembretes — **simulação local**: nada é
  enviado de verdade sem um endereço/credencial que você indicar.
- Contatos e segredos que aparecerem nos textos (e-mail, telefone, token)
  são **mascarados** na saída.

## Demo (saída real, determinística e offline)

```console
$ ./bin/ara282 demo
Pais & Escola — comunicados de 2026-12-16
Recados: 5 (2 urgentes) · confirmações: 69.8% · pendentes: 42

Recados (urgentes e prazos curtos primeiro):
  ⚠ [9º A · autorização] Autorização da visita ao museu — 21/28 confirmadas (75%), prazo em 1d
  ⚠ [1º EM · horário] Mudança no horário da sexta-feira — 18/31 confirmadas (58%), prazo em 2d
```

<p align="center"><img src="assets/print.png" alt="Painel azul-vidro do Pais & Escola" width="820"></p>

<p align="center"><img src="assets/grafico.svg" alt="Gráfico de confirmações por turma" width="720"></p>

## Como rodar

Requer Rust/cargo (zero dependências para baixar).

```bash
./bin/ara282 demo                              # comunicados fictícios
./bin/ara282 organizar exemplo/comunicados.json
./bin/ara282 grafico assets/grafico.svg        # gráfico determinístico
./bin/ara282 serve                             # http://127.0.0.1:2820
make check                                     # testes + demo + gráfico
```

Formato de entrada (veja `exemplo/comunicados.json`): objeto com
`recados` (`turma`, `titulo`, `tipo`, `urgente`,
`confirmacoes_esperadas`, `confirmacoes_recebidas`, `prazo_dias`) e
`reunioes` (`titulo`, `turma`, `em_dias`, `local`, `convidados`,
`confirmados`).

## API local

| Rota | Descrição |
|---|---|
| `GET /` | página azul-vidro de recados e reuniões |
| `GET /api/health` | `{"ok":true,"agente":"ara282","porta":2820}` |
| `GET /api/demo` | organização dos comunicados fictícios |
| `POST /api/organizar` | organiza o JSON enviado e devolve o resumo |

## Testes

```bash
cargo test
```

Cobrem o núcleo (ordem dos recados, taxa, lembretes, validação,
mascaramento), o parser JSON próprio, a determinística do gráfico e o
servidor (health, página, demo e POST).

## Privacidade

Tudo roda na sua máquina: sem rede externa, sem CDN, sem telemetria e sem
contas. Dados da demo e do exemplo são fictícios. Envio real de lembretes
só aconteceria com endereço/credencial indicados por você — por padrão,
nada sai de `127.0.0.1`.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
