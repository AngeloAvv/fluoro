//! Change notification for OSes whose hotplug events are not worth the API surface: look at
//! the Drive list at an interval and report when it differs.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::Duration;

use super::{Drive, DriveError, DriveWatch};

#[cfg_attr(not(windows), allow(dead_code))] // only Windows polls; unit-tested everywhere
struct Poller {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Poller {
    fn drop(&mut self) {
        // Dropping the sender wakes the thread up and ends it.
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Calls `on_change` whenever `list` returns something different from last time (an error
/// counts as a value), until the returned [`DriveWatch`] is dropped.
#[cfg_attr(not(windows), allow(dead_code))] // only Windows polls; unit-tested everywhere
pub(crate) fn watch_by_polling(
    interval: Duration,
    list: impl Fn() -> Result<Vec<Drive>, DriveError> + Send + 'static,
    on_change: Box<dyn Fn() + Send + Sync>,
) -> DriveWatch {
    let (stop, stopped) = mpsc::channel::<()>();
    let thread = std::thread::spawn(move || {
        let mut last = list().ok();
        while let Err(RecvTimeoutError::Timeout) = stopped.recv_timeout(interval) {
            let now = list().ok();
            if now != last {
                last = now;
                on_change();
            }
        }
    });

    DriveWatch::new(Poller {
        stop: Some(stop),
        thread: Some(thread),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Instant;

    fn stick(id: &str) -> Drive {
        Drive {
            id: id.into(),
            name: id.into(),
            size_bytes: 1,
            device_path: id.into(),
            removable: true,
            usb: true,
            system: false,
        }
    }

    fn wait_for(condition: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !condition() {
            assert!(Instant::now() < deadline, "timed out");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn plugging_and_unplugging_is_reported_once_each_and_stopping_is_final() {
        let drives = Arc::new(Mutex::new(vec![stick("a")]));
        let changes = Arc::new(AtomicUsize::new(0));
        let (source, counter) = (drives.clone(), changes.clone());
        let watch = watch_by_polling(
            Duration::from_millis(5),
            move || Ok(source.lock().unwrap().clone()),
            Box::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
        );

        std::thread::sleep(Duration::from_millis(40));
        assert_eq!(changes.load(Ordering::SeqCst), 0);
        drives.lock().unwrap().push(stick("b"));
        wait_for(|| changes.load(Ordering::SeqCst) == 1);
        drives.lock().unwrap().clear();
        wait_for(|| changes.load(Ordering::SeqCst) == 2);
        drop(watch);
        drives.lock().unwrap().push(stick("c"));
        std::thread::sleep(Duration::from_millis(40));

        assert_eq!(changes.load(Ordering::SeqCst), 2);
    }
}
