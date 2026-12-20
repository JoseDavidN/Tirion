/* Interfaz C de la lógica en Rust. Debe coincidir con crates/tirion-ffi/src/lib.rs.
   Solo la incluye app/src/core.cpp. */
#pragma once

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum TirionStatus {
    TIRION_OK = 0,
    TIRION_ERROR = 1,
} TirionStatus;

/* Texto UTF-8 de Rust, sin '\0' final. Se libera con tirion_text_free. */
typedef struct TirionText {
    uint8_t *data;
    size_t len;
} TirionText;

/* Deja en out el HTML del documento o, si falla, el mensaje de error. En los dos
   casos hay que liberar out. path son los bytes de la ruta; no puede ser NULL. */
TirionStatus tirion_load_html(const uint8_t *path, size_t path_len, TirionText *out);

/* Marca o desmarca la tarea task-N del HTML y deja en out el HTML actualizado o el
   mensaje de error. Si el archivo ya no corresponde a shown_html, no lo modifica.
   Ningún puntero puede ser NULL. */
TirionStatus tirion_toggle_task(const uint8_t *path, size_t path_len,
                                const uint8_t *shown_html, size_t shown_html_len,
                                size_t task, TirionText *out);

void tirion_text_free(TirionText text);

/* Posición del título al que lleva un enlace #section, entre los títulos dados,
   separados por '\n'. SIZE_MAX si no está. Ningún puntero puede ser NULL. */
size_t tirion_find_section(const uint8_t *headings, size_t headings_len,
                           const uint8_t *section, size_t section_len);

/* Avisa cuando cambia en el disco algún archivo vigilado, sin decir cuál. El aviso
   llega desde otro hilo. El vigilante se usa desde un solo hilo. */
typedef struct TirionWatcher TirionWatcher;
typedef void (*TirionCallback)(void *context);

/* Devuelve NULL si el sistema no permite vigilar. */
TirionWatcher *tirion_watcher_new(TirionCallback callback, void *context);
TirionStatus tirion_watcher_add(TirionWatcher *watcher, const uint8_t *path, size_t path_len);
void tirion_watcher_remove(TirionWatcher *watcher, const uint8_t *path, size_t path_len);
/* Al volver no habrá más avisos. Admite NULL. */
void tirion_watcher_free(TirionWatcher *watcher);

#ifdef __cplusplus
}
#endif
