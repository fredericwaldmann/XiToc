use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    thread::{self, JoinHandle},
};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::workspace::{Source, Workspace};

const VERSION: u16 = 1;
const MAX_FILE_SIZE: u64 = 4 * 1024 * 1024;
pub const SIDEBAR_DEFAULT: f32 = 250.;
pub const SIDEBAR_MIN: f32 = 180.;
pub const SIDEBAR_MAX: f32 = 450.;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Preferences {
    pub sidebar: bool,
    pub sidebar_width: f32,
    pub dark: bool,
    pub folder: Option<PathBuf>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            sidebar: true,
            sidebar_width: SIDEBAR_DEFAULT,
            dark: true,
            folder: None,
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    version: u16,
    pub workspace: Workspace,
    pub preferences: Preferences,
}

impl Session {
    pub fn new(workspace: Workspace, preferences: Preferences) -> Self {
        Self {
            version: VERSION,
            workspace,
            preferences,
        }
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        let mut session: Self = serde_json::from_slice(bytes).ok()?;
        if session.version != VERSION || !session.workspace.valid() {
            return None;
        }
        let preferences = &mut session.preferences;
        preferences.sidebar_width = preferences.sidebar_width.clamp(SIDEBAR_MIN, SIDEBAR_MAX);
        if preferences
            .folder
            .as_ref()
            .is_some_and(|path| !path.is_dir())
        {
            preferences.folder = None;
        }
        let missing = session
            .workspace
            .views
            .keys()
            .copied()
            .filter(|&view| {
                matches!(&session.workspace.document(view).expect("validated document").source,
                Source::File(path) if !path.is_file())
            })
            .collect::<Vec<_>>();
        for view in missing {
            session.workspace.close(view);
        }
        Some(session)
    }
}

pub fn config_path() -> Option<PathBuf> {
    Some(
        ProjectDirs::from("", "", "XiToc")?
            .config_dir()
            .join("freya-workspace.json"),
    )
}

pub fn load(path: Option<&Path>) -> (Session, Option<String>) {
    let Some(path) = path else {
        return (
            initial(),
            Some("Workspace preferences directory unavailable".into()),
        );
    };
    match File::open(path) {
        Ok(file) => {
            let mut bytes = Vec::new();
            if file.take(MAX_FILE_SIZE + 1).read_to_end(&mut bytes).is_ok()
                && bytes.len() as u64 <= MAX_FILE_SIZE
                && let Some(session) = Session::decode(&bytes)
            {
                return (session, None);
            }
            (
                initial(),
                Some("Workspace layout could not be restored".into()),
            )
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (initial(), None),
        Err(error) => (
            initial(),
            Some(format!("Workspace layout unavailable — {error}")),
        ),
    }
}

fn initial() -> Session {
    let mut workspace = Workspace::default();
    workspace.open(Source::Demo(crate::explorer::DEMOS[0].into()));
    Session::new(workspace, Preferences::default())
}

fn save(path: &Path, session: &Session) -> io::Result<()> {
    let directory = path
        .parent()
        .ok_or_else(|| io::Error::other("missing configuration directory"))?;
    fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer(file.as_file_mut(), session)?;
    file.flush()?;
    file.as_file().sync_all()?;
    file.persist(path)?;
    Ok(())
}

// Keep at most one pending snapshot while the worker is writing. Dropping the
// writer wakes the worker and joins it after the last pending snapshot.
pub struct Writer {
    latest: std::sync::Arc<std::sync::Mutex<Option<Session>>>,
    send: Option<mpsc::SyncSender<()>>,
    worker: Option<JoinHandle<()>>,
}

impl Writer {
    pub fn new(path: Option<PathBuf>) -> Self {
        let latest = std::sync::Arc::new(std::sync::Mutex::new(None::<Session>));
        let (send, receive) = mpsc::sync_channel(1);
        let worker = path.map(|path| {
            let latest = latest.clone();
            thread::spawn(move || {
                while receive.recv().is_ok() {
                    let session = latest.lock().expect("workspace queue").take();
                    if let Some(session) = session
                        && let Err(error) = save(&path, &session)
                    {
                        eprintln!("Could not save the Freya workspace: {error}");
                    }
                }
            })
        });
        Self {
            latest,
            send: Some(send),
            worker,
        }
    }

    pub fn submit(&self, session: Session) {
        if self.worker.is_some() {
            *self.latest.lock().expect("workspace queue") = Some(session);
            if let Some(send) = &self.send {
                let _ = send.try_send(());
            }
        }
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        drop(self.send.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::{Edge, Node};

    #[test]
    fn restores_layout_and_recovers_from_corruption_and_missing_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("workspace.json");
        let mut session = initial();
        session.workspace.split_active(Edge::Right);
        let Some(Node::Split { id, .. }) = session.workspace.root else {
            panic!("expected split")
        };
        session.workspace.resize(id, 0.7);
        let view = session.workspace.active().unwrap();
        let camera = &mut session.workspace.views.get_mut(&view).unwrap().camera;
        camera.zoom = 4.;
        camera.pan = [84., -122.];
        session.preferences.sidebar = false;
        session.preferences.sidebar_width = 311.;
        session.preferences.dark = false;
        save(&path, &session).unwrap();
        let restored = load(Some(&path)).0;
        assert!(restored == session);

        let missing = session
            .workspace
            .open(Source::File(dir.path().join("missing.pdf")));
        save(&path, &session).unwrap();
        let restored = load(Some(&path)).0;
        assert!(!restored.workspace.views.contains_key(&missing));
        assert!(restored.workspace.valid());

        fs::write(&path, b"{broken").unwrap();
        assert!(load(Some(&path)).1.is_some());
        assert!(load(Some(&path)).0.workspace.valid());
    }
    #[test]
    fn writer_flushes_the_latest_snapshot_before_shutdown() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preferences.json");
        let writer = Writer::new(Some(path.clone()));
        let mut session = initial();
        for width in 200..300 {
            session.preferences.sidebar_width = width as f32;
            writer.submit(session.clone());
        }
        drop(writer);
        assert!(load(Some(&path)).0 == session);
    }
}
