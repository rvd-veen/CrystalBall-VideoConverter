//! Copying to the root-level VIDEO folder of the device. Existing files are never overwritten.

use crate::convert::file_name;
use crate::i18n::Msg;
use crate::platform::{self, Drive};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Debug)]
pub struct Target {
    pub label: String,
    pub video_folder: PathBuf,
}

#[derive(Debug)]
pub enum Event {
    Status(Msg),
    Log(Msg),
    Progress(usize),
    Finished { ok: usize, failed: usize },
}

pub fn targets(drives: Vec<Drive>) -> Vec<Target> {
    drives.into_iter()
        .filter_map(|d| {
            let video_folder = d.root.join("VIDEO");
            video_folder.is_dir().then_some(Target { label: d.label, video_folder })
        })
        .collect()
}

pub fn mp4_files(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("mp4")))
        .collect();
    files.sort();
    files
}

/// Files whose name is not yet on the device (case-insensitive).
pub fn new_files(files: &[PathBuf], video_folder: &Path) -> Vec<PathBuf> {
    let existing: HashSet<String> = std::fs::read_dir(video_folder).into_iter().flatten().flatten()
        .map(|e| e.file_name().to_string_lossy().to_lowercase())
        .collect();
    files.iter().filter(|f| !existing.contains(&file_name(f).to_lowercase())).cloned().collect()
}

pub fn total_size(files: &[PathBuf]) -> u64 {
    files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).sum()
}

fn copy_one(source: &Path, folder: &Path, cancel: &AtomicBool) -> Result<(), Msg> {
    let name = file_name(source);
    let destination = folder.join(&name);
    let temporary = folder.join(format!(".{name}.copying"));
    let io = |e: std::io::Error| Msg::CopyError { name: name.clone(), error: Box::new(Msg::Raw(e.to_string())) };
    let fail = |m: Msg| Msg::CopyError { name: name.clone(), error: Box::new(m) };
    if !folder.is_dir() {
        return Err(fail(Msg::Disconnected));
    }
    if destination.exists() {
        return Err(fail(Msg::AlreadyExists));
    }
    if temporary.exists() {
        std::fs::remove_file(&temporary).map_err(io)?;
    }
    let result = (|| {
        let mut input = std::fs::File::open(source).map_err(io)?;
        let expected = input.metadata().map_err(io)?.len();
        let mut output = std::fs::File::create_new(&temporary).map_err(io)?;
        let mut buffer = vec![0u8; 1 << 20];
        loop {
            if cancel.load(Ordering::SeqCst) {
                return Err(fail(Msg::CopyCancelled));
            }
            let n = input.read(&mut buffer).map_err(io)?;
            if n == 0 {
                break;
            }
            output.write_all(&buffer[..n]).map_err(io)?;
        }
        output.sync_all().map_err(io)?;
        drop(output);
        if std::fs::metadata(&temporary).map_err(io)?.len() != expected {
            return Err(fail(Msg::SizeMismatch));
        }
        platform::move_no_replace(&temporary, &destination).map_err(io)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    result
}

/// Copies the files. Blocks; run it on a worker thread.
pub fn copy(files: &[PathBuf], folder: &Path, cancel: &AtomicBool, send: &dyn Fn(Event)) {
    let (mut ok, mut failed) = (0, 0);
    send(Event::Log(Msg::CopyingTo(folder.display().to_string())));
    for (i, file) in files.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        send(Event::Status(Msg::Copying { i: i + 1, n: files.len(), name: file_name(file) }));
        match copy_one(file, folder, cancel) {
            Ok(()) => {
                ok += 1;
                send(Event::Log(Msg::Copied(file_name(file))));
            }
            // Stopped by the user: not a failure.
            Err(_) if cancel.load(Ordering::SeqCst) => {
                send(Event::Log(Msg::CopyCancelled));
                break;
            }
            Err(message) => {
                failed += 1;
                send(Event::Log(message));
                if !folder.is_dir() {
                    send(Event::Log(Msg::CopyAborted));
                    break;
                }
            }
        }
        send(Event::Progress(i + 1));
    }
    send(Event::Finished { ok, failed });
}
