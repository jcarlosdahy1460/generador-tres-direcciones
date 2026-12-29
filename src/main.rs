
mod ensamblador;
mod generador;
mod optimizador;
mod tablas;
mod traductor;
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    time::Duration,
};

fn atender(mut socket: TcpStream) -> io::Result<()> {
    socket.set_read_timeout(Some(Duration::from_secs(4)))?;
    let mut lector = BufReader::new((&socket).take(100000));
    let mut linea = String::new();
    lector.read_line(&mut linea)?;
    let ruta = linea.clone();
    let mut largo = 0usize;
    let mut editor = false;
    let mut python = false;
    loop {
        linea.clear();
        if lector.read_line(&mut linea)? == 0 {
            return Ok(());
        }
        if linea.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = linea.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                largo = v.trim().parse().unwrap_or(0)
            }
            if k.eq_ignore_ascii_case("x-editor") {
                editor = true;
                python = v.trim() == "python";
            }
        }
    }
    let (codigo, tipo, cuerpo) = if ruta.starts_with("GET / ") {
        (
            "200 OK",
            "html",
            include_str!("index.html")
                .replace("{{python}}", include_str!("ejemplo.py"))
                .replace(
                    "{{ejemplo}}",
                    &include_str!("ejemplo.txt")
                        .replace('&', "&amp;")
                        .replace('<', "&lt;"),
                ),
        )
    } else if ruta.starts_with("POST /generar ") && editor && largo <= 65536 {
        let mut datos = vec![0; largo];
        lector.read_exact(&mut datos)?;
        match traductor::procesar(&String::from_utf8_lossy(&datos), python) {
            Ok(texto) => ("200 OK", "plain", texto),
            Err(e) => ("400 Bad Request", "plain", e),
        }
    } else {
        (
            "400 Bad Request",
            "plain",
            "Solicitud inválida o mayor de 64 KiB".into(),
        )
    };
    write!(
        socket,
        "HTTP/1.1 {codigo}\r\nContent-Type: text/{tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
        cuerpo.len()
    )
}

fn main() -> io::Result<()> {
    let servidor =
        TcpListener::bind("127.0.0.1:7878").or_else(|_| TcpListener::bind("127.0.0.1:0"))?;
    let url = format!("http://{}/", servidor.local_addr()?);
    println!("Abre {url} en tu navegador. Detén el servidor con Ctrl+C.");
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn();
    for socket in servidor.incoming().flatten() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(move || {
                let _ = atender(socket);
            })?;
    }
    Ok(())
}
