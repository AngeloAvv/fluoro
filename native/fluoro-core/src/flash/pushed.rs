//! Bounded write-back: a wrapper that pushes written data to the hardware every
//! [`PUSH_EVERY_BYTES`], and a progress counter that only counts what was pushed.
//!
//! On Linux (and macOS) a write to the Drive lands in the OS page cache and returns at once:
//! the progress would reach 100% while gigabytes still wait in memory, then the final sync
//! would sit at 0% for as long as the Drive needs to take them (about 11 MB/s on a cheap USB
//! stick, minutes for a Windows Image). Keeping the unwritten data below a fixed bound makes
//! the writes block at the Drive's real speed, so progress, speed and the estimated time follow
//! the Drive and the Finishing phase has next to nothing left to push.

use std::io::{self, Read, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use super::DriveTarget;

/// The most data written but not yet pushed to the Drive: 32 MiB, a few seconds of a slow USB
/// stick. Smaller makes the barrier (a flush of the Drive's own cache) a noticeable share of
/// the time; bigger lets the progress run ahead of the hardware for longer. The primitive is
/// [`DriveTarget::sync`]: `fdatasync` on Linux, which waits for the pages of the Drive to be
/// written and asks the Drive to flush its cache (`sync_file_range` would also wait but gives
/// no such guarantee, and Windows has no equivalent).
pub const PUSH_EVERY_BYTES: u64 = 32 * 1024 * 1024;

/// What a phase has accomplished (`mark`) and the part of it that reached the Drive (`pushed`).
/// The engine marks its progress after each write; the target copies the mark into `pushed`
/// when a push completes, so `pushed` is never ahead of the Drive.
#[derive(Clone, Default)]
pub(super) struct PushedProgress {
    marked: Arc<AtomicU64>,
    pushed: Arc<AtomicU64>,
}

impl PushedProgress {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// A new phase starts counting from zero.
    pub(super) fn reset(&self) {
        self.marked.store(0, Ordering::Relaxed);
        self.pushed.store(0, Ordering::Relaxed);
    }

    /// Records that `done` units of the phase were handed to the target, and returns how many
    /// of them are known to have reached the Drive.
    pub(super) fn mark(&self, done: u64) -> u64 {
        self.marked.store(done, Ordering::Relaxed);
        self.pushed()
    }

    pub(super) fn pushed(&self) -> u64 {
        self.pushed.load(Ordering::Relaxed)
    }
}

/// A [`DriveTarget`] that never holds more than `every` written bytes unpushed.
pub(super) struct PushingTarget {
    inner: Box<dyn DriveTarget>,
    every: u64,
    unpushed: u64,
    progress: PushedProgress,
}

impl PushingTarget {
    pub(super) fn new(inner: Box<dyn DriveTarget>, every: u64, progress: PushedProgress) -> Self {
        Self {
            inner,
            every: every.max(1),
            unpushed: 0,
            progress,
        }
    }
}

impl Read for PushingTarget {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl Seek for PushingTarget {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

impl Write for PushingTarget {
    /// Writes at most up to the bound, so that a push lands exactly on it.
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let room = (self.every - self.unpushed) as usize;
        let written = self.inner.write(&buf[..buf.len().min(room)])?;
        self.unpushed += written as u64;
        if self.unpushed >= self.every {
            self.sync()?;
        }
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl DriveTarget for PushingTarget {
    fn sync(&mut self) -> io::Result<()> {
        // The mark is read first: whatever is marked now was written before this push.
        let marked = self.progress.marked.load(Ordering::Relaxed);
        self.inner.sync()?;
        self.unpushed = 0;
        self.progress.pushed.store(marked, Ordering::Relaxed);
        Ok(())
    }

    fn discard_cache(&mut self) -> io::Result<()> {
        self.inner.discard_cache()
    }
}
