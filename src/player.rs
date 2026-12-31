//! A small player inside the window. FFmpeg decodes, the picture is shown by the app and the
//! sound goes to Windows (waveOut). Nothing is written to disk.

use crate::{convert, platform};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const FPS: f64 = 30.0;
/// The picture fits in a square of this many pixels.
pub const BOX: u32 = 640;

const WAIT: u8 = 0;
const PLAY: u8 = 1;
const PAUSE: u8 = 2;
const STOP: u8 = 3;

/// What to play and how it should look.
#[derive(Clone, Debug)]
pub struct Request {
    pub ffmpeg: PathBuf,
    pub source: PathBuf,
    /// Turning, mirroring, straightening and brightness; speed and sound show in the sample.
    pub edit: convert::Edit,
    pub fill: bool,
    /// Width and height of the video that will be made; sets the shape of the picture.
    pub shape: (u32, u32),
    pub from: f64,
    pub until: Option<f64>,
    pub playing: bool,
}

impl Request {
    /// Width and height of the decoded picture: the shape of the result inside the box.
    pub fn size(&self) -> (u32, u32) {
        let (w, h) = (f64::from(self.shape.0.max(1)), f64::from(self.shape.1.max(1)));
        let scale = f64::from(BOX) / w.max(h);
        let even = |v: f64| ((v * scale / 2.0).round() as u32 * 2).max(2);
        (even(w), even(h))
    }

    fn input(&self) -> Command {
        let mut command = Command::new(&self.ffmpeg);
        command.args(["-hide_banner", "-loglevel", "error"]);
        if convert::is_photo(&self.source) {
            command.args(["-noautorotate", "-f", "image2", "-pattern_type", "none"]);
        } else if self.from > 0.0 {
            command.args(["-ss", &format!("{:.3}", self.from)]);
        }
        command.arg("-i").arg(&self.source);
        if let Some(until) = self.until {
            command.args(["-t", &format!("{:.3}", (until - self.from).max(0.0))]);
        }
        command
    }

    fn video(&self) -> Command {
        let (width, height) = self.size();
        let output = convert::Output { width, height, quality: convert::Quality::Normal };
        let mut filter = convert::video_filter(self.fill, &output).replacen("scale=", &format!("{}scale=", convert::picture_filter(&self.edit)), 1);
        let mut command = self.input();
        if convert::is_photo(&self.source) {
            filter = format!("sidedata=mode=delete,{}{filter}", convert::turn_filter(&self.source));
            command.args(["-frames:v", "1"]);
        }
        command.args(["-an", "-vf", &filter, "-f", "rawvideo", "-pix_fmt", "rgba", "-"]);
        command
    }

    fn audio(&self) -> Command {
        let mut command = self.input();
        command.args(["-vn", "-f", "s16le", "-ar", "44100", "-ac", "2", "-"]);
        command
    }
}

fn start(mut command: Command) -> Option<(Child, ChildStdout)> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    platform::hide_console(&mut command);
    let mut child = command.spawn().ok()?;
    platform::kill_with_parent(&child);
    let out = child.stdout.take()?;
    Some((child, out))
}

pub struct Player {
    pub request: Request,
    frames: Option<Receiver<Vec<u8>>>,
    children: Vec<Child>,
    sound: Arc<AtomicU8>,
    /// Seconds played before the last pause.
    played: f64,
    since: Option<Instant>,
    playing: bool,
    shown: u64,
    ended: bool,
}

impl Player {
    /// `wake` is called when the first picture is there.
    pub fn open(request: Request, wake: impl Fn() + Send + 'static) -> Option<Player> {
        let sound = Arc::new(AtomicU8::new(WAIT));
        let mut children = Vec::new();
        let photo = convert::is_photo(&request.source);
        let frames = if convert::is_music(&request.source) {
            None
        } else {
            let (child, mut out) = start(request.video())?;
            children.push(child);
            let (w, h) = request.size();
            let (send, frames) = sync_channel(6);
            std::thread::spawn(move || {
                let mut first = true;
                loop {
                    let mut frame = vec![0; (w * h * 4) as usize];
                    if out.read_exact(&mut frame).is_err() || send.send(frame).is_err() {
                        break;
                    }
                    if std::mem::take(&mut first) {
                        wake();
                    }
                }
                wake();
            });
            Some(frames)
        };
        if !photo {
            if let Some((child, out)) = start(request.audio()) {
                children.push(child);
                let state = sound.clone();
                std::thread::spawn(move || audio::play(out, &state));
            }
        }
        let playing = request.playing && !photo;
        Some(Player { request, frames, children, sound, played: 0.0, since: None, playing, shown: 0, ended: false })
    }

    /// Seconds into the source.
    pub fn position(&self) -> f64 {
        self.request.from + self.played + self.since.map_or(0.0, |s| s.elapsed().as_secs_f64())
    }

    pub fn is_playing(&self) -> bool {
        self.playing && !self.ended
    }

    pub fn ended(&self) -> bool {
        self.ended
    }

    pub fn pause(&mut self, pause: bool) {
        self.playing = !pause && !convert::is_photo(&self.request.source);
        if pause {
            self.played += self.since.take().map_or(0.0, |s| s.elapsed().as_secs_f64());
            self.sound.store(PAUSE, Ordering::SeqCst);
        }
    }

    fn run_clock(&mut self) {
        if self.playing && self.since.is_none() && !self.ended {
            self.since = Some(Instant::now());
            self.sound.store(PLAY, Ordering::SeqCst);
        }
    }

    /// The picture that is due now, when it differs from the one before.
    pub fn frame(&mut self) -> Option<Vec<u8>> {
        let Some(frames) = &self.frames else {
            // Music only: the clock runs by itself.
            self.run_clock();
            if self.request.until.is_some_and(|u| self.position() >= u) {
                self.finish();
            }
            return None;
        };
        let mut latest = None;
        // Always one picture, also while paused; then as many as the clock asks for.
        loop {
            let due = 1 + ((self.position() - self.request.from) * FPS) as u64;
            if self.shown >= due {
                break;
            }
            match frames.try_recv() {
                Ok(frame) => {
                    latest = Some(frame);
                    self.shown += 1;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    if !convert::is_photo(&self.request.source) && self.playing {
                        self.finish();
                    }
                    break;
                }
            }
        }
        // The clock starts with the first picture, so that sound and picture start together.
        if self.shown > 0 {
            self.run_clock();
        }
        latest
    }

    fn finish(&mut self) {
        self.played += self.since.take().map_or(0.0, |s| s.elapsed().as_secs_f64());
        self.ended = true;
        self.playing = false;
    }

    /// How soon the window should be drawn again.
    pub fn next(&self) -> Option<Duration> {
        let waiting = self.shown == 0 && self.frames.is_some() && !self.ended;
        (self.is_playing() || waiting).then(|| Duration::from_secs_f64(1.0 / FPS))
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.sound.store(STOP, Ordering::SeqCst);
        for child in &mut self.children {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Removes the sample video of an earlier look.
pub fn forget_sample(temp: &Path) {
    let _ = std::fs::remove_dir_all(temp.join("sample"));
}

#[cfg(windows)]
mod audio {
    use super::{PAUSE, PLAY, STOP};
    use std::io::Read;
    use std::sync::atomic::{AtomicU8, Ordering};
    use std::time::Duration;
    use windows_sys::Win32::Media::Audio::*;

    /// A tenth of a second of 44.1 kHz stereo.
    const CHUNK: usize = 17640;

    /// The Windows header is packed; this keeps its fields aligned.
    #[repr(C, align(8))]
    struct Header(WAVEHDR);

    /// Plays 16 bit stereo from `input` while the state allows it.
    pub fn play(mut input: impl Read, state: &AtomicU8) {
        while state.load(Ordering::SeqCst) == super::WAIT {
            std::thread::sleep(Duration::from_millis(5));
        }
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 2,
            nSamplesPerSec: 44100,
            nAvgBytesPerSec: 176_400,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut device: HWAVEOUT = std::ptr::null_mut();
        // Without a sound device the picture simply plays without sound.
        if unsafe { waveOutOpen(&mut device, WAVE_MAPPER, &format, 0, 0, CALLBACK_NULL) } != 0 {
            return;
        }
        let size = std::mem::size_of::<WAVEHDR>() as u32;
        // Buffers and headers stay in place until the device is closed.
        let mut buffers: Vec<Box<[u8; CHUNK]>> = (0..4).map(|_| Box::new([0; CHUNK])).collect();
        let mut headers: Vec<Box<Header>> = (0..4).map(|_| Box::new(Header(unsafe { std::mem::zeroed() }))).collect();
        let mut used = [false; 4];
        let (mut next, mut paused, mut over) = (0, false, false);
        loop {
            match state.load(Ordering::SeqCst) {
                STOP => break,
                PAUSE if !paused => {
                    unsafe { waveOutPause(device) };
                    paused = true;
                }
                PLAY if paused => {
                    unsafe { waveOutRestart(device) };
                    paused = false;
                }
                _ => {}
            }
            // Windows changes the flags while it plays, so they are read anew each time.
            let done = |h: &Header| unsafe { std::ptr::addr_of!(h.0.dwFlags).read_volatile() } & WHDR_DONE != 0;
            let free = !used[next] || done(&headers[next]);
            if paused || over || !free {
                if over && (0..4).all(|i| !used[i] || done(&headers[i])) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(10));
                continue;
            }
            if used[next] {
                unsafe { waveOutUnprepareHeader(device, &mut headers[next].0, size) };
                used[next] = false;
            }
            let mut filled = 0;
            while filled < CHUNK {
                match input.read(&mut buffers[next][filled..]) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => filled += n,
                }
            }
            over = filled < CHUNK;
            if filled == 0 {
                continue;
            }
            headers[next].0 = unsafe { std::mem::zeroed() };
            headers[next].0.lpData = buffers[next].as_mut_ptr();
            headers[next].0.dwBufferLength = filled as u32;
            unsafe {
                if waveOutPrepareHeader(device, &mut headers[next].0, size) != 0
                    || waveOutWrite(device, &mut headers[next].0, size) != 0
                {
                    break;
                }
            }
            used[next] = true;
            next = (next + 1) % 4;
        }
        unsafe {
            waveOutReset(device);
            for i in 0..4 {
                if used[i] {
                    waveOutUnprepareHeader(device, &mut headers[i].0, size);
                }
            }
            waveOutClose(device);
        }
    }
}

#[cfg(not(windows))]
mod audio {
    use std::io::Read;
    use std::sync::atomic::{AtomicU8, Ordering};

    /// Sound is only played on Windows; here the data is read away.
    pub fn play(mut input: impl Read, state: &AtomicU8) {
        let _ = (super::PAUSE, super::PLAY);
        let mut buffer = [0; 4096];
        while state.load(Ordering::SeqCst) != super::STOP {
            if state.load(Ordering::SeqCst) == super::WAIT || input.read(&mut buffer).map_or(true, |n| n == 0) {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    }
}
