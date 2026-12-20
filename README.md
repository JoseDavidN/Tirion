<img src="packaging/tirion.svg" alt="Icono de Tirion" width="96">

# Tirion

Visor ligero de Markdown para Linux, hecho con Qt Widgets y Rust. Solo muestra
documentos; lo único que modifica en ellos son las casillas de las tareas.

El nombre significa «gran atalaya» en quenya, la lengua élfica de Tolkien.

Muestra documentos con formato, en pestañas y con panel lateral, y se actualiza solo al
guardar el archivo desde cualquier editor. Las fases del proyecto están en
[docs/PLAN.md](docs/PLAN.md).

## Compilar

Hacen falta Qt 6.8 o posterior, Rust, CMake 3.25, Ninja y un compilador con C++23.
En Arch: `qt6-base rust cmake ninja gcc`.

```bash
cmake -S . -B build -G Ninja
cmake --build build
./build/tirion archivo.md   # uno o varios archivos, en pestañas
./build/tirion carpeta      # con el panel lateral; sin ruta, la carpeta actual
```

## Instalar

Solo para tu usuario, en `~/.local` (esa carpeta `bin` debe estar en el `PATH`):

```bash
cmake --install build --prefix ~/.local --strip
```

Como paquete de Arch, desde el último commit: `cd packaging && makepkg -si`.

Para que Yazi abra los Markdown con Tirion, en `~/.config/yazi/yazi.toml`:

```toml
[opener]
tirion = [{ run = "tirion %s", orphan = true, desc = "Ver con Tirion" }]

[open]
prepend_rules = [{ url = "*.{md,markdown}", use = ["tirion", "edit", "reveal"] }]
```

## Uso

| Acción | Cómo |
|---|---|
| Mostrar u ocultar el panel lateral | `Ctrl+B` o el botón a la izquierda de las pestañas |
| Abrir en la pestaña actual | Clic en el panel, o `Intro` |
| Abrir en otra pestaña | Clic central o `Ctrl`+clic |
| Buscar | `Ctrl+F`; `Intro` y `Mayús+Intro` para avanzar y retroceder, `Esc` para cerrar |
| Cambiar el tamaño | `Ctrl++`, `Ctrl+-`, `Ctrl+0` o `Ctrl`+rueda |
| Moverse | `j` y `k`, `g` al principio, `G` al final |
| Abrir un enlace en otra pestaña | Clic central o `Ctrl`+clic |
| Salir | `q` |
| Cambiar de pestaña | `Ctrl+Tab` |
| Marcar o desmarcar una tarea | Clic en la casilla; se guarda en el archivo |
| Cerrar la pestaña | `Ctrl+W` |

Para comprobar el proyecto completo: `./scripts/verificar.sh`.
