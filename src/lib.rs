//! ARA 282 — Pais & Escola: recados, reuniões e confirmações entre
//! famílias e escola, tudo local em 127.0.0.1:2820, sem crates externas.
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;

pub const PORTA: u16 = 2820;
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
