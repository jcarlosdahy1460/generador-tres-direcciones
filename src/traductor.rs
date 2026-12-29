use crate::ensamblador;
#[cfg(not(target_arch = "wasm32"))]
use std::{
    io::Write,
    process::{Command, Stdio},
};

#[cfg(not(target_arch = "wasm32"))]
fn leer_python(texto: &str) -> Result<(String, String), String> {
    // Solo se ejecuta el lector incluido. La entrada llega como datos por stdin.
    let mut hijo = Command::new("python")
        .args(["-I", "-S", "-X", "utf8", "-c", include_str!("lector.py")])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Se necesita Python 3 disponible en PATH.")?;
    hijo.stdin
        .take()
        .unwrap()
        .write_all(texto.as_bytes())
        .map_err(|_| "No se pudo enviar el texto a Python.")?;
    let salida = hijo
        .wait_with_output()
        .map_err(|_| "No se pudo leer la respuesta de Python.")?;
    if !salida.status.success() {
        return Err(String::from_utf8_lossy(&salida.stderr).trim().to_string());
    }
    let datos = String::from_utf8_lossy(&salida.stdout).replace("\r\n", "\n");
    let (codigo, tabla) = datos
        .split_once("\n\n")
        .ok_or("Respuesta de Python incompleta.")?;
    Ok((codigo.to_string(), tabla.trim_end().to_string()))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn procesar(texto: &str, python: bool) -> Result<String, String> {
    let (codigo, tabla) = if python {
        leer_python(texto)?
    } else {
        crate::generador::analizar(texto)?
    };
    resultados(codigo, tabla, python)
}

pub fn resultados(codigo: String, tabla: String, python: bool) -> Result<String, String> {
    let optimizado = crate::optimizador::optimizar(&codigo, &tabla, python);
    let asm = ensamblador::traducir(&codigo, python)
        .unwrap_or_else(|e| format!("Ensamblador no disponible. {e}"));
    let (triples, cuadruplos) = crate::tablas::construir(&codigo, &tabla)?;
    Ok(format!(
        "{codigo}\x1e{tabla}\x1e{asm}\x1e{triples}\x1e{cuadruplos}\x1e{optimizado}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ejemplo_python() {
        let s = procesar(include_str!("ejemplo.py"), true).unwrap();
        assert!(s.contains("suma\t1\t3\t3"));
        assert!(s.contains("call printf") && s.contains("idiv r10"));
    }
    #[test]
    fn modo_clasico() {
        let s = procesar(include_str!("ejemplo.txt"), false).unwrap();
        assert!(s.contains("imul rax") && s.contains("jne L5"))
    }
    #[test]
    fn invalido() {
        assert!(
            procesar("if x\n  y=1", true)
                .unwrap_err()
                .contains("Línea 1")
        );
        assert!(procesar("import os", true).is_err());
    }
    #[test]
    fn decimales() {
        assert!(
            procesar("x = 7 / 2", true)
                .unwrap()
                .contains("Ensamblador no disponible")
        );
        assert!(
            procesar("x = 1.5;", false)
                .unwrap()
                .contains("Ensamblador no disponible")
        )
    }
    #[test]
    fn python_while() {
        let s = procesar("t1 = 0\nwhile t1 < 5 and not (t1 == 3):\n    t1 += 1", true).unwrap();
        assert!(s.contains("t2 = t1 < 5") && s.contains("sete al"));
    }
}

#[cfg(test)]
#[test]
fn ejemplos_python_del_menu() {
    let pagina = include_str!("index.html")
        .replace("{{python}}", include_str!("ejemplo.py"))
        .replace("\r\n", "\n");
    let ejemplos = pagina
        .split_once("id=\"pythonExamples\">")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0
        .trim();
    assert_eq!(ejemplos.split("\n---\n").count(), 6);
    for ejemplo in ejemplos.split("\n---\n") {
        let respuesta = procesar(ejemplo, true).unwrap();
        let campos: Vec<_> = respuesta.split('\x1e').collect();
        assert_eq!(campos.len(), 6);
        assert!(campos[2].starts_with(".intel"));
        assert!(campos.iter().all(|campo| !campo.is_empty()));
    }
}
