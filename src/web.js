const basePy='https://cdn.jsdelivr.net/pyodide/v0.27.7/full/'
let pythonRuntime, rustModule
async function initPy(){
 await new Promise((resolve,reject)=>{
  const script=document.createElement('script')
  script.src=basePy+'pyodide.js'
  script.onload=resolve
  script.onerror=()=>reject(Error('No se pudo descargar Python. Revisa tu conexión.'))
  document.head.append(script)
 })
 const py=await loadPyodide({indexURL:basePy})
 const response=await fetch('./lector.py')
 if(!response.ok)throw Error('No se encontró el lector de Python.')
 py.globals.set('lector_fijo',await response.text())
 py.runPython(`
import contextlib, sys, io
def analizar_fuente(fuente):
    salida = io.StringIO()
    anterior = sys.stdin
    try:
        sys.stdin = io.StringIO(fuente)
        with contextlib.redirect_stdout(salida):
            exec(lector_fijo, {})
        return '+' + salida.getvalue()
    except SystemExit as e:
        return '-' + str(e)
    finally:
        sys.stdin = anterior
`)
 return py.globals.get('analizar_fuente')
}
async function webAnalyze(source,isPython){
 const encoder=new TextEncoder()
 if(encoder.encode(source).length>65536)throw Error('El programa supera los 64 KiB.')
 if(isPython){
  statusText.textContent='Preparando Python en el navegador…'
  pythonRuntime??=initPy().catch(e=>{pythonRuntime=null;throw e})
  const respuesta=(await pythonRuntime)(source)
  if(respuesta[0]!=='+' )throw Error(respuesta.slice(1))
  source=respuesta.slice(1)
 }
 rustModule??=fetch('./tres.wasm').then(r=>r.arrayBuffer()).then(b=>WebAssembly.instantiate(b))
 const api=(await rustModule).instance.exports
 const data=encoder.encode(source)
 const ptr=api.reservar(data.length)
 new Uint8Array(api.memory.buffer,ptr,data.length).set(data)
 const size=api.generar(Number(isPython))
 const text=new TextDecoder().decode(new Uint8Array(api.memory.buffer,api.salida(),size))
 return {ok:text[0]==='+',text:async()=>text.slice(1)}
}
