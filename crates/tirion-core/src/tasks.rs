//! Marcar y desmarcar tareas. Es lo único de Tirion que escribe en el documento.

use std::{
    error::Error,
    fmt,
    fs::OpenOptions,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

use crate::{
    document::{self, LoadError},
    render,
};

/// Motivo por el que no se pudo cambiar una tarea.
#[derive(Debug)]
pub enum ToggleError {
    /// No se pudo leer el documento.
    Load(LoadError),
    /// El archivo no es UTF-8 y las posiciones no serían fiables.
    NotUtf8,
    /// La tarea no existe en el documento.
    UnknownTask,
    /// El archivo cambió mientras se guardaba; no se escribió nada.
    Changed,
    /// No se pudo escribir en el archivo.
    Write(io::Error),
}

impl fmt::Display for ToggleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(error) => error.fmt(f),
            Self::NotUtf8 => {
                f.write_str("el archivo no es UTF-8 válido y no se puede modificar sin riesgo")
            }
            Self::UnknownTask => f.write_str("la tarea ya no está en el documento"),
            Self::Changed => f.write_str("el archivo acaba de cambiar; vuelve a intentarlo"),
            Self::Write(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                f.write_str("no hay permiso para modificar el archivo")
            }
            Self::Write(error) => write!(f, "no se pudo guardar la tarea: {error}"),
        }
    }
}

impl Error for ToggleError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Load(error) => Some(error),
            Self::Write(error) => Some(error),
            _ => None,
        }
    }
}

/// Cambia el estado de una tarea y devuelve el HTML actualizado.
///
/// `shown_html` es lo que ve el usuario. Si el archivo ha cambiado desde entonces,
/// `task` podría ser otra: no se escribe nada y se devuelve el HTML nuevo.
pub fn toggle(path: &Path, shown_html: &str, task: usize) -> Result<String, ToggleError> {
    let bytes = document::read_bytes(path).map_err(ToggleError::Load)?;
    let mut markdown = String::from_utf8(bytes).map_err(|_| ToggleError::NotUtf8)?;
    let rendered = render::render(&markdown);
    if rendered.html != shown_html {
        return Ok(rendered.html);
    }

    let start = *rendered.tasks.get(task).ok_or(ToggleError::UnknownTask)?;
    let old = markdown
        .get(start..start + 3)
        .filter(|marker| marker.starts_with('[') && marker.ends_with(']'))
        .ok_or(ToggleError::UnknownTask)?
        .to_owned();
    let new = if old.eq_ignore_ascii_case("[x]") {
        "[ ]"
    } else {
        "[x]"
    };

    replace_in_place(path, start, old.as_bytes(), new.as_bytes())?;
    markdown.replace_range(start..start + 3, new);
    Ok(render::render(&markdown).html)
}

/// Sustituye `old` por `new`, del mismo tamaño, sin reescribir el resto del
/// archivo. Así no se puede truncar y conserva permisos, enlaces y atributos.
fn replace_in_place(path: &Path, start: usize, old: &[u8], new: &[u8]) -> Result<(), ToggleError> {
    let offset = SeekFrom::Start(start as u64);
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(ToggleError::Write)?;

    let mut current = vec![0; old.len()];
    file.seek(offset).map_err(ToggleError::Write)?;
    file.read_exact(&mut current)
        .map_err(|_| ToggleError::Changed)?;
    if current != old {
        return Err(ToggleError::Changed);
    }
    file.seek(offset)
        .and_then(|_| file.write_all(new))
        .map_err(ToggleError::Write)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{load_html, testing::TempFile};
    use std::{fs, os::unix::fs::PermissionsExt};

    fn toggle_shown(file: &TempFile, task: usize) -> Result<String, ToggleError> {
        let shown = load_html(&file.0).unwrap();
        toggle(&file.0, &shown, task)
    }

    #[test]
    fn toggles_only_the_chosen_task() {
        let text = "ñandú\r\n\r\n- [ ] a\r\n- [X] b\r\n  1. [ ] c\r\n\r\n`- [ ]` fin";
        let file = TempFile::new("tareas.md", text.as_bytes());

        let html = toggle_shown(&file, 2).unwrap();
        assert_eq!(html, load_html(&file.0).unwrap());
        assert_eq!(
            fs::read_to_string(&file.0).unwrap(),
            text.replace("1. [ ] c", "1. [x] c")
        );

        toggle_shown(&file, 1).unwrap();
        toggle_shown(&file, 2).unwrap();
        assert_eq!(
            fs::read_to_string(&file.0).unwrap(),
            text.replace("[X] b", "[ ] b")
        );
    }

    #[test]
    fn does_not_write_if_the_file_changed() {
        let file = TempFile::new("cambio.md", b"- [ ] a");
        let shown = load_html(&file.0).unwrap();
        fs::write(&file.0, "- [ ] nueva\n- [ ] a").unwrap();

        let html = toggle(&file.0, &shown, 0).unwrap();
        assert!(html.contains("nueva"));
        assert_eq!(fs::read_to_string(&file.0).unwrap(), "- [ ] nueva\n- [ ] a");
    }

    #[test]
    fn rejects_invalid_utf8_and_unknown_tasks() {
        let invalid = TempFile::new("tarea-invalida.md", b"\xff\n\n- [ ] a");
        assert!(matches!(
            toggle_shown(&invalid, 0),
            Err(ToggleError::NotUtf8)
        ));
        assert_eq!(fs::read(&invalid.0).unwrap(), b"\xff\n\n- [ ] a");

        let file = TempFile::new("tarea-falta.md", b"- [ ] a");
        assert!(matches!(
            toggle_shown(&file, 1),
            Err(ToggleError::UnknownTask)
        ));
    }

    #[test]
    fn reports_read_only_files() {
        let file = TempFile::new("solo-lectura.md", b"- [ ] a");
        fs::set_permissions(&file.0, fs::Permissions::from_mode(0o444)).unwrap();
        // root puede escribir igualmente
        if OpenOptions::new().write(true).open(&file.0).is_err() {
            let error = toggle_shown(&file, 0).unwrap_err();
            assert_eq!(
                error.to_string(),
                "no hay permiso para modificar el archivo"
            );
        }
    }

    #[test]
    fn ignores_tasks_that_are_not_drawn() {
        let hidden = format!("{}- [ ] oculta\n\n- [ ] visible", "> ".repeat(40));
        let file = TempFile::new("tarea-oculta.md", hidden.as_bytes());
        toggle_shown(&file, 0).unwrap();
        assert!(
            fs::read_to_string(&file.0)
                .unwrap()
                .ends_with("[x] visible")
        );
    }
}
