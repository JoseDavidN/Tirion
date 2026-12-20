//! Interfaz C de `tirion-core`. Es el único lugar de Rust con código `unsafe`.
//!
//! Todo cambio aquí se refleja en `include/tirion.h`.

use std::{
    ffi::OsStr,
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

    // Un pánico no puede salir de Rust: se convierte en un error normal
    let result = catch_unwind(AssertUnwindSafe(|| tirion_core::load_html(path)));
    let (status, text) = match result {
        Ok(Ok(html)) => (TirionStatus::Ok, html),
        Ok(Err(error)) => (TirionStatus::Error, error.to_string()),
        Err(_) => (TirionStatus::Error, "error interno de Tirion".to_owned()),
    };

    // SAFETY: quien llama garantiza que se puede escribir en `out`
    unsafe { out.write(text.into()) };
    status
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
