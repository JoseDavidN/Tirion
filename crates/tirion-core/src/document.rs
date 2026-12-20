//! Lectura del archivo Markdown.

use std::{error::Error, fmt, fs, io, path::Path};

/// Motivo por el que no se pudo leer un documento.
#[derive(Debug)]
pub enum LoadError {
    /// La ruta no existe.
    NotFound,
    /// No hay permiso de lectura.
    PermissionDenied,
    /// Es una carpeta, una tubería u otra cosa que no es un archivo normal.
    NotAFile,
    /// Cualquier otro error del sistema.
    Io(io::Error),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => f.write_str("el archivo no existe"),
            Self::PermissionDenied => f.write_str("no hay permiso para leer el archivo"),
            Self::NotAFile => f.write_str("la ruta no es un archivo"),
            Self::Io(error) => write!(f, "no se pudo leer el archivo: {error}"),
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for LoadError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            io::ErrorKind::PermissionDenied => Self::PermissionDenied,
            _ => Self::Io(error),
        }
    }
}

/// Lee el archivo completo. Los bytes que no son UTF-8 se sustituyen por «�».
pub fn read(path: &Path) -> Result<String, LoadError> {
    // Abrir una tubería sin escritor bloquearía la ventana
    if !fs::metadata(path)?.is_file() {
        return Err(LoadError::NotAFile);
    }
    let bytes = fs::read(path)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Archivo temporal que se borra al terminar la prueba.
    struct TempFile(PathBuf);

    impl TempFile {
        fn new(name: &str, contents: &[u8]) -> Self {
            let path = std::env::temp_dir().join(format!("tirion-{}-{name}", std::process::id()));
            fs::write(&path, contents).unwrap();
            Self(path)
        }
    }

    impl Drop for TempFile {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.0);
        }
    }

    #[test]
    fn reads_utf8() {
        let file = TempFile::new("utf8.md", "# Atención, ñandú".as_bytes());
        assert_eq!(read(&file.0).unwrap(), "# Atención, ñandú");
    }

    #[test]
    fn reads_empty_file() {
        let file = TempFile::new("vacio.md", b"");
        assert_eq!(read(&file.0).unwrap(), "");
    }

    #[test]
    fn replaces_invalid_utf8() {
        let file = TempFile::new("invalido.md", b"a\xffb");
        assert_eq!(read(&file.0).unwrap(), "a\u{fffd}b");
    }

    #[test]
    fn missing_file_is_not_found() {
        let error = read(Path::new("/no/existe.md")).unwrap_err();
        assert!(matches!(error, LoadError::NotFound));
    }

    #[test]
    fn directory_is_not_a_file() {
        let error = read(&std::env::temp_dir()).unwrap_err();
        assert!(matches!(error, LoadError::NotAFile));
    }
}
