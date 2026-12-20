//! Aviso cuando cambia en el disco alguno de los documentos abiertos.

use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use notify::{
    Config, Event, EventHandler, EventKindMask, RecommendedWatcher, RecursiveMode, Watcher as _,
};

/// Un guardado produce varios eventos seguidos: se espera a que terminen.
const QUIET_TIME: Duration = Duration::from_millis(100);
/// Espera máxima si el archivo no deja de cambiar.
const MAX_WAIT: Duration = Duration::from_secs(1);

/// Archivos vigilados: la ruta que se pidió y las rutas reales que la afectan.
type Files = HashMap<PathBuf, Vec<PathBuf>>;

/// Vigila documentos y avisa, desde su propio hilo, cuando cambia alguno.
///
/// El aviso no dice cuál: quien lo recibe compara el contenido. Se vigila la
/// carpeta y no el archivo, porque muchos editores guardan reemplazándolo.
pub struct Watcher {
    /// `None` solo mientras se destruye.
    notifier: Option<RecommendedWatcher>,
    files: Arc<Mutex<Files>>,
    thread: Option<JoinHandle<()>>,
}

impl Watcher {
    /// Crea un vigilante sin archivos.
    ///
    /// # Errors
    ///
    /// Falla si el sistema no permite crear más vigilantes o hilos.
    pub fn new(on_change: impl Fn() + Send + 'static) -> Result<Self, notify::Error> {
        let files = Arc::new(Mutex::new(Files::new()));
        let (sender, changes) = mpsc::channel();

        let watched = Arc::clone(&files);
        let handler = move |event: notify::Result<Event>| {
            // Ante un error, como una cola de eventos llena, es mejor comprobar
            let relevant = event.map_or(true, |event| {
                event.need_rescan() || affects(&event, &lock(&watched))
            });
            if relevant {
                // Solo falla si el vigilante se está destruyendo
                let _ = sender.send(());
            }
        };
        let notifier = create_notifier(handler)?;
        let thread = thread::Builder::new()
            .name("tirion-watch".to_owned())
            .spawn(move || notify_changes(&changes, &on_change))
            .map_err(notify::Error::io)?;

        Ok(Self {
            notifier: Some(notifier),
            files,
            thread: Some(thread),
        })
    }

    /// Empieza a vigilar un archivo, aunque todavía no exista.
    ///
    /// # Errors
    ///
    /// Falla si su carpeta no existe o no se puede vigilar.
    pub fn add(&mut self, path: &Path) -> Result<(), notify::Error> {
        let targets = real_paths(path).map_err(notify::Error::io)?;
        let new_folders = {
            let files = lock(&self.files);
            unused_folders(&targets, &files)
        };
        if let Some(notifier) = &mut self.notifier {
            for folder in &new_folders {
                notifier.watch(folder, RecursiveMode::NonRecursive)?;
            }
        }
        lock(&self.files).insert(path.to_owned(), targets);
        Ok(())
    }

    /// Deja de vigilar un archivo.
    pub fn remove(&mut self, path: &Path) {
        let old_folders = {
            let mut files = lock(&self.files);
            let Some(targets) = files.remove(path) else {
                return;
            };
            unused_folders(&targets, &files)
        };
        if let Some(notifier) = &mut self.notifier {
            for folder in &old_folders {
                // Si la carpeta se borró, ya no estaba vigilada
                let _ = notifier.unwatch(folder);
            }
        }
    }
}

impl Drop for Watcher {
    /// Al volver, no habrá más avisos.
    fn drop(&mut self) {
        // Cierra el canal, y con él termina el hilo
        self.notifier = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn create_notifier(handler: impl EventHandler) -> Result<RecommendedWatcher, notify::Error> {
    // Sin los accesos: leer el documento produciría otro aviso, sin fin
    let config = Config::default().with_event_kinds(EventKindMask::CORE);
    RecommendedWatcher::new(handler, config)
}

/// Hilo de avisos: junta los eventos cercanos en uno solo.
fn notify_changes(changes: &Receiver<()>, on_change: &impl Fn()) {
    while changes.recv().is_ok() {
        let deadline = Instant::now() + MAX_WAIT;
        while Instant::now() < deadline {
            match changes.recv_timeout(QUIET_TIME) {
                Ok(()) => {}
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
        on_change();
    }
}

fn affects(event: &Event, files: &Files) -> bool {
    files
        .values()
        .flatten()
        .any(|file| event.paths.contains(file))
}

/// Rutas sin enlaces simbólicos: la del propio archivo en su carpeta y, si es un
/// enlace, también la de su destino.
fn real_paths(path: &Path) -> io::Result<Vec<PathBuf>> {
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let folder = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let mut paths = vec![fs::canonicalize(folder)?.join(name)];
    if let Ok(target) = fs::canonicalize(path)
        && target != paths[0]
    {
        paths.push(target);
    }
    Ok(paths)
}

/// Carpetas de `targets` que no usa ningún archivo de `files`.
fn unused_folders(targets: &[PathBuf], files: &Files) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = targets
        .iter()
        .filter_map(|target| target.parent())
        .filter(|folder| {
            !files
                .values()
                .flatten()
                .any(|file| file.parent() == Some(folder))
        })
        .map(Path::to_owned)
        .collect();
    folders.sort();
    folders.dedup();
    folders
}

/// Un pánico en otro hilo no deja el mapa a medias: se puede seguir usando.
fn lock(files: &Mutex<Files>) -> std::sync::MutexGuard<'_, Files> {
    files.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TempFolder;
    use std::os::unix::fs::symlink;

    /// Más que la espera de agrupación, con margen para un equipo cargado.
    const TIMEOUT: Duration = Duration::from_secs(5);
    const SILENCE: Duration = Duration::from_millis(400);

    fn watch(path: &Path) -> (Watcher, Receiver<()>) {
        let (sender, notices) = mpsc::channel();
        let mut watcher = Watcher::new(move || {
            let _ = sender.send(());
        })
        .unwrap();
        watcher.add(path).unwrap();
        (watcher, notices)
    }

    #[test]
    fn groups_quick_writes() {
        let folder = TempFolder::new("rapido");
        let file = folder.0.join("a.md");
        fs::write(&file, "0").unwrap();
        let (_watcher, notices) = watch(&file);

        for number in 0..20 {
            fs::write(&file, number.to_string()).unwrap();
        }
        notices.recv_timeout(TIMEOUT).unwrap();
        assert!(notices.recv_timeout(SILENCE).is_err());
    }

    #[test]
    fn survives_replacement_and_removal() {
        let folder = TempFolder::new("reemplazo");
        let file = folder.0.join("a.md");
        fs::write(&file, "a").unwrap();
        let (_watcher, notices) = watch(&file);

        // Como guardan Neovim y VS Code, dos veces seguidas
        for text in ["b", "c"] {
            let temporary = folder.0.join("a.md~");
            fs::write(&temporary, text).unwrap();
            fs::rename(&temporary, &file).unwrap();
            notices.recv_timeout(TIMEOUT).unwrap();
        }
        fs::remove_file(&file).unwrap();
        notices.recv_timeout(TIMEOUT).unwrap();
        fs::write(&file, "d").unwrap();
        notices.recv_timeout(TIMEOUT).unwrap();
    }

    #[test]
    fn ignores_reads_and_other_files() {
        let folder = TempFolder::new("ajenos");
        let file = folder.0.join("a.md");
        fs::write(&file, "a").unwrap();
        let (_watcher, notices) = watch(&file);

        fs::read(&file).unwrap();
        fs::write(folder.0.join("b.md"), "b").unwrap();
        assert!(notices.recv_timeout(SILENCE).is_err());
    }

    #[test]
    fn follows_symbolic_links() {
        let folder = TempFolder::new("enlace");
        let real = folder.0.join("real");
        fs::create_dir(&real).unwrap();
        fs::write(real.join("a.md"), "a").unwrap();
        let link = folder.0.join("enlace.md");
        symlink(real.join("a.md"), &link).unwrap();
        let (_watcher, notices) = watch(&link);

        fs::write(real.join("a.md"), "b").unwrap();
        notices.recv_timeout(TIMEOUT).unwrap();
    }

    #[test]
    fn keeps_folder_while_another_file_uses_it() {
        let folder = TempFolder::new("compartida");
        let (a, b) = (folder.0.join("a.md"), folder.0.join("b.md"));
        fs::write(&a, "a").unwrap();
        fs::write(&b, "b").unwrap();
        let (mut watcher, notices) = watch(&a);
        watcher.add(&b).unwrap();

        watcher.remove(&a);
        fs::write(&a, "c").unwrap();
        assert!(notices.recv_timeout(SILENCE).is_err());
        fs::write(&b, "c").unwrap();
        notices.recv_timeout(TIMEOUT).unwrap();

        watcher.remove(&b);
        watcher.add(&a).unwrap(); // la carpeta se puede volver a vigilar
        fs::write(&a, "d").unwrap();
        notices.recv_timeout(TIMEOUT).unwrap();
    }

    #[test]
    fn stops_when_dropped() {
        let folder = TempFolder::new("fin");
        let file = folder.0.join("a.md");
        fs::write(&file, "a").unwrap();
        let (watcher, notices) = watch(&file);
        drop(watcher);
        assert!(matches!(
            notices.try_recv(),
            Err(mpsc::TryRecvError::Disconnected)
        ));
    }
}
