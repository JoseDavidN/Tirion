# Tirion

Visor ligero de Markdown para Linux, hecho con Qt Widgets y Rust. Solo muestra
documentos, no los edita.

El nombre significa «gran atalaya» en quenya, la lengua élfica de Tolkien.

**Estado:** en desarrollo. Abre archivos y muestra su texto sin formato. Lo
pendiente está en [docs/PLAN.md](docs/PLAN.md).

## Compilar

Hacen falta Qt 6.8 o posterior, Rust, CMake 3.25, Ninja y un compilador con C++23.
En Arch: `qt6-base rust cmake ninja gcc`.

```bash
cmake -S . -B build -G Ninja
cmake --build build
./build/tirion archivo.md
```

Para comprobar el proyecto completo: `./scripts/verificar.sh`.
