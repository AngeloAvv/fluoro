//! The `Extract` Write Mode: partition table, FAT32, the Image's files, the install WIM split in
//! parts. Everything goes through the Drive's one writable descriptor; nothing is mounted.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, SeekFrom, Write};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::engine::{access_error, progress, Outcome};
use super::fat32::{DirId, Fat32, ROOT};
use super::partition::{write_partition_table, PartitionView};
use super::pushed::{PushedProgress, PushingTarget};
use super::EXTRACT_OVERHEAD_BYTES;
use super::{
    CancelToken, DriveAccess, DriveTarget, FlashError, FlashErrorKind, FlashEvent, FlashPhase,
    FlashPlan, FlashTuning, InstallImageAction, InstallImagePlan, PartitionScheme,
    SCRATCH_SLACK_BYTES,
};
use crate::customization::{
    AnswerFilePlacement, Customization, MEDIA_ANSWER_PATH, SETUP_IMAGE_ANSWER_PATH,
};
use crate::drive::{Drive, DriveEnumerator};
use crate::image::{Entry, ImageTree, InspectError};
use crate::scratch::{default_root, free_bytes, ScratchDir};
use crate::wim::{
    add_file, export_esd_to_wim_with_progress, split_wim, Images, WimEditError, WimError,
};

const CHUNK: usize = 1024 * 1024;
const PROGRESS_EVERY: Duration = Duration::from_millis(100);
/// Directories nested deeper than this are not followed.
const MAX_DEPTH: usize = 32;

type Volume<'a> = Rc<RefCell<Fat32<PartitionView<'a>>>>;

/// A file to put on the Drive.
struct FileToCopy {
    /// Directory names from the root, then the file name.
    path: Vec<String>,
    content: Content,
}

/// Where a file's bytes come from.
enum Content {
    /// The Image's own file.
    Image(Entry),
    /// A modified copy on the local disk, written instead of the Image's file (the customized
    /// boot image).
    Scratch(Replacement),
    /// A file that is not in the Image at all (the answer file on the media).
    Generated(Vec<u8>),
}

struct Replacement {
    path: std::path::PathBuf,
    size: u64,
}

impl FileToCopy {
    fn size(&self) -> u64 {
        match &self.content {
            Content::Image(entry) => entry.size,
            Content::Scratch(replacement) => replacement.size,
            Content::Generated(bytes) => bytes.len() as u64,
        }
    }
}

/// A WIM to split: from the Image, or from the scratch copy of a converted ESD.
trait ReadSeek: Read + std::io::Seek {}

impl<T: Read + std::io::Seek> ReadSeek for T {}

/// The boot image of a Windows installer, which receives the Customization.
const BOOT_WIM: [&str; 2] = ["sources", "boot.wim"];

fn same_path(a: &[String], b: &[String]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.eq_ignore_ascii_case(y))
}

fn is_boot_wim(path: &[String]) -> bool {
    path.len() == BOOT_WIM.len()
        && path
            .iter()
            .zip(BOOT_WIM)
            .all(|(a, b)| a.eq_ignore_ascii_case(b))
}

/// What the Image holds, listed before the Drive is touched.
struct Listing {
    files: Vec<FileToCopy>,
    /// Bytes of the files copied as they are.
    copy_bytes: u64,
}

/// Directories already listed in the volume, by path.
struct Directories(HashMap<Vec<String>, DirId>);

impl Directories {
    fn new() -> Self {
        Self(HashMap::from([(Vec::new(), ROOT)]))
    }

    fn ensure(&mut self, volume: &Volume, path: &[String]) -> io::Result<DirId> {
        if let Some(id) = self.0.get(path) {
            return Ok(*id);
        }
        let (name, parent_path) = path.split_last().expect("the root is always known");
        let parent = self.ensure(volume, parent_path)?;
        let id = volume.borrow_mut().create_dir(parent, name)?;
        self.0.insert(path.to_vec(), id);
        Ok(id)
    }
}

enum Customized {
    Cancelled,
    /// The directory holding the customized boot image (when there is one): keep it until the
    /// copy is done.
    Done(Option<ScratchDir>),
}

/// An oversized ESD turned into a WIM in the scratch directory.
struct Converted {
    /// Keeps the WIM alive until the split is done.
    _scratch: ScratchDir,
    wim: std::path::PathBuf,
    size: u64,
}

enum Conversion {
    Cancelled,
    Done(Converted),
}

pub(super) struct Extract<'a> {
    pub image_path: &'a std::path::Path,
    pub plan: &'a FlashPlan,
    pub drive: &'a Drive,
    pub enumerator: &'a dyn DriveEnumerator,
    pub access: &'a dyn DriveAccess,
    pub cancel: &'a CancelToken,
    pub tuning: &'a FlashTuning,
    pub customization: Customization,
}

fn image_unreadable(e: impl ToString) -> FlashError {
    FlashError::new(FlashErrorKind::ImageUnreadable, e.to_string())
}

impl Extract<'_> {
    /// A write that fails because the Drive was unplugged is reported as such.
    fn write_failed(&self, e: io::Error) -> FlashError {
        let still_connected = self
            .enumerator
            .list()
            .map(|drives| drives.iter().any(|d| d.id == self.drive.id))
            .unwrap_or(true);
        let kind = if still_connected {
            FlashErrorKind::WriteFailed
        } else {
            FlashErrorKind::DriveRemoved
        };

        FlashError::new(kind, e.to_string())
    }

    pub(super) fn run(&self, emit: &mut dyn FnMut(FlashEvent)) -> Result<Outcome, FlashError> {
        let tree = ImageTree::open(self.image_path)
            .map_err(image_unreadable)?
            .ok_or_else(|| FlashError::new(FlashErrorKind::Unsupported, "not a disk image"))?;
        let install = self.plan.install_image.as_ref();
        let mut listing = self.list(&tree, install).map_err(image_unreadable)?;
        if self.cancel.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }
        // Everything that needs the scratch directory happens before the Drive is touched: a
        // failure (or too little room) here leaves it as it was.
        self.check_scratch_space(&listing, install)?;
        // The scratch copy of the boot image must outlive the copy onto the Drive.
        let _scratch = match self.customization.placement() {
            None => None,
            Some(placement) => match self.customize(&tree, &mut listing, placement, emit)? {
                Customized::Cancelled => return Ok(Outcome::Cancelled),
                Customized::Done(scratch) => scratch,
            },
        };
        let converted = match install {
            Some(InstallImagePlan {
                path,
                size_bytes,
                action: InstallImageAction::ConvertEsd { .. },
            }) => match self.convert_esd(&tree, path, *size_bytes, emit)? {
                Conversion::Cancelled => return Ok(Outcome::Cancelled),
                Conversion::Done(converted) => {
                    // The WIM is bigger than the ESD the plan counted.
                    let needed = listing
                        .copy_bytes
                        .saturating_add(converted.size)
                        .saturating_add(EXTRACT_OVERHEAD_BYTES);
                    if needed > self.drive.size_bytes {
                        return Err(FlashError::new(
                            FlashErrorKind::DriveTooSmall,
                            "the converted Windows image does not fit on the Drive",
                        ));
                    }
                    Some(converted)
                }
            },
            _ => None,
        };

        self.access.unmount(self.drive).map_err(access_error)?;
        let pushed = PushedProgress::new();
        let mut target = PushingTarget::new(
            self.access.open(self.drive).map_err(access_error)?,
            self.tuning.push_every_bytes,
            pushed.clone(),
        );

        emit(FlashEvent::PhaseStarted(FlashPhase::Partitioning));
        let drive_bytes =
            drive_bytes(&mut target, self.drive.size_bytes).map_err(|e| self.write_failed(e))?;
        let scheme = self
            .plan
            .partitions
            .as_ref()
            .map_or(PartitionScheme::Mbr, |p| p.scheme);
        let partition = write_partition_table(&mut target, drive_bytes, scheme)
            .map_err(|e| self.write_failed(e))?;
        if self.cancel.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }

        emit(FlashEvent::PhaseStarted(FlashPhase::Formatting));
        let label = self
            .plan
            .partitions
            .as_ref()
            .and_then(|p| p.label.clone())
            .unwrap_or_else(|| "WINDOWS".to_string());
        let mut filesystem = Fat32::format(
            PartitionView::new(&mut target, partition),
            partition.sectors,
            partition.start_lba as u32,
            &label,
            volume_id(),
        )
        .map_err(|e| self.write_failed(e))?;
        if scheme == PartitionScheme::Mbr {
            // Only an MBR Drive boots on BIOS firmware, which needs the boot record.
            filesystem
                .install_bios_boot_record()
                .map_err(|e| self.write_failed(e))?;
        }
        let volume: Volume = Rc::new(RefCell::new(filesystem));
        if self.cancel.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }

        let mut directories = Directories::new();
        emit(FlashEvent::PhaseStarted(FlashPhase::Copying));
        if let Outcome::Cancelled =
            self.copy_files(&tree, &listing, (&volume, &pushed), &mut directories, emit)?
        {
            return Ok(Outcome::Cancelled);
        }
        let to_split = match (install, &converted) {
            (
                Some(InstallImagePlan {
                    path,
                    size_bytes,
                    action: InstallImageAction::SplitWim { part_bytes },
                }),
                _,
            ) => {
                let entry = tree
                    .find(path)
                    .map_err(image_unreadable)?
                    .ok_or_else(|| image_unreadable("the install image vanished"))?;
                let source = tree.open_file(&entry).map_err(image_unreadable)?;
                Some((
                    path,
                    *size_bytes,
                    *part_bytes,
                    Box::new(source) as Box<dyn ReadSeek + '_>,
                ))
            }
            (Some(InstallImagePlan { path, .. }), Some(converted)) => {
                let source = File::open(&converted.wim).map_err(image_unreadable)?;
                Some((
                    path,
                    converted.size,
                    self.tuning.wim_part_bytes,
                    Box::new(source) as Box<dyn ReadSeek + '_>,
                ))
            }
            _ => None,
        };
        if let Some((path, size_bytes, part_bytes, source)) = to_split {
            emit(FlashEvent::PhaseStarted(FlashPhase::Splitting));
            if let Outcome::Cancelled = self.split_install_wim(
                source,
                (&volume, &pushed),
                &mut directories,
                (path, size_bytes, part_bytes),
                emit,
            )? {
                return Ok(Outcome::Cancelled);
            }
        }

        emit(FlashEvent::PhaseStarted(FlashPhase::Finishing));
        let volume = Rc::try_unwrap(volume)
            .map_err(|_| FlashError::new(FlashErrorKind::Internal, "a file is still open"))?
            .into_inner();
        volume.finish().map_err(|e| self.write_failed(e))?;
        target.sync().map_err(|e| self.write_failed(e))?;
        drop(target);
        self.access.eject(self.drive).map_err(access_error)?;

        Ok(Outcome::Done)
    }

    /// Lists every file to copy, refusing early what FAT32 cannot hold.
    fn list(
        &self,
        tree: &ImageTree,
        install: Option<&InstallImagePlan>,
    ) -> Result<Listing, InspectError> {
        let mut files = Vec::new();
        let mut copy_bytes = 0;
        let split_path = install
            .filter(|i| {
                matches!(
                    i.action,
                    InstallImageAction::SplitWim { .. } | InstallImageAction::ConvertEsd { .. }
                )
            })
            .map(|i| i.path.to_ascii_lowercase());
        let mut stack = vec![(Vec::<String>::new(), tree.root()?)];
        while let Some((path, dir)) = stack.pop() {
            for entry in tree.read_dir(&dir)? {
                let mut child = path.clone();
                child.push(entry.name.clone());
                if entry.is_dir {
                    if child.len() < MAX_DEPTH {
                        stack.push((child, entry));
                    }
                    continue;
                }
                if split_path.as_deref() == Some(child.join("/").to_ascii_lowercase().as_str()) {
                    continue;
                }
                if entry.size > self.tuning.fat32_max_file_bytes {
                    return Err(InspectError::Unreadable(io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("{} is larger than FAT32 can hold", child.join("/")),
                    )));
                }
                copy_bytes += entry.size;
                files.push(FileToCopy {
                    path: child,
                    content: Content::Image(entry),
                });
            }
        }
        // A stable order keeps the Drive layout reproducible.
        files.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(Listing { files, copy_bytes })
    }

    fn copy_files(
        &self,
        tree: &ImageTree,
        listing: &Listing,
        (volume, pushed): (&Volume, &PushedProgress),
        directories: &mut Directories,
        emit: &mut dyn FnMut(FlashEvent),
    ) -> Result<Outcome, FlashError> {
        let started = Instant::now();
        let total = listing.copy_bytes;
        pushed.reset();
        let mut done = 0u64;
        let mut last_report: Option<Instant> = None;
        let mut buffer = vec![0u8; CHUNK];
        emit(progress(FlashPhase::Copying, 0, total, started));

        for file in &listing.files {
            let (name, dirs) = file.path.split_last().expect("a file has a name");
            let parent = directories
                .ensure(volume, dirs)
                .map_err(|e| self.write_failed(e))?;
            let size = file.size();
            let mut out =
                Fat32::create_file(volume, parent, name, size).map_err(|e| self.write_failed(e))?;
            let mut source: Box<dyn Read + '_> = match &file.content {
                Content::Image(entry) => Box::new(tree.open_file(entry).map_err(image_unreadable)?),
                Content::Scratch(replacement) => {
                    Box::new(File::open(&replacement.path).map_err(image_unreadable)?)
                }
                Content::Generated(bytes) => Box::new(bytes.as_slice()),
            };
            let mut left = size;
            while left > 0 {
                if self.cancel.is_cancelled() {
                    return Ok(Outcome::Cancelled);
                }
                let want = (buffer.len() as u64).min(left) as usize;
                let read = source.read(&mut buffer[..want]).map_err(image_unreadable)?;
                if read == 0 {
                    return Err(image_unreadable("the Image ended early"));
                }
                out.write_all(&buffer[..read])
                    .map_err(|e| self.write_failed(e))?;
                left -= read as u64;
                done += read as u64;
                // Only what the target already pushed to the Drive counts as done.
                let pushed_done = pushed.mark(done);
                if last_report.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) {
                    last_report = Some(Instant::now());
                    emit(progress(FlashPhase::Copying, pushed_done, total, started));
                }
            }
            out.flush().map_err(|e| self.write_failed(e))?;
        }
        // The phase is only complete once its last bytes reached the Drive too.
        pushed.mark(total);
        volume
            .borrow_mut()
            .push()
            .map_err(|e| self.write_failed(e))?;
        emit(progress(FlashPhase::Copying, total, total, started));

        Ok(Outcome::Done)
    }

    /// Puts the answer file where Setup reads it: in the Setup image of the Image's
    /// `sources/boot.wim` (a scratch copy then stands in for the original in `listing`), or
    /// on the media as a file of its own, leaving `boot.wim` untouched.
    fn customize(
        &self,
        tree: &ImageTree,
        listing: &mut Listing,
        placement: AnswerFilePlacement,
        emit: &mut dyn FnMut(FlashEvent),
    ) -> Result<Customized, FlashError> {
        let failed = |detail: String| FlashError::new(FlashErrorKind::CustomizationFailed, detail);
        self.customization
            .validate()
            .map_err(|e| failed(e.to_string()))?;
        emit(FlashEvent::PhaseStarted(FlashPhase::Customizing));
        let xml = self
            .customization
            .unattend_xml()
            .expect("a Customization that is not empty has an answer file");
        let started = Instant::now();
        if placement == AnswerFilePlacement::Media {
            let bytes = xml.into_bytes();
            let total = bytes.len() as u64;
            emit(progress(FlashPhase::Customizing, 0, total, started));
            let path: Vec<String> = MEDIA_ANSWER_PATH.iter().map(|s| (*s).to_owned()).collect();
            // A file the Image already has there gives way to ours.
            listing.files.retain(|f| !same_path(&f.path, &path));
            listing.copy_bytes = listing
                .files
                .iter()
                .map(|f| f.size())
                .sum::<u64>()
                .saturating_add(total);
            listing.files.push(FileToCopy {
                path,
                content: Content::Generated(bytes),
            });
            listing.files.sort_by(|a, b| a.path.cmp(&b.path));
            emit(progress(FlashPhase::Customizing, total, total, started));

            return Ok(Customized::Done(None));
        }

        let file = listing
            .files
            .iter_mut()
            .find(|f| is_boot_wim(&f.path))
            .ok_or_else(|| failed("the Image has no sources/boot.wim to customize".into()))?;
        let Content::Image(entry) = &file.content else {
            unreachable!("the boot image is still the Image's own file");
        };
        let entry = entry.clone();
        let scratch = ScratchDir::new_in(self.tuning.scratch_dir.as_deref(), "customize")
            .map_err(|e| failed(e.to_string()))?;
        let copy = scratch.path().join("boot.wim");
        let total = entry.size;
        emit(progress(FlashPhase::Customizing, 0, total, started));
        let copied = self.copy_out(
            tree,
            &entry,
            &copy,
            &mut |done| emit(progress(FlashPhase::Customizing, done, total, started)),
            &failed,
        )?;
        if !copied || self.cancel.is_cancelled() {
            return Ok(Customized::Cancelled);
        }
        add_file(
            &copy,
            Images::Setup,
            SETUP_IMAGE_ANSWER_PATH,
            xml.as_bytes(),
        )
        .map_err(|e| failed(e.to_string()))?;
        let size = std::fs::metadata(&copy)
            .map_err(|e| failed(e.to_string()))?
            .len();
        if size > self.tuning.fat32_max_file_bytes {
            return Err(FlashError::new(
                FlashErrorKind::Unsupported,
                "the customized boot image is larger than FAT32 can hold",
            ));
        }
        listing.copy_bytes = listing.copy_bytes - total + size;
        file.content = Content::Scratch(Replacement { path: copy, size });
        emit(progress(FlashPhase::Customizing, total, total, started));

        Ok(Customized::Done(Some(scratch)))
    }

    /// Copies the Image's file `entry` to `dest` on the local disk, reporting the bytes copied
    /// and polling for a cancel between chunks. `false` means it was cancelled.
    fn copy_out(
        &self,
        tree: &ImageTree,
        entry: &Entry,
        dest: &std::path::Path,
        report: &mut dyn FnMut(u64),
        failed: &dyn Fn(String) -> FlashError,
    ) -> Result<bool, FlashError> {
        let mut source = tree.open_file(entry).map_err(image_unreadable)?;
        let mut out = File::create(dest).map_err(|e| failed(e.to_string()))?;
        let mut buffer = vec![0u8; CHUNK];
        let mut done = 0u64;
        let mut last_report: Option<Instant> = None;
        while done < entry.size {
            if self.cancel.is_cancelled() {
                return Ok(false);
            }
            let want = (buffer.len() as u64).min(entry.size - done) as usize;
            let read = source.read(&mut buffer[..want]).map_err(image_unreadable)?;
            if read == 0 {
                return Err(image_unreadable("the Image ended early"));
            }
            out.write_all(&buffer[..read])
                .map_err(|e| failed(e.to_string()))?;
            done += read as u64;
            if last_report.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) {
                last_report = Some(Instant::now());
                report(done);
            }
        }
        out.flush().map_err(|e| failed(e.to_string()))?;

        Ok(true)
    }

    /// Fails with `NotEnoughTemporarySpace` when the scratch directory cannot hold what the
    /// Flash is going to put there: the converted ESD and the customized boot image.
    fn check_scratch_space(
        &self,
        listing: &Listing,
        install: Option<&InstallImagePlan>,
    ) -> Result<(), FlashError> {
        let convert = match install {
            Some(InstallImagePlan {
                action: InstallImageAction::ConvertEsd { scratch_bytes },
                ..
            }) => *scratch_bytes,
            _ => 0,
        };
        // Only an answer file that goes into the boot image needs a scratch copy of it.
        let boot = if self.customization.placement() == Some(AnswerFilePlacement::SetupImage) {
            listing
                .files
                .iter()
                .find(|f| is_boot_wim(&f.path))
                .map_or(0, |f| f.size())
        } else {
            0
        };
        let required = match (convert, boot) {
            (0, 0) => return Ok(()),
            (0, boot) => boot + SCRATCH_SLACK_BYTES,
            (convert, boot) => convert + boot,
        };
        let root = self.tuning.scratch_dir.clone().unwrap_or_else(default_root);
        let free = match self.tuning.scratch_free_bytes {
            Some(free) => free,
            // A disk whose free space cannot be read is not a reason to refuse: the copy that
            // follows fails on its own if it really is full.
            None => free_bytes(&root).unwrap_or(u64::MAX),
        };
        if free < required {
            return Err(FlashError::new(
                FlashErrorKind::NotEnoughTemporarySpace,
                format!(
                    "{} needs {required} bytes of free space, {free} are left",
                    root.display()
                ),
            ));
        }

        Ok(())
    }

    /// Turns the Image's oversized `install.esd` into a WIM in the scratch directory: copies
    /// the ESD out of the Image (wimlib reads a file), then recompresses it. Progress counts
    /// the copy as the first half and the conversion as the second.
    fn convert_esd(
        &self,
        tree: &ImageTree,
        path: &str,
        size_bytes: u64,
        emit: &mut dyn FnMut(FlashEvent),
    ) -> Result<Conversion, FlashError> {
        let failed = |detail: String| FlashError::new(FlashErrorKind::ConversionFailed, detail);
        emit(FlashEvent::PhaseStarted(FlashPhase::Converting));
        let entry = tree
            .find(path)
            .map_err(image_unreadable)?
            .ok_or_else(|| image_unreadable("the install image vanished"))?;
        let scratch = ScratchDir::new_in(self.tuning.scratch_dir.as_deref(), "convert")
            .map_err(|e| failed(e.to_string()))?;
        let esd = scratch.path().join("install.esd");
        let wim = scratch.path().join("install.wim");
        let started = Instant::now();
        let total = size_bytes.saturating_mul(2);
        emit(progress(FlashPhase::Converting, 0, total, started));

        let copied = self.copy_out(
            tree,
            &entry,
            &esd,
            &mut |done| emit(progress(FlashPhase::Converting, done, total, started)),
            &failed,
        )?;
        if !copied {
            return Ok(Conversion::Cancelled);
        }
        let mut last_report: Option<Instant> = None;
        let result = export_esd_to_wim_with_progress(&esd, &wim, &mut |done, of| {
            if self.cancel.is_cancelled() {
                return false;
            }
            if of > 0 && last_report.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) {
                last_report = Some(Instant::now());
                let second_half = (u128::from(done) * u128::from(size_bytes) / u128::from(of))
                    .min(u128::from(size_bytes)) as u64;
                emit(progress(
                    FlashPhase::Converting,
                    size_bytes + second_half,
                    total,
                    started,
                ));
            }
            true
        });
        match result {
            Ok(()) => {}
            Err(WimEditError::Cancelled) => return Ok(Conversion::Cancelled),
            Err(e) => return Err(failed(e.to_string())),
        }
        // The copy of the ESD is not needed any more: free its room for the split.
        let _ = std::fs::remove_file(&esd);
        let size = std::fs::metadata(&wim)
            .map_err(|e| failed(e.to_string()))?
            .len();
        emit(progress(FlashPhase::Converting, total, total, started));

        Ok(Conversion::Done(Converted {
            _scratch: scratch,
            wim,
            size,
        }))
    }

    /// Splits the install WIM read from `source` (`size_bytes` long) into `.swm` parts next to
    /// where the Image keeps `path`.
    fn split_install_wim(
        &self,
        mut source: Box<dyn ReadSeek + '_>,
        (volume, pushed): (&Volume, &PushedProgress),
        directories: &mut Directories,
        (path, size_bytes, part_bytes): (&str, u64, u64),
        emit: &mut dyn FnMut(FlashEvent),
    ) -> Result<Outcome, FlashError> {
        // The parts sit next to the original, as `install.swm`, `install2.swm`…
        let dirs: Vec<String> = path
            .rsplit_once('/')
            .map(|(d, _)| d.split('/').map(str::to_string).collect())
            .unwrap_or_default();
        let parent = directories
            .ensure(volume, &dirs)
            .map_err(|e| self.write_failed(e))?;

        let started = Instant::now();
        pushed.reset();
        let mut last_report: Option<Instant> = None;
        let mut reported = size_bytes;
        emit(progress(FlashPhase::Splitting, 0, size_bytes, started));
        let result = split_wim(
            &mut source,
            part_bytes,
            &mut |number, _, bytes| {
                let name = if number == 1 {
                    "install.swm".to_string()
                } else {
                    format!("install{number}.swm")
                };
                Fat32::create_file(volume, parent, &name, bytes)
            },
            &mut |done, total| {
                reported = total;
                let pushed_done = pushed.mark(done);
                if last_report.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) {
                    last_report = Some(Instant::now());
                    emit(progress(FlashPhase::Splitting, pushed_done, total, started));
                }
            },
            &|| self.cancel.is_cancelled(),
        );
        match result {
            Ok(_) => {
                pushed.mark(reported);
                volume
                    .borrow_mut()
                    .push()
                    .map_err(|e| self.write_failed(e))?;
                emit(progress(FlashPhase::Splitting, reported, reported, started));
                Ok(Outcome::Done)
            }
            Err(WimError::Cancelled) => Ok(Outcome::Cancelled),
            Err(WimError::Io(e)) => Err(self.write_failed(e)),
            Err(e @ (WimError::NotAWim | WimError::Unsupported(_) | WimError::BlobTooLarge)) => {
                Err(FlashError::new(FlashErrorKind::Unsupported, e.to_string()))
            }
        }
    }
}

/// The real size of the Drive: what seeking to its end says, or what the OS reported.
fn drive_bytes(target: &mut dyn DriveTarget, reported: u64) -> io::Result<u64> {
    let end = target.seek(SeekFrom::End(0))?;
    Ok(if end > 0 { end } else { reported })
}

fn volume_id() -> u32 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(7);
    (now as u32).rotate_left(7) ^ ((now >> 24) as u32)
}
