//! Interfaz C de `tirion-core`. Es el único lugar de Rust con código `unsafe`.
//!
//! Todo cambio aquí se refleja en `include/tirion.h`.

use std::{
    ffi::{OsStr, c_void},
    fmt::Display,
    os::unix::ffi::OsStrExt,
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    ptr, slice,
};

/// Resultado de una operación.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TirionStatus {
    /// Salió bien.
    Ok = 0,
    /// Falló; el texto devuelto explica el motivo.
    Error = 1,
}

/// Texto UTF-8 reservado por Rust. Se libera con [`tirion_text_free`].
#[repr(C)]
#[derive(Debug)]
pub struct TirionText {
    data: *mut u8,
    len: usize,
}

impl From<String> for TirionText {
    fn from(text: String) -> Self {
        let bytes = Box::into_raw(text.into_bytes().into_boxed_slice());
        Self {
            data: bytes.cast(),
            len: bytes.len(),
        }
    }
}

/// Lee un documento y deja en `out` su HTML o, si falla, el mensaje de error.
///
/// # Safety
///
/// `path` apunta a `path_len` bytes legibles y `out` a un [`TirionText`] en el
/// que se puede escribir. El valor anterior de `out` no se libera.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tirion_load_html(
    path: *const u8,
    path_len: usize,
    out: *mut TirionText,
) -> TirionStatus {
    // SAFETY: quien llama garantiza que `path` tiene `path_len` bytes legibles
    let bytes = unsafe { slice::from_raw_parts(path, path_len) };
    let path = Path::new(OsStr::from_bytes(bytes));
    let (status, text) = run(|| tirion_core::load_html(path));

    // SAFETY: quien llama garantiza que se puede escribir en `out`
    unsafe { out.write(text) };
    status
}

/// Cambia el estado de una tarea y deja en `out` el HTML actualizado o el mensaje
/// de error. Si el archivo ya no corresponde a `shown_html`, no escribe en él.
///
/// # Safety
///
/// `path` y `shown_html` apuntan a tantos bytes legibles como indica su longitud,
/// y `out` a un [`TirionText`] en el que se puede escribir.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tirion_toggle_task(
    path: *const u8,
    path_len: usize,
    shown_html: *const u8,
    shown_html_len: usize,
    task: usize,
    out: *mut TirionText,
) -> TirionStatus {
    // SAFETY: quien llama garantiza las dos longitudes
    let (path, shown_html) = unsafe {
        (
            slice::from_raw_parts(path, path_len),
            slice::from_raw_parts(shown_html, shown_html_len),
        )
    };
    let path = Path::new(OsStr::from_bytes(path));
    let shown_html = String::from_utf8_lossy(shown_html);
    let (status, text) = run(|| tirion_core::toggle_task(path, &shown_html, task));

    // SAFETY: quien llama garantiza que se puede escribir en `out`
    unsafe { out.write(text) };
    status
}

/// Busca el título al que lleva un enlace `#section`. `headings` son los títulos
/// del documento separados por saltos de línea. Devuelve su posición entre ellos,
/// o `usize::MAX` si no está.
///
/// # Safety
///
/// `headings` y `section` apuntan a tantos bytes legibles como indica su longitud.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tirion_find_section(
    headings: *const u8,
    headings_len: usize,
    section: *const u8,
    section_len: usize,
) -> usize {
    // SAFETY: quien llama garantiza las dos longitudes
    let (headings, section) = unsafe {
        (
            slice::from_raw_parts(headings, headings_len),
            slice::from_raw_parts(section, section_len),
        )
    };
    let headings = String::from_utf8_lossy(headings);
    let section = String::from_utf8_lossy(section);
    catch_unwind(|| tirion_core::find_section(headings.split('\n'), &section))
        .ok()
        .flatten()
        .unwrap_or(usize::MAX)
}

/// Vigilante de archivos. Se usa desde un solo hilo.
pub struct TirionWatcher(tirion_core::Watcher);

/// Función a la que se avisa, con el contexto que se dio al crear el vigilante.
pub type TirionCallback = unsafe extern "C" fn(context: *mut c_void);

struct Notice {
    callback: TirionCallback,
    context: *mut c_void,
}

// SAFETY: `tirion_watcher_new` exige que se pueda avisar desde otro hilo
unsafe impl Send for Notice {}

impl Notice {
    fn send(&self) {
        // SAFETY: `context` es válido hasta `tirion_watcher_free`, que espera a
        // que termine el hilo de avisos
        unsafe { (self.callback)(self.context) };
    }
}

/// Crea un vigilante o devuelve NULL si el sistema no lo permite.
///
/// # Safety
///
/// `callback` se llama con `context` desde otro hilo, así que los dos deben
/// admitirlo y seguir siendo válidos hasta [`tirion_watcher_free`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tirion_watcher_new(
    callback: TirionCallback,
    context: *mut c_void,
) -> *mut TirionWatcher {
    let notice = Notice { callback, context };
    let watcher = catch_unwind(AssertUnwindSafe(|| {
        tirion_core::Watcher::new(move || notice.send())
    }));
    match watcher {
        Ok(Ok(watcher)) => Box::into_raw(Box::new(TirionWatcher(watcher))),
        _ => ptr::null_mut(),
    }
}

/// Empieza a vigilar un archivo. Si falla, devuelve [`TirionStatus::Error`].
///
/// # Safety
///
/// `watcher` viene de [`tirion_watcher_new`] y `path` apunta a `path_len` bytes
/// legibles.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tirion_watcher_add(
    watcher: *mut TirionWatcher,
    path: *const u8,
    path_len: usize,
) -> TirionStatus {
    // SAFETY: quien llama garantiza los dos punteros y que nadie más usa `watcher`
    let (watcher, path) = unsafe { (&mut *watcher, slice::from_raw_parts(path, path_len)) };
    let path = Path::new(OsStr::from_bytes(path));
    match catch_unwind(AssertUnwindSafe(|| watcher.0.add(path))) {
        Ok(Ok(())) => TirionStatus::Ok,
        _ => TirionStatus::Error,
    }
}

/// Deja de vigilar un archivo.
///
/// # Safety
///
/// Igual que en [`tirion_watcher_add`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tirion_watcher_remove(
    watcher: *mut TirionWatcher,
    path: *const u8,
    path_len: usize,
) {
    // SAFETY: quien llama garantiza los dos punteros y que nadie más usa `watcher`
    let (watcher, path) = unsafe { (&mut *watcher, slice::from_raw_parts(path, path_len)) };
    let path = Path::new(OsStr::from_bytes(path));
    // Si falla, como mucho llegarán avisos de más
    let _ = catch_unwind(AssertUnwindSafe(|| watcher.0.remove(path)));
}

/// Destruye el vigilante. Al volver, no habrá más avisos.
///
/// # Safety
///
/// `watcher` viene de [`tirion_watcher_new`] y no se ha destruido antes. Puede ser
/// NULL. No se puede llamar desde el propio aviso.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tirion_watcher_free(watcher: *mut TirionWatcher) {
    if watcher.is_null() {
        return;
    }
    // SAFETY: el puntero salió de `Box::into_raw` en `tirion_watcher_new`
    let watcher = unsafe { Box::from_raw(watcher) };
    let _ = catch_unwind(AssertUnwindSafe(|| drop(watcher)));
}

/// Ejecuta una operación de la lógica. Un pánico no puede salir de Rust: se
/// convierte en un error normal.
fn run<E: Display>(operation: impl FnOnce() -> Result<String, E>) -> (TirionStatus, TirionText) {
    let (status, text) = match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(Ok(html)) => (TirionStatus::Ok, html),
        Ok(Err(error)) => (TirionStatus::Error, error.to_string()),
        Err(_) => (TirionStatus::Error, "error interno de Tirion".to_owned()),
    };
    (status, text.into())
}

/// Libera un texto devuelto por Tirion.
///
/// # Safety
///
/// `text` viene de esta biblioteca y no se ha liberado antes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tirion_text_free(text: TirionText) {
    if text.data.is_null() {
        return;
    }
    // SAFETY: `data` y `len` salieron de `Box::into_raw` en `TirionText::from`
    drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(text.data, text.len)) });
}
