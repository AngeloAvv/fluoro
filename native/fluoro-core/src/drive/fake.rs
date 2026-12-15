use std::sync::{Arc, Mutex};

use super::{Drive, DriveEnumerator, DriveError, DriveWatch};

type Listener = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct Shared {
    drives: Vec<Drive>,
    listeners: Vec<(u64, Listener)>,
    next_id: u64,
}

/// An in-memory [`DriveEnumerator`]: tests plug and unplug Drives with [`set`](Self::set).
#[derive(Clone, Default)]
pub struct FakeDriveEnumerator {
    shared: Arc<Mutex<Shared>>,
}

impl FakeDriveEnumerator {
    pub fn new(drives: Vec<Drive>) -> Self {
        let fake = Self::default();
        fake.shared.lock().unwrap().drives = drives;
        fake
    }

    /// Replaces the connected Drives and notifies every watcher.
    pub fn set(&self, drives: Vec<Drive>) {
        let listeners: Vec<Listener> = {
            let mut shared = self.shared.lock().unwrap();
            shared.drives = drives;
            shared.listeners.iter().map(|(_, l)| l.clone()).collect()
        };
        for listener in listeners {
            listener();
        }
    }
}

struct Unwatch {
    shared: Arc<Mutex<Shared>>,
    id: u64,
}

impl Drop for Unwatch {
    fn drop(&mut self) {
        self.shared
            .lock()
            .unwrap()
            .listeners
            .retain(|(id, _)| *id != self.id);
    }
}

impl DriveEnumerator for FakeDriveEnumerator {
    fn list(&self) -> Result<Vec<Drive>, DriveError> {
        Ok(self.shared.lock().unwrap().drives.clone())
    }

    fn watch(&self, on_change: Box<dyn Fn() + Send + Sync>) -> Result<DriveWatch, DriveError> {
        let mut shared = self.shared.lock().unwrap();
        let id = shared.next_id;
        shared.next_id += 1;
        shared.listeners.push((id, Arc::from(on_change)));

        Ok(DriveWatch::new(Unwatch {
            shared: self.shared.clone(),
            id,
        }))
    }
}
