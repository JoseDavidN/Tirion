<h1 align="center">
  <img src="packaging/tirion.svg" alt="" width="160"><br>
  Tirion
</h1>

<p align="center">
  <strong>La atalaya desde la que lees tus documentos.</strong><br>
  Visor de Markdown para Linux: nativo, ligero y siempre al día.
</p>

<p align="center">
  <img src="docs/captura.png" alt="Tirion con el panel lateral, dos pestañas y un documento abierto" width="860">
</p>

## Qué es

Tirion muestra archivos Markdown con formato y se actualiza solo en cuanto los guardas desde tu
editor. Escribes en Neovim, VS Code o el que prefieras, y lees en Tirion.

- **Lectura en vivo:** refleja cada guardado sin perder el punto por el que ibas.
- **Carpetas y pestañas:** un panel lateral para moverte entre documentos y varios abiertos a la vez.
- **Tareas:** un clic en una casilla la marca en el propio archivo.
- **Código con color:** en más de veinte lenguajes, con los tonos de tu tema.
- **Enlaces y búsqueda:** salta entre documentos y secciones, y busca en lo que lees.
- **Tu tema:** toma los colores del sistema, claros u oscuros.

## Por qué se llama Tirion

En quenya, la lengua de los altos elfos de Tolkien, *Tirion* significa «gran atalaya». Es la ciudad
blanca que los elfos levantaron sobre la colina de Túna. En lo alto de su torre, la Mindon Eldaliéva,
brillaba una lámpara de plata que se veía desde muy lejos, mar adentro.

El programa hace lo mismo con tus documentos: vigila desde arriba, en silencio, y te muestra lo que
cambia. Por eso su icono es una torre con una lámpara encendida, y la torre forma una T.

## Filosofía

Una atalaya sirve para ver. No labra los campos que vigila ni necesita ser un palacio.

- **Ver, no editar.** Ya tienes un editor que te gusta. Tirion no compite con él: lo acompaña. Lo
  único que cambia en un documento son las casillas de las tareas, y solo cuando tú las pulsas.
- **Ligero de verdad.** Leer texto no debería necesitar un navegador entero. Tirion no lleva motor
  web: usa unos 20 MB de memoria con documentos normales y nada de procesador mientras espera.
- **Discreto.** No accede a la red, no recopila datos y no pide cuentas. Una imagen remota se queda en
  un enlace hasta que decidas abrirlo.
- **Desconfiado con lo ajeno.** Un documento puede venir de cualquier parte. De su
  HTML solo se admiten unas pocas etiquetas de formato, y un enlace nunca abre un programa de tu disco.
- **Parte de tu escritorio.** Hecho para Linux, con sus colores, sus tipografías y sus costumbres.

## Instalación

> **Solo se ha probado en Amatista**, un escritorio sobre Arch Linux con Hyprland. No se sabe cómo se
> comporta en otras distribuciones de Linux ni en otros escritorios.

### Requisitos

Qt 6.8 o posterior, Rust 1.91 o posterior, CMake 3.25, Ninja y un compilador con C++23. En Arch Linux:

```bash
sudo pacman -S --needed qt6-base rust cmake ninja gcc
```

Rust, CMake y Ninja solo hacen falta para compilar.

### Para tu usuario

Desde la carpeta del proyecto:

```bash
cmake -S . -B build -G Ninja
cmake --build build
cmake --install build --prefix ~/.local --strip
```

Instala el programa, el icono y la entrada del lanzador en `~/.local`. La carpeta `~/.local/bin` debe
estar en el `PATH`. Para desinstalarlo:

```bash
rm ~/.local/bin/tirion \
   ~/.local/share/applications/tirion.desktop \
   ~/.local/share/icons/hicolor/scalable/apps/tirion.svg
```

### Como paquete de Arch Linux

Compila el último commit del repositorio:

```bash
cd packaging
makepkg -si
```

Si antes lo instalaste en `~/.local`, desinstálalo: esa copia tendría prioridad.

## Uso

```bash
tirion notas.md              # un documento
tirion notas.md ideas.md     # varios, en pestañas
tirion ~/Documentos/notas    # una carpeta, con el panel lateral
tirion                       # la carpeta actual
```

| Acción | Cómo |
|---|---|
| Mostrar u ocultar el panel lateral | `Ctrl+B` o el botón a la izquierda de las pestañas |
| Abrir en la pestaña actual | Clic en el panel, o `Intro` |
| Abrir en otra pestaña | Clic central o `Ctrl`+clic, en el panel o en un enlace |
| Cambiar de pestaña | `Ctrl+Tab` |
| Cerrar la pestaña | `Ctrl+W` |
| Marcar o desmarcar una tarea | Clic en la casilla; se guarda en el archivo |
| Buscar | `Ctrl+F`; `Intro` y `Mayús+Intro` para avanzar y retroceder, `Esc` para cerrar |
| Cambiar el tamaño | `Ctrl++`, `Ctrl+-`, `Ctrl+0` o `Ctrl`+rueda |
| Moverse | `j` y `k`, `g` al principio, `G` al final |
| Salir | `q` |

### Con Yazi

Para abrir los Markdown con `Intro`, en `~/.config/yazi/yazi.toml`:

```toml
[opener]
tirion = [{ run = "tirion %s", orphan = true, desc = "Ver con Tirion" }]

[open]
prepend_rules = [{ url = "*.{md,markdown}", use = ["tirion", "edit", "reveal"] }]
```

Para abrir la carpeta en la que estás con `T`, en `~/.config/yazi/keymap.toml`:

```toml
[mgr]
prepend_keymap = [
  { on = "T", run = "shell --orphan 'tirion .'", desc = "Abrir la carpeta en Tirion" },
]
```

## Desarrollo

La lógica está en Rust y la ventana en C++ con Qt Widgets. La arquitectura y las reglas del proyecto
están en [CLAUDE.md](CLAUDE.md), y las fases en [docs/PLAN.md](docs/PLAN.md). Antes de dar por
terminado un cambio:

```bash
./scripts/verificar.sh
```

## Licencia

[GPL-3.0](LICENSE). Incluye [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) (MIT) y
[notify](https://github.com/notify-rs/notify) (CC0) para interpretar Markdown y vigilar los archivos.

Tirion es de la misma casa que Mitis, el navegador ligero, y StartCode Panel.
