//! Small preview pictures of videos and photos, made by FFmpeg on one background thread.

use crate::{convert, platform};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};

/// Width and height of a preview in pixels.
pub const SIZE: usize = 256;

/// RGBA pixels of a square preview, or `None` when the file cannot be read.
pub fn make(ffmpeg: &Path, source: &Path) -> Option<Vec<u8>> {
    // A second into a video skips a black first frame; very short videos use the start.
    let starts: &[&str] = if convert::is_photo(source) { &["0"] } else { &["1", "0"] };
    starts.iter().find_map(|start| grab(ffmpeg, source, start))
}

fn grab(ffmpeg: &Path, source: &Path, start: &str) -> Option<Vec<u8>> {
    let mut command = Command::new(ffmpeg);
    command.args(["-hide_banner", "-loglevel", "error"]);
    let mut turn = "";
    if convert::is_photo(source) {
        turn = convert::turn_filter(source);
        command.args(["-noautorotate", "-f", "image2", "-pattern_type", "none"]);
    } else {
        command.args(["-ss", start]);
    }
    let filter = format!("sidedata=mode=delete,{turn}scale={SIZE}:{SIZE}:force_original_aspect_ratio=increase,crop={SIZE}:{SIZE}");
    command.arg("-i").arg(source)
        .args(["-frames:v", "1", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "rgba", "-"])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    platform::hide_console(&mut command);
    let child = command.spawn().ok()?;
    platform::kill_with_parent(&child);
    let pixels = child.wait_with_output().ok()?.stdout;
    (pixels.len() == SIZE * SIZE * 4).then_some(pixels)
}

/// PNG of the whole photo, upright and at most 1400 x 1000, to look at it large.
pub fn large(ffmpeg: &Path, source: &Path) -> Option<Vec<u8>> {
    let filter = format!("sidedata=mode=delete,{}scale='min(1400,iw)':'min(1000,ih)':force_original_aspect_ratio=decrease", convert::turn_filter(source));
    let mut command = Command::new(ffmpeg);
    command.args(["-hide_banner", "-loglevel", "error", "-noautorotate", "-f", "image2", "-pattern_type", "none", "-i"]).arg(source)
        .args(["-frames:v", "1", "-vf", &filter, "-f", "image2pipe", "-c:v", "png", "-"])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    platform::hide_console(&mut command);
    let child = command.spawn().ok()?;
    platform::kill_with_parent(&child);
    let png = child.wait_with_output().ok()?.stdout;
    (!png.is_empty()).then_some(png)
}

/// Makes previews one at a time; `wake` is called after each result.
pub struct Worker {
    requests: Sender<PathBuf>,
    pub results: Receiver<(PathBuf, Option<Vec<u8>>)>,
}

impl Worker {
    pub fn start(ffmpeg: PathBuf, wake: impl Fn() + Send + 'static) -> Self {
        let (requests, incoming) = channel::<PathBuf>();
        let (done, results) = channel();
        std::thread::spawn(move || {
            for path in incoming {
                let pixels = make(&ffmpeg, &path);
                if done.send((path, pixels)).is_err() {
                    break;
                }
                wake();
            }
        });
        Worker { requests, results }
    }

    pub fn request(&self, path: PathBuf) {
        let _ = self.requests.send(path);
    }
}
