"""Construye docs/ para GitHub Pages desde los mismos archivos que usa Cargo."""
from pathlib import Path
import subprocess
import hashlib
import html
import shutil

base = Path(__file__).resolve().parent
src = base / 'src'
docs = base / 'docs'
docs.mkdir(exist_ok=True)
subprocess.run(['rustc', '--edition=2024', '--crate-type=cdylib',
                '--target=wasm32-unknown-unknown', '-Copt-level=s', '-Cstrip=symbols',
                '-Clink-arg=-zstack-size=16777216', str(src/'web.rs'),
                '-o', str(docs/'tres.wasm')], check=True)
def leer(nombre):
    return (src/nombre).read_text(encoding='utf8')
pagina = leer('index.html').replace('{{ejemplo}}',html.escape(leer('ejemplo.txt'))).replace('{{python}}',leer('ejemplo.py'))
pagina = pagina.replace('● Local','● WebAssembly').replace('<script>', '<script>\n'+leer('web.js')+'\n',1)
version = hashlib.sha256((docs/'tres.wasm').read_bytes()).hexdigest()[:12]
pagina = pagina.replace('./tres.wasm', './tres.wasm?v=' + version)
inicio = pagina.index("const r=await fetch('/generar'")
fin = pagina.index('\n', inicio)
pagina = pagina[:inicio]+"const r=await webAnalyze(src.value,$('lang').value==='python')"+pagina[fin:]
pagina = pagina.replace('Conexión perdida. Inicia el proyecto desde RustRover.', 'No se pudo cargar el módulo web. Recarga la página.')
(docs/'index.html').write_text(pagina,encoding='utf8')
(docs/'.nojekyll').touch()
shutil.copyfile(src/'lector.py',docs/'lector.py')
