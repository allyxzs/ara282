//! JSON mínimo (só std): parser e escape para a API local.
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(m) => m.get(chave),
            _ => None,
        }
    }
    pub fn texto(&self) -> &str {
        match self {
            Valor::Texto(s) => s,
            _ => "",
        }
    }
    pub fn numero(&self) -> f64 {
        match self {
            Valor::Numero(n) => *n,
            _ => 0.0,
        }
    }
    pub fn inteiro(&self) -> i64 {
        self.numero() as i64
    }
    pub fn bool(&self) -> bool {
        matches!(self, Valor::Bool(true))
    }
    pub fn lista(&self) -> &[Valor] {
        match self {
            Valor::Lista(l) => l,
            _ => &[],
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

pub fn analisar_json(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: entrada.as_bytes(), pos: 0 };
    p.espacos();
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("conteúdo extra após o JSON na posição {}", p.pos));
    }
    Ok(v)
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&self) -> Result<u8, String> {
        self.bytes.get(self.pos).copied().ok_or_else(|| "fim inesperado do JSON".to_string())
    }
    fn valor(&mut self) -> Result<Valor, String> {
        self.espacos();
        match self.espiar()? {
            b'{' => self.objeto(),
            b'[' => self.lista(),
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, lit: &str, v: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(v)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn objeto(&mut self) -> Result<Valor, String> {
        self.pos += 1;
        let mut mapa = BTreeMap::new();
        self.espacos();
        if self.espiar()? == b'}' {
            self.pos += 1;
            return Ok(Valor::Objeto(mapa));
        }
        loop {
            self.espacos();
            let chave = self.texto()?;
            self.espacos();
            if self.espiar()? != b':' {
                return Err("esperado ':' em objeto JSON".into());
            }
            self.pos += 1;
            let v = self.valor()?;
            mapa.insert(chave, v);
            self.espacos();
            match self.espiar()? {
                b',' => self.pos += 1,
                b'}' => {
                    self.pos += 1;
                    return Ok(Valor::Objeto(mapa));
                }
                _ => return Err("esperado ',' ou '}' em objeto JSON".into()),
            }
        }
    }
    fn lista(&mut self) -> Result<Valor, String> {
        self.pos += 1;
        let mut itens = Vec::new();
        self.espacos();
        if self.espiar()? == b']' {
            self.pos += 1;
            return Ok(Valor::Lista(itens));
        }
        loop {
            itens.push(self.valor()?);
            self.espacos();
            match self.espiar()? {
                b',' => self.pos += 1,
                b']' => {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                _ => return Err("esperado ',' ou ']' em lista JSON".into()),
            }
        }
    }
    fn texto(&mut self) -> Result<String, String> {
        if self.espiar()? != b'"' {
            return Err(format!("esperado texto na posição {}", self.pos));
        }
        self.pos += 1;
        let mut out = String::new();
        loop {
            let b = self.espiar()?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = self.espiar()?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'u' => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos..self.pos + 4)
                                    .ok_or("escape \\u incompleto")?)
                                .map_err(|_| "escape \\u inválido")?;
                            let codigo = u32::from_str_radix(hex, 16)
                                .map_err(|_| "escape \\u inválido")?;
                            self.pos += 4;
                            out.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape inválido em texto JSON".into()),
                    }
                }
                _ => {
                    // reconstrói o caractere UTF-8 a partir do byte inicial
                    let inicio = self.pos - 1;
                    let tamanho = if b < 0x80 { 1 } else if b >> 5 == 0b110 { 2 }
                        else if b >> 4 == 0b1110 { 3 } else { 4 };
                    let fim = (inicio + tamanho).min(self.bytes.len());
                    let trecho = std::str::from_utf8(&self.bytes[inicio..fim])
                        .unwrap_or("");
                    if let Some(c) = trecho.chars().next() {
                        out.push(c);
                        self.pos = inicio + c.len_utf8();
                    } else {
                        return Err("UTF-8 inválido em texto JSON".into());
                    }
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos])
            .map_err(|_| "número inválido")?;
        trecho.parse::<f64>().map(Valor::Numero)
            .map_err(|_| format!("número inválido: {trecho}"))
    }
}
