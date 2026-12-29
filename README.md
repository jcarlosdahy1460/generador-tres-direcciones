# Tres web

[Usar la aplicación](https://jcarlosdahy1460.github.io/generador-tres-direcciones/) · [Guía paso a paso para la defensa](DEFENSA.md)

Generador de código de tres direcciones en Rust. La versión de GitHub Pages usa WebAssembly y carga Pyodide desde jsDelivr cuando se selecciona Python.

## Ejecución local
Descomprime el ZIP y abre la carpeta que contiene Cargo.toml desde File > Open en RustRover.
Abre src/main.rs y pulsa el triángulo verde junto a fn main(). Elige Run.
En Windows se abre el navegador. Si no aparece, abre la dirección que imprime la consola.
Mantén el programa activo mientras usas la página. Pulsa Stop para cerrar el servidor.

## Primer ejercicio
Selecciona Aritmética. Cambia la entrada por x = (2 + 3) * 4; y pulsa Ctrl + Enter.
Compara el orden de las operaciones. Quita el punto y coma y prueba Validar.

## Archivos
- src/main.rs inicia el servidor local y recibe las solicitudes del navegador.
- src/generador.rs analiza la sintaxis, emite temporales y saltos y cuenta las referencias.
- src/index.html contiene el diseño, la onda dibujada con Canvas y los controles.
- src/ejemplo.txt contiene el ejemplo inicial.

Las asignaciones terminan en punto y coma. Usa llaves en if, else, while y do while.
Admite AND, OR, NOT y los operadores aritméticos + - * / %.
La tabla registra identificadores del código fuente. En x = x + 1; hay una asignación y una lectura de x.
Valida sintaxis sin ejecutar el programa ni inferir tipos o valores. Límite de 1500 tokens y 64 KiB.
Ejecuta cargo test para probar el generador. Reinicia el proyecto tras cambiar el HTML, que se integra al compilar.

## Python y ensamblador
Selecciona Python en Entrada para pegar texto, usa Abrir .py (UTF-8) o carga Python · for y print.
Pulsa Generar código. Alterna entre Código 3D, Ensamblador y Tabla de símbolos.
El botón ↓ .s guarda el ensamblador de la pestaña activa.
Para regresar al modo original elige Clásico.

El modo Python necesita Python 3.9 o posterior disponible como python en PATH.
src/lector.py usa ast.parse y recibe los datos por entrada estándar. La aplicación no ejecuta el programa introducido.
Se admiten asignaciones simples y aumentadas, aritmética, comparaciones simples, and/or/not,
if/elif/else, while, for con range(fin) o range(inicio, fin) y print de una expresión numérica.
No se traducen importaciones, funciones definidas por el usuario, colecciones ni cadenas.
El ejemplo de src/ejemplo.py produce 14 al ejecutar su ensamblador.

src/traductor.rs conecta los dos lectores con src/ensamblador.rs.
La salida .s es código fuente para Windows x86-64 con sintaxis Intel de LLVM/GNU, función main y printf del entorno C.
No es un ejecutable ni un archivo MASM. Usa enteros con signo de 64 bits, booleanos como 0/1 y variables inicialmente a cero.
Usa variables inicializadas y valores que quepan en 64 bits. No comprueba desbordamientos ni tipos.
En Clásico / trunca hacia cero. En Python // redondea hacia abajo y / solo se traduce a código 3D.
Los literales decimales se admiten en código 3D, sin salida ensamblador.

## Triples y cuádruplos
Pulsa Generar código en modo Clásico o Python. Ambas tablas representan el código 3D original.
Para x = a + b * c; la fila 0 multiplica b por c. En Triples, la fila 1 suma a y (0).
El signo = lleva el destino primero y el valor después. En Cuádruplos el destino va en Resultado.
Las etiquetas se muestran como label. Los saltos mantienen sus destinos L1, L2, etc.
Un contador que se reasigna conserva su nombre para representar los cambios en los ciclos.
Copiar conserva las columnas de la tabla seleccionada mediante tabulaciones.

## Ejemplos por lenguaje
Selecciona Python antes de abrir Cargar ejemplo. El menú incluye Programa completo, Aritmética,
If / Else, While, Do While (equivalente con una primera vuelta obligatoria) y For y print.
Si cambias de lenguaje con un ejemplo intacto, se carga su equivalente cuando existe.
Si modificaste el texto, se conserva. Restaurar ejemplo recupera el último ejemplo seleccionado.

## Actualizar la versión publicada
Instala el destino con rustup target add wasm32-unknown-unknown y ejecuta python publicar.py desde la raíz. El script regenera docs/ a partir de src/. Comprueba los cambios, ejecuta cargo test y sube los archivos actualizados a la rama main. GitHub Pages publica la carpeta docs/.


## Optimización
Selecciona Aritmética y abre Optimizado para comparar el número de instrucciones y los bytes UTF-8 antes y después. La reducción es (original − optimizado) / original × 100. Las etiquetas solo cuentan para el tamaño en bytes. La pestaña Código 3D, el ensamblador y las tablas conservan la versión original.
