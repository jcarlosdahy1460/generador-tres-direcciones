use std::collections::{HashMap, HashSet};

// Si el resultado entero no cabe en i64 se conserva la operación original.
fn plegar(expr: &str, python: bool) -> Option<i64> {
    let partes = expr.split_whitespace().collect::<Vec<_>>();
    let [a, op, b] = partes.as_slice() else {
        return None;
    };
    let (x, y) = (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?);
    match *op {
        "+" => x.checked_add(y),
        "-" => x.checked_sub(y),
        "*" => x.checked_mul(y),
        "/" if !python => x.checked_div(y),
        "%" if !python => x.checked_rem(y),
        "//" | "%" if python => {
            let q = x.checked_div(y)?;
            let r = x.checked_rem(y)?;
            let ajustar = r != 0 && (r < 0) != (y < 0);
            if *op == "//" {
                q.checked_sub(i64::from(ajustar))
            } else if ajustar {
                r.checked_add(y)
            } else {
                Some(r)
            }
        }
        _ => None,
    }
}

pub fn optimizar(codigo: &str, tabla: &str, python: bool) -> String {
    let variables: HashSet<_> = tabla
        .lines()
        .filter_map(|l| l.split_once('\t').map(|p| p.0))
        .collect();
    let mut apariciones = HashMap::new();
    for palabra in codigo.split_whitespace() {
        *apariciones.entry(palabra).or_insert(0usize) += 1;
    }
    let mut salida: Vec<String> = Vec::new();
    for linea in codigo.lines() {
        let Some((destino, expr)) = linea.split_once(" = ") else {
            salida.push(linea.into());
            continue;
        };
        let mut valor = expr.to_string();
        // Solo combinar instrucciones contiguas con un temporal de un único uso.
        // Un salto o etiqueta intermedia impide la combinación.
        if let Some((temp, anterior)) = salida.last().and_then(|s| s.split_once(" = ")) {
            if !variables.contains(temp) && apariciones.get(temp) == Some(&2) && temp != destino {
                if valor == temp {
                    valor = anterior.to_owned();
                    salida.pop();
                } else if anterior.parse::<i64>().is_ok()
                    && valor.split_whitespace().any(|x| x == temp)
                {
                    valor = valor
                        .split_whitespace()
                        .map(|x| if x == temp { anterior } else { x })
                        .collect::<Vec<_>>()
                        .join(" ");
                    salida.pop();
                }
            }
        }
        if let Some(n) = plegar(&valor, python) {
            valor = n.to_string();
        }
        salida.push(format!("{destino} = {valor}"));
    }
    salida.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clasico(s: &str) -> String {
        let (c, t) = crate::generador::analizar(s).unwrap();
        optimizar(&c, &t, false)
    }
    #[test]
    fn constantes() {
        assert_eq!(clasico("x = 2 + 3 * 4;"), "x = 14");
    }
    #[test]
    fn conservar_variables() {
        assert_eq!(clasico("t1 = 4; x = t1 + 1;"), "t1 = 4\nx = t1 + 1");
    }
    #[test]
    fn ciclo() {
        assert_eq!(
            clasico("while (i < 5) { i = i + 1; }"),
            "L1:\nt1 = i < 5\nifFalse t1 goto L2\ni = i + 1\ngoto L1\nL2:"
        );
    }
    #[test]
    fn limites() {
        assert_eq!(clasico("x = 5 / 0;"), "x = 5 / 0");
        assert_eq!(plegar("9223372036854775807 + 1", false), None);
        assert_eq!(plegar("7 / 2", true), None);
        assert_eq!(plegar("-7 // 2", true), Some(-4));
        assert_eq!(plegar("-7 % 2", true), Some(1));
    }
    #[test]
    fn sin_cambios() {
        assert_eq!(clasico("x = 5;"), "x = 5");
    }
    #[test]
    fn varios_usos() {
        let c = "t1 = a + b\nx = t1\ny = t1";
        assert_eq!(optimizar(c, "", false), c);
    }
}
