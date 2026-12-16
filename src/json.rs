//! JSON mínimo escrito à mão (sem crates): parser completo o bastante
//! (objetos, arrays, strings com escapes/\u, números, bool, null) e
//! escape para serialização das respostas da API.

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Json>),
    Objeto(Vec<(String, Json)>),
}

impl Json {
    pub fn campo(&self, nome: &str) -> Option<&Json> {
        match self {
            Json::Objeto(pares) => pares.iter().rev().find(|(k, _)| k == nome).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Json::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Json::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Json]> {
        match self {
            Json::Lista(v) => Some(v),
            _ => None,
        }
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && matches!(self.bytes[self.pos], b' ' | b'\t' | b'\n' | b'\r') {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.espacos();
        self.bytes.get(self.pos).copied().ok_or_else(|| "JSON terminou de repente".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperava '{}' na posição {}", b as char, self.pos))
        }
    }
    fn literal(&mut self, lit: &str, valor: Json) -> Result<Json, String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(valor)
        } else {
            Err(format!("literal JSON inválido na posição {}", self.pos))
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        if self.pos + 4 > self.bytes.len() {
            return Err("\\u incompleto em string JSON".into());
        }
        let s = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4]).map_err(|_| "\\u inválido")?;
        let v = u32::from_str_radix(s, 16).map_err(|_| "\\u inválido em string JSON")?;
        self.pos += 4;
        Ok(v)
    }
    fn string(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("string JSON sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape JSON incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let mut codigo = self.hex4()?;
                            // Par de substituição (surrogate pair) para fora do BMP.
                            if (0xD800..0xDC00).contains(&codigo)
                                && self.bytes[self.pos..].starts_with(b"\\u")
                            {
                                self.pos += 2;
                                let baixo = self.hex4()?;
                                if (0xDC00..0xE000).contains(&baixo) {
                                    codigo = 0x10000 + ((codigo - 0xD800) << 10) + (baixo - 0xDC00);
                                } else {
                                    return Err("par \\u inválido em string JSON".into());
                                }
                            }
                            out.push(char::from_u32(codigo).ok_or("código \\u inválido")?);
                        }
                        _ => return Err(format!("escape JSON inválido: \\{}", e as char)),
                    }
                }
                _ => {
                    // Copia o caractere UTF-8 inteiro.
                    let inicio = self.pos - 1;
                    let resto = std::str::from_utf8(&self.bytes[inicio..])
                        .map_err(|_| "UTF-8 inválido em string JSON")?;
                    let c = resto.chars().next().ok_or("string JSON sem fechar")?;
                    if (c as u32) < 0x20 {
                        return Err("controle sem escape em string JSON".into());
                    }
                    out.push(c);
                    self.pos = inicio + c.len_utf8();
                }
            }
        }
    }
    fn numero(&mut self) -> Result<Json, String> {
        let inicio = self.pos;
        if self.bytes.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
        {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.bytes[inicio..self.pos]).unwrap_or("");
        let n: f64 = s.parse().map_err(|_| format!("número JSON inválido: '{}'", s))?;
        if !n.is_finite() {
            return Err(format!("número JSON fora do alcance: '{}'", s));
        }
        Ok(Json::Numero(n))
    }
    fn valor(&mut self) -> Result<Json, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Json::Objeto(pares));
                }
                loop {
                    let chave = self.string()?;
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Json::Objeto(pares));
                        }
                        outro => return Err(format!("esperava ',' ou '}}', achei '{}'", outro as char)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Json::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Json::Lista(itens));
                        }
                        outro => return Err(format!("esperava ',' ou ']', achei '{}'", outro as char)),
                    }
                }
            }
            b'"' => Ok(Json::Texto(self.string()?)),
            b't' => self.literal("true", Json::Bool(true)),
            b'f' => self.literal("false", Json::Bool(false)),
            b'n' => self.literal("null", Json::Nulo),
            b'-' | b'0'..=b'9' => self.numero(),
            outro => Err(format!("JSON inválido: '{}' na posição {}", outro as char, self.pos)),
        }
    }
}

/// Analisa um documento JSON inteiro; lixo depois do valor é erro.
pub fn analisar(texto: &str) -> Result<Json, String> {
    let mut p = Parser { bytes: texto.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("lixo depois do JSON na posição {}", p.pos));
    }
    Ok(v)
}

/// Escapa uma string para JSON (aspas, barra, controles).
pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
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
    out
}

pub fn aspas(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

/// Número JSON estável: até 4 casas, sem zeros à toa, -0 vira 0.
pub fn num(n: f64) -> String {
    let r = (n * 10000.0).round() / 10000.0;
    if r == 0.0 {
        return "0".into();
    }
    let mut s = format!("{:.4}", r);
    while s.contains('.') && s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    s
}
