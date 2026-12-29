type Resultado<T> = Result<T, String>;
fn nombre(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && !matches!(s, "if" | "else" | "while" | "do" | "and" | "or" | "not")
}
struct Parser {
    tokens: Vec<(String, usize)>,
    pos: usize,
    salida: Vec<String>,
    temp: usize,
    etiqueta: usize,
}
#[cfg(test)]
fn generar(texto: &str) -> Resultado<String> {
    analizar(texto).map(|r| r.0)
}

pub fn analizar(texto: &str) -> Resultado<(String, String)> {
    let mut tokens = vec![];
    let mut linea = 1;
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            linea += 1;
        }
        if c.is_whitespace() {
            continue;
        }
        let mut s = c.to_string();
        if c.is_ascii_alphabetic() || c == '_' {
            while let Some(x) = chars.next_if(|x| x.is_ascii_alphanumeric() || *x == '_') {
                s.push(x)
            }
            if matches!(
                s.to_ascii_lowercase().as_str(),
                "if" | "else" | "while" | "do" | "and" | "or" | "not"
            ) {
                s.make_ascii_lowercase()
            }
        } else if c.is_ascii_digit() {
            while let Some(x) = chars.next_if(char::is_ascii_digit) {
                s.push(x)
            }
            if chars.next_if_eq(&'.').is_some() {
                s.push('.');
                if !chars.peek().is_some_and(char::is_ascii_digit) {
                    return Err(format!("Línea {linea}: decimal incompleto"));
                }
                while let Some(x) = chars.next_if(char::is_ascii_digit) {
                    s.push(x)
                }
            }
        } else if "<>!=".contains(c) && chars.next_if_eq(&'=').is_some() {
            s.push('=')
        } else if c == '&' && chars.next_if_eq(&c).is_some() {
            s = "and".into()
        } else if c == '|' && chars.next_if_eq(&c).is_some() {
            s = "or".into()
        } else if c == '!' {
            s = "not".into()
        } else if !"(){};+-*/%<=>".contains(c) {
            return Err(format!("Línea {linea}: símbolo inválido «{c}»"));
        }
        tokens.push((s, linea));
        if tokens.len() > 1500 {
            return Err("Máximo 1500 tokens por programa".into());
        }
    }
    if tokens.is_empty() {
        return Err("Escribe una instrucción para comenzar.".into());
    }
    tokens.push(("".into(), linea));
    let mut p = Parser {
        tokens,
        pos: 0,
        salida: vec![],
        temp: 0,
        etiqueta: 0,
    };
    while p.actual() != "" {
        p.instruccion()?
    }
    // Registramos las referencias del programa fuente, sin contar temporales.
    let mut tabla = std::collections::BTreeMap::new();
    for par in p.tokens.windows(2) {
        let (id, linea) = &par[0];
        if nombre(id) {
            let fila = tabla.entry(id).or_insert((*linea, 0, 0));
            if par[1].0 == "=" {
                fila.1 += 1
            } else {
                fila.2 += 1
            }
        }
    }
    let filas = tabla
        .iter()
        .map(|(id, (l, a, r))| format!("{id}\t{l}\t{a}\t{r}"))
        .collect::<Vec<_>>();
    Ok((p.salida.join("\n"), filas.join("\n")))
}
impl Parser {
    fn actual(&self) -> &str {
        &self.tokens[self.pos].0
    }
    fn tomar(&mut self, s: &str) -> bool {
        if self.actual() == s {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn error(&self, s: &str) -> String {
        format!(
            "Línea {}: se esperaba {s}. Se encontró «{}».",
            self.tokens[self.pos].1,
            if self.actual() == "" {
                "fin del programa"
            } else {
                self.actual()
            }
        )
    }
    fn exigir(&mut self, s: &str) -> Resultado<()> {
        if self.tomar(s) {
            Ok(())
        } else {
            Err(self.error(s))
        }
    }
    fn label(&mut self) -> String {
        self.etiqueta += 1;
        format!("L{}", self.etiqueta)
    }
    fn calcular(&mut self, expr: String) -> String {
        self.temp += 1;
        let mut t = format!("t{}", self.temp);
        while self.tokens.iter().any(|(nombre, _)| nombre == &t) {
            self.temp += 1;
            t = format!("t{}", self.temp);
        }
        self.salida.push(format!("{t} = {expr}"));
        t
    }
    // Precedencia creciente. Los operadores binarios se asocian a la izquierda.
    fn expr(&mut self, min: u8) -> Resultado<String> {
        let a = self.actual().to_owned();
        let mut izq = if self.tomar("(") {
            let x = self.expr(1)?;
            self.exigir(")")?;
            x
        } else if self.tomar("not") || self.tomar("-") {
            let x = self.expr(6)?;
            self.calcular(format!("{a} {x}"))
        } else if nombre(&a) || a.starts_with(|c: char| c.is_ascii_digit()) {
            self.pos += 1;
            a
        } else {
            return Err(self.error("una expresión"));
        };
        loop {
            let op = self.actual().to_owned();
            let prec = match op.as_str() {
                "or" => 1,
                "and" => 2,
                "==" | "!=" | "<" | ">" | "<=" | ">=" => 3,
                "+" | "-" => 4,
                "*" | "/" | "%" => 5,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.pos += 1;
            let der = self.expr(prec + 1)?;
            izq = self.calcular(format!("{izq} {op} {der}"));
        }
        Ok(izq)
    }
    fn bloque(&mut self) -> Resultado<()> {
        self.exigir("{")?;
        while !self.tomar("}") {
            if self.actual() == "" {
                return Err(self.error("}"));
            }
            self.instruccion()?;
        }
        Ok(())
    }
    fn condicion(&mut self) -> Resultado<String> {
        self.exigir("(")?;
        let c = self.expr(1)?;
        self.exigir(")")?;
        Ok(c)
    }
    fn instruccion(&mut self) -> Resultado<()> {
        if self.tomar("if") {
            let c = self.condicion()?;
            let falso = self.label();
            self.salida.push(format!("ifFalse {c} goto {falso}"));
            self.bloque()?;
            if self.tomar("else") {
                let fin = self.label();
                self.salida.push(format!("goto {fin}"));
                self.salida.push(format!("{falso}:"));
                self.bloque()?;
                self.salida.push(format!("{fin}:"));
            } else {
                self.salida.push(format!("{falso}:"))
            }
        } else if self.tomar("while") {
            let inicio = self.label();
            let fin = self.label();
            self.salida.push(format!("{inicio}:"));
            let c = self.condicion()?;
            self.salida.push(format!("ifFalse {c} goto {fin}"));
            self.bloque()?;
            self.salida.push(format!("goto {inicio}"));
            self.salida.push(format!("{fin}:"));
        } else if self.tomar("do") {
            let inicio = self.label();
            self.salida.push(format!("{inicio}:"));
            self.bloque()?;
            self.exigir("while")?;
            let c = self.condicion()?;
            self.exigir(";")?;
            self.salida.push(format!("if {c} goto {inicio}"));
        } else {
            let id = self.actual().to_owned();
            if !nombre(&id) {
                return Err(self.error("una asignación, if, while o do"));
            }
            self.pos += 1;
            self.exigir("=")?;
            let valor = self.expr(1)?;
            self.exigir(";")?;
            self.salida.push(format!("{id} = {valor}"));
        }
        Ok(())
    }
}
#[test]
fn prioridad() {
    assert_eq!(
        generar("x=2+3*4;").unwrap(),
        "t1 = 3 * 4\nt2 = 2 + t1\nx = t2"
    )
}
#[test]
fn ciclos() {
    assert_eq!(
        generar("while(a){do{x=x-1;}while(x);}").unwrap(),
        "L1:\nifFalse a goto L2\nL3:\nt1 = x - 1\nx = t1\nif x goto L3\ngoto L1\nL2:"
    )
}
#[test]
fn logica() {
    assert_eq!(
        generar("if(NOT a OR b AND c){x=1;}else{x=2;}").unwrap(),
        "t1 = not a\nt2 = b and c\nt3 = t1 or t2\nifFalse t3 goto L1\nx = 1\ngoto L2\nL1:\nx = 2\nL2:"
    )
}
#[test]
fn errores() {
    for s in ["", "x=;", "while(a){", "do{}", "if(x=1){}", "x=1@;", "x=1"] {
        assert!(generar(s).is_err())
    }
}

#[test]
fn evita_colisiones() {
    assert_eq!(
        generar("x=a+b;t1=x+1;").unwrap(),
        "t2 = a + b\nx = t2\nt3 = x + 1\nt1 = t3"
    );
}

#[test]
fn simbolos() {
    assert_eq!(
        analizar("x=1;\nwhile(x){y=x+x;}").unwrap().1,
        "x\t1\t1\t3\ny\t2\t1\t0"
    );
}
