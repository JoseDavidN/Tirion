# Tirion: guía para Claude Code

Visor de Markdown para Linux: ligero, nativo y de solo lectura. Se actualiza cuando
el archivo cambia en el disco. Alcance y tareas pendientes: `docs/PLAN.md`.

## Principios

1. **Ligero.** Entre dos soluciones, la que use menos memoria y dependencias.
   Objetivos: menos de 40 MB (PSS), arranque en menos de 0,5 s y CPU cero en reposo.
2. **Solo visor.** No accede a la red ni escribe en el documento, con una excepción: marcar
   y desmarcar tareas.
3. **Se integra con el sistema.** Usa la paleta, la fuente y los iconos de Qt (`qt6ct`).
4. **El documento no es de confianza.** Ningún contenido puede ejecutar nada ni cerrar el visor.

## Arquitectura

```
app/                  Ventana: C++23 y Qt6 Widgets
  src/main.cpp          Argumentos, errores de arranque y creación de la ventana
  src/mainwindow.*      Ventana: pestañas, atajos y apertura de documentos
  src/icons.*           Iconos propios, dibujados con el color de la paleta
  src/searchbar.*       Barra de búsqueda
  src/sidebar.*         Panel lateral: árbol de documentos de una carpeta
  src/documentview.*    Vista del documento: imágenes locales, fondo del código y cambios de tema
  src/theme.*           Estilo de la ventana y del documento a partir de la paleta
  src/core.*            Única puerta a Rust: convierte a tipos de Qt y libera memoria
  tests/                Pruebas con Qt Test
crates/tirion-core/   Lógica: Rust sin `unsafe` y sin Qt
  src/document.rs       Lectura del archivo y sus errores
  src/render.rs         Markdown a HTML de Qt
  src/html.rs           Etiquetas HTML admitidas en el documento
  src/highlight.rs      Partes del código que llevan color
  src/languages.rs      Tabla de lenguajes que se colorean
  src/sections.rs       Secciones a las que llevan los enlaces `#…`
  src/tasks.rs          Marcar tareas: lo único que escribe en el documento
  src/watch.rs          Aviso cuando cambia un documento abierto
packaging/            Icono, entrada del lanzador y PKGBUILD
docs/muestra/         Documento con todos los elementos, para revisar cambios visuales
crates/tirion-ffi/    Interfaz C entre las dos partes
  src/lib.rs            Único lugar de Rust con `unsafe`
  include/tirion.h      Cabecera escrita a mano
```

Las dependencias van en un solo sentido: `app → tirion-ffi → tirion-core`.

### Reglas que no se rompen

- **Dónde va cada cosa:** lo que se puede probar sin ventana va en `tirion-core`. C++ solo
  muestra, recibe teclas y ratón, y aplica el tema.
- **`tirion-core`** mantiene `#![forbid(unsafe_code)]` y no conoce Qt ni la interfaz C.
- **`tirion-ffi`** solo traduce tipos y errores; no contiene lógica.
- **Solo `core.cpp` incluye `tirion.h`.** El resto de C++ usa el espacio de nombres `core`.
- **Frontera C:**
  - `lib.rs` y `tirion.h` se cambian juntos y con una prueba en `app/tests/`.
  - La memoria que reserva Rust la libera Rust, y en C++ siempre tiene un dueño RAII.
  - Ningún pánico sale de Rust: se atrapa y se devuelve como error.
  - Las rutas cruzan como bytes, porque en Linux pueden no ser UTF-8.
- **Colores:** el HTML de Rust no lleva colores. Los pone `theme.cpp` desde `QPalette`; no
  se escriben colores fijos. Los de títulos, negrita, cursiva y código giran el tono del
  acento y mantienen un contraste mínimo de 4,5 con el fondo.
- **HTML del documento:** todo texto se escapa en `render.rs` y solo se genera el
  subconjunto de HTML que admite `QTextDocument`. `html.rs` tiene la lista de etiquetas
  admitidas: nunca se copian, se reconstruyen con los atributos conocidos y siempre se cierran.
  El resto se muestra como texto y las imágenes remotas quedan como enlace. El anidamiento tiene un límite (`MAX_DEPTH`).
- **Estilo:** `render.rs` pone clases y `theme.cpp` les da aspecto; se cambian juntos.
- **Enlaces:** solo web, correo y Markdown local. Nunca se abre otro archivo del disco, porque
  podría ejecutar algo.
- **Escritura:** solo `tasks.rs`. Cambia los tres bytes de `[ ]` en su sitio, sin reescribir el
  archivo, y nunca si el contenido difiere del que se muestra.
- **Hilos:** los widgets solo se tocan desde el hilo principal. El aviso de `watch.rs` llega
  desde su hilo sin datos, y `core.cpp` lo pasa al principal con una conexión en cola.
- **Sin motor web, QML ni GTK.**

Cambiar una de estas reglas requiere la aprobación del usuario y actualizar este archivo.

## Buenas prácticas

### General
- Lo más simple que resuelva la tarea actual. Sin abstracciones ni opciones «por si acaso».
- Cada archivo tiene una responsabilidad. Si cuesta describirla en una frase, se divide.
- Nombres en inglés. Comentarios, documentación y textos visibles en español.
- Los comentarios explican el porqué, no repiten el código.
- Cada dependencia nueva se justifica ante el usuario: qué aporta, cuánto pesa y qué alternativa hay.
- El rendimiento se mide antes y después de optimizar.

### Rust
- Errores con tipos propios y `Result`. Sin `unwrap`, `expect` ni `panic!` fuera de las pruebas.
- Cada bloque `unsafe` lleva un comentario `// SAFETY:` con la razón por la que es correcto.
- Todo elemento público está documentado. `rustfmt` y `clippy` pasan sin avisos.

### C++
- Sin `new` suelto: cada objeto tiene padre de Qt o un dueño RAII.
- Conexiones con punteros a función o lambdas con objeto de contexto, nunca `SIGNAL`/`SLOT`.
- `const` por defecto, `QStringLiteral` para textos y constantes con nombre para las medidas.
- Estilo: 4 espacios, miembros con `m_`, tipos en `PascalCase` y funciones en `camelCase`.

### Pruebas
- Cada función nueva lleva pruebas y cada error corregido, una que fallaba antes.
- La lógica se prueba en su módulo de Rust; `app/tests/` prueba la unión y la ventana.
- Casos que siempre cuentan: vacío, UTF-8 inválido, archivo grande, archivo que desaparece.

## Comandos

```bash
cmake -S . -B build -G Ninja && cmake --build build   # compilar
./build/tirion archivo.md                             # ejecutar
./scripts/verificar.sh                                # formato, avisos, compilación y pruebas
```

## Marca

Tirion comparte familia con Mitis y StartCode Panel. El icono (`packaging/tirion.svg`) es una torre
en forma de T con una lámpara, por el significado del nombre. Usa el marco, los degradados
(`#2a1352 → #4a1438` y `#a855f7 → #ec4899`), la tinta `#f4f1ff` y el trazo de 14 de Mitis.

## Forma de trabajo

- Se avanza por las fases de `docs/PLAN.md`; al terminar una tarea se marca ahí.
- Un cambio está terminado cuando `./scripts/verificar.sh` pasa y, si es visual, se ha visto en la ventana.
- La versión se define solo en `Cargo.toml`.
- Commits pequeños, en español y en presente («Añade la búsqueda»). Solo cuando el usuario lo pida.
