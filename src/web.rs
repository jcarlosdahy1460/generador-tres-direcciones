// Punto de entrada de la página estática. Compilar con publicar.py.
mod ensamblador;
mod generador;
mod optimizador;
mod tablas;
mod traductor;
use std::cell::RefCell;

// El navegador escribe y lee bytes UTF-8 en la memoria del módulo.
thread_local! {
    static ENTRADA: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())};
    static SALIDA: RefCell<String> = const {RefCell::new(String::new())};
}

#[unsafe(no_mangle)]
pub extern "C" fn reservar(n: usize) -> *mut u8 {
    ENTRADA.with_borrow_mut(|v| {
        v.resize(n, 0);
        v.as_mut_ptr()
    })
}

fn traducir(texto: &str, python: bool) -> Result<String, String> {
    let (codigo, tabla) = if python {
        let (c, t) = texto
            .split_once("\n\n")
            .ok_or("Respuesta de Python incompleta.")?;
        (c.to_string(), t.trim_end().to_string())
    } else {
        generador::analizar(texto)?
    };
    traductor::resultados(codigo, tabla, python)
}

#[unsafe(no_mangle)]
pub extern "C" fn generar(python: bool) -> usize {
    let r = ENTRADA.with_borrow(|v| traducir(&String::from_utf8_lossy(v), python));
    SALIDA.with_borrow_mut(|s| {
        *s = match r {
            Ok(x) => format!("+{x}"),
            Err(e) => format!("-{e}"),
        };
        s.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn salida() -> *const u8 {
    SALIDA.with_borrow(|s| s.as_ptr())
}
