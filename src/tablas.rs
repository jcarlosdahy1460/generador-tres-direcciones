use std::collections::{HashMap, HashSet};

// Cada fila se serializa con tabulaciones para conservar las columnas al copiar.
pub fn construir(codigo: &str, simbolos: &str) -> Result<(String, String), String> {
    let variables: HashSet<_> = simbolos
        .lines()
        .filter_map(|l| l.split_once('\t').map(|p| p.0))
        .collect();
    let mut escrituras = HashMap::new();
    for linea in codigo.lines() {
        if let Some((destino, _)) = linea.split_once(" = ") {
            *escrituras.entry(destino).or_insert(0) += 1;
        }
    }
    let mut referencias = HashMap::<&str, String>::new();
    let mut triples = Vec::new();
    let mut cuadruplos = Vec::new();
    for linea in codigo.lines() {
        let partes = linea.split_whitespace().collect::<Vec<_>>();
        let leer = |x: &str| referencias.get(x).cloned().unwrap_or_else(|| x.into());
        let (op, a, b, destino) = match partes.as_slice() {
            [et] if et.ends_with(':') => ("label", "", "", et.trim_end_matches(':')),
            ["goto", et] => ("goto", "", "", *et),
            [salto, c, "goto", et] => (*salto, *c, "", *et),
            ["print", x] => ("print", *x, "", ""),
            [d, "=", x] => ("=", *x, "", *d),
            [d, "=", op, x] => (*op, *x, "", *d),
            [d, "=", x, op, y] => (*op, *x, *y, *d),
            _ => return Err(format!("Instrucción desconocida: {linea}")),
        };
        cuadruplos.push(format!("{op}\t{a}\t{b}\t{destino}"));
        let x = leer(a);
        let y = leer(b);
        match op {
            "label" | "goto" => triples.push(format!("{op}\t{destino}\t")),
            "if" | "ifFalse" => triples.push(format!("{op}\t{x}\t{destino}")),
            "print" => triples.push(format!("print\t{x}\t")),
            "=" => triples.push(format!("=\t{destino}\t{x}")),
            _ => {
                let referencia = format!("({})", triples.len());
                triples.push(format!("{op}\t{x}\t{y}"));
                // Los contadores y resultados de cortocircuito de Python pueden
                // cambiar entre ramas. Mantener su almacenamiento explícito.
                if variables.contains(destino) || escrituras.get(destino) != Some(&1) {
                    triples.push(format!("=\t{destino}\t{referencia}"));
                } else {
                    referencias.insert(destino, referencia);
                }
            }
        }
    }
    Ok((triples.join("\n"), cuadruplos.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prioridad_y_temporales() {
        let (c, s) = crate::generador::analizar("x=a+b*c;").unwrap();
        let (t, q) = construir(&c, &s).unwrap();
        assert_eq!(t, "*\tb\tc\n+\ta\t(0)\n=\tx\t(1)");
        assert_eq!(q, "*\tb\tc\tt1\n+\ta\tt1\tt2\n=\tt2\t\tx");
    }
    #[test]
    fn saltos_y_unarios() {
        let (c, s) = crate::generador::analizar("while(not t1){do{t1=-a;}while(t1);}").unwrap();
        let (t, q) = construir(&c, &s).unwrap();
        assert!(t.contains("label\tL1\t\nnot\tt1\t\nifFalse\t(1)\tL2"));
        assert!(t.contains("-\ta\t\n=\tt1\t(4)\nif\tt1\tL3"));
        assert!(q.contains("ifFalse\tt2\t\tL2"));
        assert!(q.contains("goto\t\t\tL1"));
    }
    #[test]
    fn contador_mutable() {
        let (t, _) = construir("t1 = 0\nL1:\nt1 = t1 + 1\nprint t1\ngoto L1", "").unwrap();
        assert_eq!(
            t,
            "=\tt1\t0\nlabel\tL1\t\n+\tt1\t1\n=\tt1\t(2)\nprint\tt1\t\ngoto\tL1\t"
        );
    }
}
