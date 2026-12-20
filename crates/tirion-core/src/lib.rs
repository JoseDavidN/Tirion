//! Lógica de Tirion, sin Qt y sin código `unsafe`.

#![forbid(unsafe_code)]

mod document;
mod highlight;
mod html;
mod languages;
mod render;
mod sections;
mod tasks;
#[cfg(test)]
mod testing;
mod watch;

use std::path::Path;

pub use document::LoadError;
pub use sections::find as find_section;
pub use tasks::{ToggleError, toggle as toggle_task};
pub use watch::Watcher;

/// Lee el archivo y lo devuelve como texto enriquecido para la ventana.
///
/// # Errors
///
/// Devuelve [`LoadError`] si la ruta no es un archivo que se pueda leer.
pub fn load_html(path: &Path) -> Result<String, LoadError> {
    document::read(path).map(|markdown| render::render(&markdown).html)
}
