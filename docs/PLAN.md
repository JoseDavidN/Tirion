# Plan: Tirion, visor ligero de Markdown para Linux

Ubicación: `~/Proyectos/tirion` (en quenya, «gran atalaya»: la ciudad élfica de Tolkien). Uso: `tirion archivo.md...` o `tirion carpeta`.

## Decisión técnica
- **Qt6 Widgets**, sin QML, GTK ni motor web. En una prueba mínima en este equipo usó unos 16 MB (PSS), frente a 55 MB de QML.
- **Rust** para la lógica: leer, convertir Markdown (`pulldown-cmark`) y vigilar el archivo (`notify`). Se compila como biblioteca estática con interfaz C.
- **Capa mínima de C++** para la ventana: un `QTextBrowser` de solo lectura que muestra el texto enriquecido generado por Rust. Se compila con CMake, como Mitis.
- **Tema:** colores tomados de la paleta del sistema (`qt6ct`), sin copiar la paleta de Amatista. Si cambia el tema, el visor lo sigue.

## Alcance de la v1
- Títulos, énfasis, listas, tareas, citas, código, enlaces, tablas, tachado e imágenes locales.
- Recarga al guardar desde cualquier editor, conservando la posición de lectura.
- Panel lateral colapsable (`Ctrl+B`) para navegar por una carpeta, y pestañas.
- Colores por nivel de título, negrita, cursiva y código, derivados del acento del tema.
- Zoom, búsqueda con `Ctrl+F` y teclas `j/k`, `g/G`, `q`.
- Marcar y desmarcar tareas con un clic; es lo único que modifica el archivo.
- Fuera: cualquier otra edición, exportar, Mermaid, LaTeX, HTML incrustado salvo unas etiquetas de formato (el resto se muestra como texto) e imágenes remotas (no accede a la red).

## Fases
1. **Base (hecha):** proyecto, arquitectura en `CLAUDE.md` y ventana con texto enviado desde Rust.
   - Comprobar que la ventana toma los colores de `qt6ct` y medir su memoria.
2. **Renderizado (hecho):** `render.rs`, sin depender de Qt y con pruebas propias; escapa el HTML del documento.
   - **Navegación (hecha):** panel lateral, pestañas, colores del documento, diseño redondeado e iconos propios.
   - **Tareas (hecho):** un clic en la casilla cambia `[ ]` por `[x]` en el archivo.
3. **Tiempo real (hecho):** `watch.rs` vigila la carpeta del archivo (inotify) y agrupa eventos unos 100 ms.
   - Soporta editores que guardan reemplazando el archivo (Neovim, VS Code).
   - Si el archivo desaparece, mantiene lo último visible con un aviso y se recupera al volver.
4. **Uso diario (hecho):** zoom, búsqueda, atajos, enlaces web en el navegador y enlaces a otros `.md` en el visor.
5. **Instalación (hecha):** `.desktop`, icono, README y `PKGBUILD`. Yazi abre los `.md` con Tirion. Publicarlo en el repo `[amatista]` o hacerlo predeterminado para `.md` (hoy `amatista-nvim`) se decide aparte.

## Verificación
- Documento de muestra con todos los elementos, más casos vacío, UTF-8 inválido y archivo de 1 MB.
- Recarga: escritura directa, reemplazo, borrado y guardados rápidos seguidos.
- Memoria: objetivo de menos de 40 MB (PSS) con un documento normal, y que no crezca tras 100 recargas.
- Arranque en menos de 0,5 s y CPU en reposo cero.

## Notas
- "Tiempo real" significa al guardar: los cambios sin guardar en el editor no se verían.
- **Color del código (hecho):** `highlight.rs` y `languages.rs`, sin dependencias. Se descartaron KSyntaxHighlighting (10,5 MB instalada) y `syntect` por su peso. No analiza la gramática: un lenguaje desconocido se muestra sin color.
