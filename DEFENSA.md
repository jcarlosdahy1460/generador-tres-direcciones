# Cómo defender el generador de tres direcciones

[Probar la aplicación](https://jcarlosdahy1460.github.io/generador-tres-direcciones/)

## 1. Presentación de 30 segundos

«Este proyecto transforma un programa en instrucciones intermedias sencillas. En una operación como t1 = b * c aparecen hasta tres direcciones, dos operandos y un destino. El generador respeta la prioridad de las operaciones y representa las decisiones y los ciclos con etiquetas y saltos. A partir del mismo código intermedio construyo triples, cuádruplos y ensamblador».

## 2. De la pantalla al generador

1. En [main.rs](src/main.rs), busca fn main. Cuando ejecutas cargo run, TcpListener escucha en tu computadora. Intenta el puerto 7878 y, si ya está ocupado, pide otro puerto disponible. En Windows abre el navegador. El ciclo incoming recibe conexiones y crea un hilo para atender cada una.
2. En atender, GET / devuelve la interfaz. include_str! incorpora los archivos de texto al compilar. Por eso debes recompilar si cambias el HTML. En [index.html](src/index.html), analyze recoge el texto y lo envía a POST /generar. La cabecera X-Editor indica el lenguaje.
3. En [traductor.rs](src/traductor.rs), procesar elige el lector. El clásico usa Rust. El de Python inicia un intérprete aislado y le pasa el texto por la entrada estándar. Ambos devuelven código 3D y símbolos.
4. resultados llama a ensamblador::traducir y tablas::construir. Los seis resultados viajan como texto separado por el carácter de control hexadecimal 1E. JavaScript separa los campos y muestra la pestaña seleccionada. Validar usa el mismo análisis, pero solo presenta los símbolos y el estado.
5. En la página pública cambia el transporte. [web.js](src/web.js) pasa bytes UTF-8 a [web.rs](src/web.rs), compilado a WebAssembly. No se necesita el servidor de tu PC. El modo Python carga Pyodide a través de internet. El lector fijo analiza el texto del editor como datos.

## 3. Primera demostración en modo Clásico

Escribe y pulsa **Generar código**.

```c
x = a + b * c;
```

En [generador.rs](src/generador.rs) sigue estas funciones.

- analizar recorre los caracteres con un iterador. Agrupa identificadores, números y operadores. Guarda cada pieza junto con su número de línea. Aquí obtiene x, =, a, +, b, *, c y punto y coma.
- Parser guarda tokens, posición de lectura, instrucciones emitidas y contadores de temporales y etiquetas. actual consulta la pieza actual. tomar avanza si coincide. exigir devuelve un error si falta una pieza obligatoria.
- instruccion reconoce el destino x, exige el signo igual y pide a expr que resuelva la expresión.
- expr usa precedencia y recursión. Al leer +, de prioridad 4, analiza la derecha con mínimo 5. Como * tiene prioridad 5, procesa b * c antes de sumar. Las operaciones binarias de igual prioridad se agrupan de izquierda a derecha gracias a expr(prec + 1).
- calcular crea un temporal, escribe la operación en salida y devuelve su nombre. Si ya existe una variable t1, busca otro nombre libre. La asignación final se emite al reconocer el punto y coma.

```text
t1 = b * c
t2 = a + t1
x = t2
```

Con a = 2, b = 3 y c = 4, el cálculo manual da 12, 14 y finalmente x = 14. La aplicación muestra las instrucciones. Para probar el orden, cambia a x = (a + b) * c; y observa que la primera línea ahora es la suma.

## 4. Tres vistas que debes saber distinguir

En [tablas.rs](src/tablas.rs), construir interpreta cada instrucción del código intermedio.

| Fila | Triple (operador, argumento 1, argumento 2) | Cuádruplo (operador, argumento 1, argumento 2, resultado) |
|---|---|---|
| 0 | (*, b, c) | (*, b, c, t1) |
| 1 | (+, a, (0)) | (+, a, t1, t2) |
| 2 | (=, x, (1)) | (=, t2, —, x) |

En los triples, (0) referencia el resultado de la primera fila. En la asignación se escribe el destino primero. En los cuádruplos el destino ocupa la última columna. Un contador que cambia durante un ciclo puede requerir una asignación explícita en triples.

La tabla de símbolos se obtiene del programa fuente. Para x = a + b * c; hay una escritura de x y una lectura de cada una de las otras tres variables. Los temporales generados se excluyen. El conteo indica apariciones escritas, no iteraciones ejecutadas.

## 5. Segunda demostración con un ciclo

```c
i = 0;
while (i < 3) {
    i = i + 1;
}
```

| Instrucción | Explicación oral |
|---|---|
| i = 0 | Inicializo el contador una sola vez. |
| L1: | Aquí empieza cada comprobación. |
| t1 = i < 3 | La comparación se vuelve a calcular en cada vuelta. |
| ifFalse t1 goto L2 | Si es falsa, salgo del ciclo. |
| t2 = i + 1 | Calculo el siguiente valor. |
| i = t2 | Actualizo la variable. |
| goto L1 | Regreso a la condición. |
| L2: | Continúa el programa después del ciclo. |

Pregunta probable del ingeniero: ¿qué pasa si i comienza en 3? El while ejecuta el cuerpo cero veces. En do while la comparación está al final, así que el cuerpo se ejecuta al menos una vez.

En if/else, ifFalse salta al bloque alternativo. El goto al final de la rama verdadera evita ejecutar también el else. En el ejemplo completo señala dónde se calculan NOT, AND y OR. En modo clásico se calculan ambos operandos lógicos. En Python se usan saltos para el cortocircuito.

## 6. Tercera demostración y límites

- Quita el punto y coma de x = 2 + 3; para mostrar la detección de errores. Después usa x = 2 @ 3; para distinguir un símbolo inválido de una instrucción incompleta.
- En Python elige For y print. [lector.py](src/lector.py) usa ast.parse para reconocer la estructura y recorre sus nodos. range(5) produce un contador con límite exclusivo. La suma manual del ejemplo es 0 + 1 + 4 + 1 + 8 = 14.
- En [ensamblador.rs](src/ensamblador.rs), busca imul. Los operandos se cargan en rax y r10. La multiplicación queda en rax y se guarda en memoria. Un goto se convierte en jmp. Para ifFalse se comprueba el valor con test y se salta con je cuando vale cero.
- El archivo .s contiene instrucciones x86-64 para Windows. La página genera texto, sin ejecutar el ensamblador. Solo admite enteros con signo de 64 bits en esta salida. En Python, / puede producir decimales y // realiza división entera hacia abajo.
- El modo clásico implementa análisis léxico y sintáctico con generación directa. No construye un AST explícito ni realiza comprobación completa de tipos, inicialización o divisiones por cero. El lector de Python admite un subconjunto, sin funciones personalizadas ni importaciones.

## 7. Rust para explicar el código en pantalla

| Fragmento | Cómo leerlo |
|---|---|
| mod generador; | Integra el módulo del archivo generador.rs. |
| pub fn analizar | Función que otros módulos pueden usar. |
| texto: &str | Recibe una vista prestada del texto. |
| String | Texto que posee su memoria y puede devolverse como resultado. |
| Vec<(String, usize)> | Lista dinámica de parejas de texto y número de línea. |
| struct Parser e impl Parser | La estructura guarda el estado y el bloque impl define sus métodos. |
| &self y &mut self | El primero permite consultar el estado. El segundo permite modificarlo, por ejemplo al avanzar de token. |
| Result, Ok y Err | Una operación puede devolver un resultado válido o un error. |
| ? | Obtiene el valor si hay éxito y propaga el error si falla. |
| match | Distingue casos según el valor o la forma de los datos. |
| BTreeMap | Guarda datos por clave ordenada, como los nombres de las variables. |

Antes de presentar, ejecuta cargo test en la terminal de RustRover. Practica las tres demostraciones y predice la primera instrucción antes de pulsar el botón.

## 8. Demostrar la optimización

Elige Aritmética y compara Código 3D con Optimizado. En [optimizador.rs](src/optimizador.rs) se combinan operaciones con constantes enteras y se eliminan copias de temporales cuando solo se usan una vez en la instrucción siguiente. Se respetan los límites de los bloques y se conservan las variables del usuario.

Para x = 2 + 3 * 4; primero se calcula 3 * 4, después 2 + 12 y finalmente queda x = 14. Las instrucciones bajan de 3 a 1. El porcentaje de reducción es (3 − 1) / 3 × 100 = 66,67 %. El texto pasa de 29 a 6 bytes, una reducción de 79,31 %. Las etiquetas no cuentan como instrucciones, pero sus caracteres y los saltos de línea sí ocupan bytes.

Prueba x = 5; para mostrar un caso sin cambios. Los porcentajes describen la representación intermedia. No miden velocidad de ejecución ni tamaño del ejecutable. Las demás pestañas conservan la versión original para poder compararla.
