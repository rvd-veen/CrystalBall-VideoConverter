//! The window. Long-running work happens on worker threads that report through a channel.

use crate::convert;
use crate::i18n::{Lang, Msg};
use crate::{platform, thumbs, update, usb};
use eframe::egui;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use chrono::Datelike;
use std::time::{Duration, Instant, SystemTime};

#[derive(Clone, Copy)]
enum Pick {
    Files,
    Output,
    Music,
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn title() -> String {
    format!("Memory Ball Video Maker v{VERSION}")
}

pub fn window_icon() -> Option<egui::IconData> {
    // The .ico holds PNG or bitmap images; on Windows the icon embedded in the exe is used too.
    let data = include_bytes!("../assets/CrystalBall.ico");
    eframe::icon_data::from_png_bytes(largest_png(data)?).ok()
}

fn largest_png(ico: &[u8]) -> Option<&[u8]> {
    let count = u16::from_le_bytes([*ico.get(4)?, *ico.get(5)?]) as usize;
    (0..count)
        .filter_map(|i| {
            let e = ico.get(6 + i * 16..22 + i * 16)?;
            let size = u32::from_le_bytes(e[8..12].try_into().ok()?) as usize;
            let offset = u32::from_le_bytes(e[12..16].try_into().ok()?) as usize;
            ico.get(offset..offset + size)
        })
        .filter(|d| d.starts_with(b"\x89PNG"))
        .max_by_key(|d| d.len())
}

pub fn setup_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    // Use the Windows UI font when it is there; otherwise egui's built-in font.
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("segoe".into(), Arc::new(egui::FontData::from_owned(bytes)));
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "segoe".into());
        ctx.set_fonts(fonts);
    }
}

#[derive(Clone, Debug)]
pub struct Folders {
    pub temp: PathBuf,
    pub output: PathBuf,
    /// Default save folder of earlier versions. Its videos stay there and are still listed.
    pub old_output: Option<PathBuf>,
    pub videos: Option<PathBuf>,
    pub install: PathBuf,
}

impl Folders {
    pub fn from_system() -> Self {
        let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let local = env("LOCALAPPDATA").unwrap_or_else(std::env::temp_dir);
        let videos = videos_folder();
        Folders {
            temp: local.join("CrystalBallVideoConverter").join("Temp"),
            output: videos.clone().unwrap_or_else(std::env::temp_dir).join("Memory Ball Video Maker"),
            old_output: videos.as_ref().map(|v| v.join("CrystalBallVideoConverter")),
            videos,
            install: std::env::current_exe().ok().and_then(|p| p.parent().map(Into::into)).unwrap_or_default(),
        }
    }

    pub fn tools(&self) -> Option<convert::Tools> {
        let find = |name: &str| {
            let exe = format!("{name}{}", std::env::consts::EXE_SUFFIX);
            let bundled = self.install.join("ffmpeg").join("bin").join(&exe);
            if bundled.is_file() {
                return Some(bundled);
            }
            std::env::var_os("PATH").and_then(|p| {
                std::env::split_paths(&p).map(|d| d.join(&exe)).find(|f| f.is_file())
            })
        };
        Some(convert::Tools { ffmpeg: find("ffmpeg")?, ffprobe: find("ffprobe") })
    }
}

#[cfg(windows)]
fn videos_folder() -> Option<PathBuf> {
    use windows_sys::Win32::UI::Shell::{FOLDERID_Videos, SHGetKnownFolderPath};
    // The known-folder API follows a Videos folder that the user moved (e.g. to OneDrive).
    let mut raw = std::ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(&FOLDERID_Videos, 0, std::ptr::null_mut(), &mut raw) };
    if hr != 0 || raw.is_null() {
        return None;
    }
    use std::os::windows::ffi::OsStringExt;
    let len = (0..).take_while(|&i| unsafe { *raw.add(i) } != 0).count();
    let path = std::ffi::OsString::from_wide(unsafe { std::slice::from_raw_parts(raw, len) });
    unsafe { windows_sys::Win32::System::Com::CoTaskMemFree(raw as _) };
    Some(path.into())
}

#[cfg(not(windows))]
fn videos_folder() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Videos"))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Busy {
    Idle,
    Converting,
    Copying,
    Updating,
}

enum Worker {
    Crashed,
    /// Whether a device with a VIDEO folder is connected.
    Device(bool),
    Photo(PathBuf, Option<egui::ColorImage>),
    Convert(convert::Event),
    Copy(usb::Event),
    Checked(Result<update::Release, String>),
    Downloaded(Result<PathBuf, Msg>),
}

#[derive(Clone)]
pub enum Dialog {
    Info(Msg, Msg),
    ConfirmDevice { target: usb::Target, files: Vec<PathBuf> },
    PickDevice { targets: Vec<usb::Target>, choice: usize, files: Vec<PathBuf> },
    ConfirmCopy { folder: PathBuf, files: Vec<PathBuf> },
    ConfirmUpdate { version: String, url: String, size: u64, sha256: String },
    ConfirmClose,
    ConfirmStop,
    Photo { path: PathBuf, picture: Option<egui::TextureHandle>, failed: bool },
    AskSkip { name: String, reason: Msg, reply: Sender<convert::Answer> },
}

pub struct App {
    pub lang: Lang,
    folders: Folders,
    pub files: Vec<PathBuf>,
    /// Seconds for a photo, unless it has a time of its own.
    pub photo_seconds: u32,
    pub own_seconds: HashMap<PathBuf, u32>,
    pub music: Option<PathBuf>,
    pub music_volume: u32,
    pub video_volume: u32,
    dates: Vec<Option<SystemTime>>,
    pub history: Vec<(PathBuf, SystemTime)>,
    history_folder: String,
    focused: bool,
    pub details: bool,
    manual_order: bool,
    pub output: String,
    pub fill: bool,
    /// Always the Crystal Ball format at start.
    pub format: convert::Output,
    pub more_settings: bool,
    pub show_history: bool,
    /// Previews by file; `None` while being made or when that is not possible.
    previews: HashMap<PathBuf, Option<egui::TextureHandle>>,
    preview_worker: Option<thumbs::Worker>,
    pub combine: bool,
    pub busy: Busy,
    pub status: Msg,
    pub log: Vec<Msg>,
    progress: (usize, usize),
    control: convert::Control,
    device: bool,
    /// Let the graphics card read the videos.
    pub gpu: bool,
    watching: bool,
    clock: Clock,
    cancel: Arc<AtomicBool>,
    close_after: bool,
    allow_close: bool,
    pub dialog: Option<Dialog>,
    pick: Option<Pick>,
    sender: Sender<Worker>,
    receiver: Receiver<Worker>,
}

impl App {
    pub fn new(lang: Lang, folders: Folders) -> Self {
        let (sender, receiver) = channel();
        let created = std::fs::create_dir_all(&folders.temp)
            .and_then(|_| std::fs::create_dir_all(&folders.output));
        convert::clean_temp(&folders.temp, Duration::from_secs(48 * 3600));
        let mut app = App {
            lang,
            output: folders.output.display().to_string(),
            folders,
            files: Vec::new(),
            photo_seconds: convert::PHOTO_SECONDS,
            own_seconds: HashMap::new(),
            music: None,
            music_volume: 30,
            video_volume: 100,
            dates: Vec::new(),
            history: Vec::new(),
            history_folder: String::new(),
            focused: true,
            details: false,
            manual_order: false,
            fill: false,
            format: convert::Output::BALL,
            more_settings: false,
            show_history: false,
            previews: HashMap::new(),
            preview_worker: None,
            combine: true,
            busy: Busy::Idle,
            status: Msg::Ready,
            log: Vec::new(),
            progress: (0, 0),
            control: Default::default(),
            clock: Clock::new(),
            device: false,
            gpu: true,
            watching: false,
            cancel: Arc::new(AtomicBool::new(false)),
            close_after: false,
            allow_close: false,
            dialog: created.err().map(|e| Dialog::Info(Msg::OutputUnavailableTitle, Msg::FolderError(e.to_string()))),
            pick: None,
            sender,
            receiver,
        };
        app.refresh_history();
        app
    }

    /// MP4s in the save folder; with the default folder also those of earlier versions.
    fn saved_videos(&self) -> Vec<PathBuf> {
        let folder = std::path::Path::new(self.output.trim());
        let mut files = usb::mp4_files(folder);
        if let Some(old) = self.folders.old_output.as_ref().filter(|_| folder == self.folders.output) {
            files.extend(usb::mp4_files(old));
        }
        files
    }

    /// The videos that are still in the save folder, newest first.
    pub fn refresh_history(&mut self) {
        self.history_folder = self.output.clone();
        self.history = self.saved_videos().into_iter()
            .filter_map(|p| Some((p.clone(), std::fs::metadata(&p).ok()?.modified().ok()?)))
            .collect();
        self.history.sort_by_key(|(_, date)| std::cmp::Reverse(*date));
    }

    /// Keeps the dates shown next to the videos in step with the list.
    fn list_changed(&mut self) {
        self.dates = self.files.iter().map(|f| convert::made(f)).collect();
        self.own_seconds.retain(|path, _| self.files.contains(path));
    }

    pub fn seconds(&self, file: &std::path::Path) -> u32 {
        self.own_seconds.get(file).copied().unwrap_or(self.photo_seconds)
    }

    fn set_seconds(&mut self, i: usize, seconds: u32) {
        let range = convert::PHOTO_SECONDS_RANGE;
        let seconds = seconds.clamp(*range.start(), *range.end());
        let Some(file) = self.files.get(i).cloned() else { return };
        if seconds == self.photo_seconds {
            self.own_seconds.remove(&file);
        } else {
            self.own_seconds.insert(file, seconds);
        }
    }

    /// Moves a line to another place in the list (dragging).
    pub fn move_to(&mut self, from: usize, to: usize) {
        if from != to && from < self.files.len() && to < self.files.len() {
            let file = self.files.remove(from);
            self.files.insert(to, file);
            self.manual_order = true;
            self.list_changed();
        }
    }

    pub fn oldest_first(&mut self) {
        self.manual_order = false;
        convert::sort_oldest_first(&mut self.files);
        self.list_changed();
    }

    fn open(&mut self, path: &std::path::Path) {
        if let Err(e) = platform::shell_open(path) {
            self.dialog = Some(Dialog::Info(Msg::History, Msg::OpenFailed(e.to_string())));
            self.refresh_history();
        }
    }

    fn view_label(&self, file: &std::path::Path) -> String {
        let name = convert::file_name(file);
        self.t(if convert::is_photo(file) { Msg::EnlargeFile(name) } else { Msg::PlayFile(name) })
    }

    /// A click on a preview: a video plays in the Windows player, a photo is shown large.
    fn view_file(&mut self, ctx: &egui::Context, path: PathBuf) {
        if !convert::is_photo(&path) {
            return self.open(&path);
        }
        let Some(tools) = self.folders.tools() else {
            return self.info(Msg::FfmpegMissingTitle, Msg::FfmpegMissing);
        };
        self.dialog = Some(Dialog::Photo { path: path.clone(), picture: None, failed: false });
        self.spawn(ctx, move |send, _| {
            let image = thumbs::large(&tools.ffmpeg, &path)
                .and_then(|png| eframe::icon_data::from_png_bytes(&png).ok())
                .map(|i| egui::ColorImage::from_rgba_unmultiplied([i.width as usize, i.height as usize], &i.rgba));
            send(Worker::Photo(path, image));
        });
    }

    /// The preview of a file, asked for the first time it is shown.
    fn preview(&mut self, ctx: &egui::Context, path: &std::path::Path) -> Option<egui::TextureHandle> {
        if let Some(known) = self.previews.get(path) {
            return known.clone();
        }
        if self.preview_worker.is_none() {
            let ctx = ctx.clone();
            let tools = self.folders.tools()?;
            self.preview_worker = Some(thumbs::Worker::start(tools.ffmpeg, move || ctx.request_repaint()));
        }
        self.preview_worker.as_ref()?.request(path.to_path_buf());
        self.previews.insert(path.to_path_buf(), None);
        None
    }

    fn receive_previews(&mut self, ctx: &egui::Context) {
        let Some(worker) = &self.preview_worker else { return };
        for (path, pixels) in worker.results.try_iter() {
            let texture = pixels.map(|p| {
                let image = egui::ColorImage::from_rgba_unmultiplied([thumbs::SIZE; 2], &p);
                ctx.load_texture(path.display().to_string(), image, egui::TextureOptions::LINEAR)
            });
            self.previews.insert(path, texture);
        }
    }

    fn t(&self, message: Msg) -> String {
        message.text(self.lang)
    }

    fn info(&mut self, title: Msg, body: Msg) {
        self.dialog = Some(Dialog::Info(title, body));
    }

    pub fn add_files(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        let key = |p: &PathBuf| p.to_string_lossy().to_lowercase();
        let (mut added, mut skipped) = (0, 0);
        for path in paths {
            // A dropped song becomes the background music.
            if path.is_file() && convert::is_music(&path) {
                self.set_music(path);
                continue;
            }
            if !path.is_file() || !(convert::is_video(&path) || convert::is_photo(&path)) {
                skipped += 1;
                continue;
            }
            let path = std::path::absolute(&path).unwrap_or(path);
            if self.files.iter().any(|f| key(f) == key(&path)) {
                continue;
            }
            self.files.push(path);
            added += 1;
        }
        if self.combine && !self.manual_order && added > 0 {
            convert::sort_oldest_first(&mut self.files);
        }
        self.list_changed();
        if added == 0 && skipped == 0 && self.music.is_some() && matches!(self.status, Msg::MusicSet(_)) {
            return;
        }
        self.status = if skipped > 0 { Msg::Skipped(skipped) } else { Msg::Added { total: self.files.len(), added } };
    }

    pub fn set_music(&mut self, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        let unreadable = self.folders.tools()
            .is_some_and(|t| t.ffprobe.is_some() && !convert::has_audio(&t, &path));
        if unreadable {
            return self.info(Msg::MusicTitle, Msg::MusicFailed(convert::file_name(&path)));
        }
        self.status = Msg::MusicSet(convert::file_name(&path));
        self.music = Some(path);
    }

    pub fn move_file(&mut self, i: usize, down: bool) {
        let j = if down { i + 1 } else { i.wrapping_sub(1) };
        if i < self.files.len() && j < self.files.len() {
            self.files.swap(i, j);
            self.manual_order = true;
            self.list_changed();
        }
    }

    pub fn remove_file(&mut self, i: usize) {
        if i < self.files.len() {
            self.files.remove(i);
            self.list_changed();
            self.status = Msg::Added { total: self.files.len(), added: 0 };
        }
    }

    fn set_combine(&mut self) {
        if self.combine {
            // An order the user made is kept.
            if !self.manual_order {
                self.oldest_first();
            }
            self.status = Msg::CombineOn;
        }
    }

    /// Starts a worker thread; `ctx` is woken for every event.
    fn spawn(&self, ctx: &egui::Context, work: impl FnOnce(&dyn Fn(Worker), &AtomicBool) + Send + 'static) {
        let (sender, ctx, cancel) = (self.sender.clone(), ctx.clone(), self.cancel.clone());
        std::thread::spawn(move || {
            let send = |event| {
                let _ = sender.send(event);
                ctx.request_repaint();
            };
            if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&send, &cancel))).is_err() {
                send(Worker::Crashed);
            }
        });
    }

    pub fn start(&mut self, ctx: &egui::Context) {
        if self.files.is_empty() {
            return self.info(Msg::NoSelectionTitle, Msg::NoSelection);
        }
        let Some(tools) = self.folders.tools() else {
            return self.info(Msg::FfmpegMissingTitle, Msg::FfmpegMissing);
        };
        let destination = self.output.trim().to_string();
        if destination.is_empty() {
            return self.info(Msg::NoOutputTitle, Msg::NoOutput);
        }
        let destination = PathBuf::from(destination);
        if let Err(e) = std::fs::create_dir_all(&destination) {
            return self.info(Msg::OutputUnavailableTitle, Msg::OutputUnavailable(format!("{}\n{e}", destination.display())));
        }
        let probe = destination.join(format!(".boltest_{}.tmp", uuid::Uuid::new_v4().simple()));
        if std::fs::write(&probe, "test").and_then(|_| std::fs::remove_file(&probe)).is_err() {
            return self.info(Msg::NoWriteTitle, Msg::NoWrite(destination.display().to_string()));
        }
        let missing: Vec<Msg> = self.files.iter().filter(|f| !f.is_file())
            .map(|f| Msg::Missing(convert::file_name(f))).collect();
        self.files.retain(|f| f.is_file());
        self.list_changed();
        if self.files.is_empty() {
            return self.info(Msg::NoSourcesTitle, Msg::NoSources);
        }
        if self.combine && !self.manual_order {
            convert::sort_oldest_first(&mut self.files);
        }
        if let Some(music) = self.music.as_ref().filter(|m| !m.is_file()) {
            let name = convert::file_name(music);
            self.music = None;
            return self.info(Msg::MusicTitle, Msg::MusicFailed(name));
        }
        let job = convert::Job {
            music: self.music.clone().map(|path| convert::Music { path, volume: self.music_volume, video_volume: self.video_volume }),
            sources: self.files.clone(),
            destination,
            temp: self.folders.temp.clone(),
            fill: self.fill,
            combine: self.combine,
            output: self.format,
            seconds: self.files.iter().map(|f| self.seconds(f)).collect(),
            control: Default::default(),
            gpu: self.gpu,
        };
        self.control = job.control.clone();
        self.clock = Clock::new();
        self.busy = Busy::Converting;
        self.cancel.store(false, Ordering::SeqCst);
        self.details = !missing.is_empty();
        self.log = missing;
        self.progress = (0, job.sources.len() + usize::from(job.combine));
        self.spawn(ctx, move |send, cancel| {
            convert::process(&job, &tools, cancel, &|e| send(Worker::Convert(e)));
        });
    }

    fn toggle_pause(&mut self) {
        let paused = !self.control.pause.load(Ordering::SeqCst);
        self.control.pause.store(paused, Ordering::SeqCst);
        self.clock.pause(paused);
    }

    fn finish_early(&mut self) {
        self.control.finish.store(true, Ordering::SeqCst);
        if self.control.pause.load(Ordering::SeqCst) {
            self.toggle_pause();
        }
    }

    /// Progress, speed and buttons while converting.
    fn converting(&mut self, ui: &mut egui::Ui) {
        let steps = self.progress.1;
        // The last step of a combined video is the merging itself.
        let total = steps.saturating_sub(usize::from(self.combine));
        let done = self.progress.0.min(total);
        let fraction = if steps == 0 { 0.0 } else { self.progress.0 as f32 / steps as f32 };
        ui.scope(|ui| {
            // The panel is white: without this the empty part of the bar cannot be seen.
            ui.visuals_mut().extreme_bg_color = egui::Color32::from_rgb(222, 228, 240);
            ui.add(egui::ProgressBar::new(fraction).show_percentage());
        });
        let rate = self.clock.per_second();
        let finishing = self.control.finish.load(Ordering::SeqCst);
        let paused = self.control.pause.load(Ordering::SeqCst);
        let speed = Msg::Speed {
            done,
            total,
            per_minute: rate.map(|r| {
                let text = format!("{:.1}", r * 60.0);
                if self.lang == Lang::Nl { text.replace('.', ",") } else { text }
            }).unwrap_or_default(),
            left: rate.filter(|_| !finishing && done < total).map(|r| ((total - done) as f64 / r) as u64),
            busy: self.clock.busy().as_secs(),
        };
        ui.add(egui::Label::new(self.t(speed)).wrap());
        let running = !self.cancel.load(Ordering::SeqCst);
        ui.horizontal_wrapped(|ui| {
            if self.button(ui, running, if paused { Msg::Resume } else { Msg::Pause }) {
                self.toggle_pause();
            }
            let keep = egui::Button::new(self.t(Msg::FinishAndKeep)).min_size(egui::vec2(120.0, 34.0));
            let why = if done < total { Msg::Finishing } else { Msg::SavingHint };
            if ui.add_enabled(running && !finishing && done < total, keep).on_disabled_hover_text(self.t(why)).clicked() {
                self.finish_early();
            }
            if self.button(ui, running, Msg::Cancel) {
                if self.combine && done > 0 {
                    self.dialog = Some(Dialog::ConfirmStop);
                } else {
                    self.stop();
                }
            }
        });
        // The time shown keeps counting, also between two files.
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }

    fn stop(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.status = Msg::StopRequested;
    }

    fn prepare_copy(&mut self) {
        let source = PathBuf::from(self.output.trim());
        if self.output.trim().is_empty() || !source.is_dir() {
            return self.info(Msg::NoOutputTitle, Msg::OutputMissing);
        }
        let files = self.saved_videos();
        if files.is_empty() {
            return self.info(Msg::NoMp4Title, Msg::NoMp4(source.display().to_string()));
        }
        match platform::drives() {
            Err(e) => self.info(Msg::UsbTitle, Msg::UsbError(e.to_string())),
            Ok(drives) => self.choose_target(usb::targets(drives), files),
        }
    }

    pub fn choose_target(&mut self, mut targets: Vec<usb::Target>, files: Vec<PathBuf>) {
        match targets.len() {
            0 => self.info(Msg::NoDeviceTitle, Msg::NoDevice),
            1 => self.dialog = Some(Dialog::ConfirmDevice { target: targets.remove(0), files }),
            _ => self.dialog = Some(Dialog::PickDevice { targets, choice: 0, files }),
        }
    }

    fn check_target(&mut self, folder: PathBuf, files: Vec<PathBuf>) {
        let files = usb::new_files(&files, &folder);
        if files.is_empty() {
            return self.info(Msg::AllPresentTitle, Msg::AllPresent);
        }
        if !folder.is_dir() {
            return self.info(Msg::UnavailableTitle, Msg::Unavailable);
        }
        let need = usb::total_size(&files);
        if let Some(free) = platform::free_bytes(&folder) {
            if free < need + 5 * 1024 * 1024 {
                return self.info(Msg::NoSpaceTitle, Msg::NoSpace { need, free });
            }
        }
        self.dialog = Some(Dialog::ConfirmCopy { folder, files });
    }

    fn start_copy(&mut self, ctx: &egui::Context, folder: PathBuf, files: Vec<PathBuf>) {
        self.log.clear();
        self.busy = Busy::Copying;
        self.cancel.store(false, Ordering::SeqCst);
        self.progress = (0, files.len());
        self.spawn(ctx, move |send, cancel| {
            usb::copy(&files, &folder, cancel, &|e| send(Worker::Copy(e)));
        });
    }

    fn check_updates(&mut self, ctx: &egui::Context) {
        self.busy = Busy::Updating;
        self.status = Msg::CheckingUpdates;
        self.spawn(ctx, |send, _| send(Worker::Checked(update::latest())));
    }

    fn start_download(&mut self, ctx: &egui::Context, version: String, url: String, size: u64, sha256: String) {
        self.busy = Busy::Updating;
        self.status = Msg::Downloading;
        let path = self.folders.temp.join(format!("MemoryBall-Setup-{version}.exe"));
        self.spawn(ctx, move |send, _| {
            let result = match update::download(&url, size, &sha256, &path) {
                Ok(None) => Ok(path),
                Ok(Some(update::Rejected::Incomplete)) => Err(Msg::DownloadIncomplete),
                Ok(Some(update::Rejected::Checksum)) => Err(Msg::ChecksumWrong),
                Err(e) => Err(Msg::UpdateFailed(e)),
            };
            send(Worker::Downloaded(result));
        });
    }

    fn update_failed(&mut self, body: Msg) {
        self.status = Msg::UpdateFailedStatus;
        self.info(Msg::UpdateFailedTitle, body);
    }

    /// Looks every two seconds, off the window thread, whether a device is connected.
    fn watch_devices(&mut self, ctx: &egui::Context) {
        if std::mem::replace(&mut self.watching, true) {
            return;
        }
        let (sender, ctx) = (self.sender.clone(), ctx.clone());
        std::thread::spawn(move || {
            let mut known = false;
            loop {
                let found = platform::drives().is_ok_and(|d| !usb::targets(d).is_empty());
                if found != known {
                    known = found;
                    if sender.send(Worker::Device(found)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        });
    }

    /// Handles everything the worker threads reported.
    pub fn poll(&mut self, ctx: &egui::Context) {
        self.receive_previews(ctx);
        self.watch_devices(ctx);
        while let Ok(event) = self.receiver.try_recv() {
            match event {
                Worker::Photo(loaded, image) => {
                    if let Some(Dialog::Photo { path, picture, failed }) = &mut self.dialog {
                        if *path == loaded {
                            *failed = image.is_none();
                            *picture = image.map(|i| ctx.load_texture("large", i, egui::TextureOptions::LINEAR));
                        }
                    }
                }
                Worker::Device(found) => self.device = found,
                Worker::Crashed => {
                    self.busy = Busy::Idle;
                    self.status = Msg::Unexpected;
                    self.info(Msg::StoppedTitle, Msg::Unexpected);
                    self.finish_close(ctx);
                }
                Worker::Convert(convert::Event::Ask { name, reason, reply }) => {
                    self.dialog = Some(Dialog::AskSkip { name, reason, reply });
                }
                Worker::Convert(convert::Event::Status(m)) | Worker::Copy(usb::Event::Status(m)) => {
                    if !self.cancel.load(Ordering::SeqCst) {
                        self.status = m;
                    }
                }
                Worker::Convert(convert::Event::Log(m)) | Worker::Copy(usb::Event::Log(m)) => self.log.push(m),
                Worker::Convert(convert::Event::Progress(p)) => {
                    self.progress.0 = p;
                    if p <= self.progress.1.saturating_sub(usize::from(self.combine)) {
                        self.clock.mark(p);
                    }
                }
                Worker::Copy(usb::Event::Progress(p)) => self.progress.0 = p,
                Worker::Convert(convert::Event::Finished { ok, failed, cancelled }) => {
                    self.busy = Busy::Idle;
                    self.refresh_history();
                    self.details |= failed > 0;
                    if cancelled {
                        self.status = Msg::CancelledStatus { ok, failed };
                        self.info(Msg::StoppedTitle, Msg::Stopped);
                    } else {
                        self.status = Msg::DoneStatus { ok, failed };
                        let skipped: Vec<Msg> = self.log.iter().filter(|m| matches!(m, Msg::ItemError { .. })).cloned().collect();
                        let part = self.log.iter().find(|m| matches!(m, Msg::PartOnly { .. })).cloned();
                        let body = if !skipped.is_empty() && ok > 0 {
                            Msg::DoneSkipped { ok, skipped }
                        } else if let Some(part) = part.filter(|_| ok > 0 && failed == 0) {
                            part
                        } else if failed > 0 {
                            Msg::DoneWithErrors { ok, failed }
                        } else {
                            Msg::Done { ok }
                        };
                        let seconds = self.clock.busy().as_secs();
                        self.log.push(Msg::Took(seconds));
                        self.info(Msg::DoneTitle, Msg::WithDuration(Box::new(body), seconds));
                    }
                    self.finish_close(ctx);
                }
                Worker::Copy(usb::Event::Finished { ok, failed }) => {
                    self.busy = Busy::Idle;
                    self.status = Msg::CopyStatus { ok, failed };
                    self.details |= failed > 0;
                    self.info(Msg::DoneTitle, Msg::CopyDone { ok, failed });
                    self.finish_close(ctx);
                }
                Worker::Checked(result) => {
                    self.busy = Busy::Idle;
                    match result {
                        Err(e) => self.update_failed(Msg::UpdateFailed(e)),
                        Ok(release) => match update::is_newer(&release.version, VERSION) {
                            None => self.update_failed(Msg::UpdateFailed(release.version)),
                            Some(false) => {
                                self.status = Msg::LatestStatus(VERSION.into());
                                self.info(Msg::NoUpdateTitle, Msg::Latest(VERSION.into()));
                            }
                            Some(true) => match release.installer {
                                None => self.update_failed(Msg::NoInstaller),
                                // Without a checksum nothing is installed.
                                Some(update::Installer { sha256: None, .. }) => self.update_failed(Msg::NoChecksum),
                                Some(update::Installer { url, size, sha256: Some(sha256) }) => {
                                    self.dialog = Some(Dialog::ConfirmUpdate { version: release.version, url, size, sha256 });
                                }
                            },
                        },
                    }
                }
                Worker::Downloaded(result) => {
                    self.busy = Busy::Idle;
                    match result.and_then(|p| platform::shell_open(&p).map_err(|e| Msg::UpdateFailed(e.to_string()))) {
                        Ok(()) => {
                            self.allow_close = true;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        Err(m) => self.update_failed(m),
                    }
                }
            }
        }
    }

    fn finish_close(&mut self, ctx: &egui::Context) {
        if self.close_after {
            self.allow_close = true;
            self.dialog = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if matches!(self.dialog, Some(Dialog::ConfirmClose | Dialog::ConfirmStop)) {
            self.dialog = None;
        }
    }

    fn handle_window(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_close
            && matches!(self.busy, Busy::Converting | Busy::Copying)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            // An open question about a file has its own stop button.
            if !self.close_after && !matches!(self.dialog, Some(Dialog::AskSkip { .. })) {
                self.dialog = Some(Dialog::ConfirmClose);
            }
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() && self.busy == Busy::Idle {
            self.add_files(dropped);
        }
    }

    fn button(&self, ui: &mut egui::Ui, enabled: bool, text: Msg) -> bool {
        ui.add_enabled(enabled, egui::Button::new(self.t(text)).min_size(egui::vec2(120.0, 34.0))).clicked()
    }

    /// One of the two large buttons of step 3.
    fn big_button(&self, ui: &mut egui::Ui, enabled: bool, text: Msg, primary: bool, width: f32, why_off: Msg) -> bool {
        let mut label = egui::RichText::new(self.t(text)).size(17.0);
        if primary {
            label = label.color(egui::Color32::WHITE).strong();
        }
        let mut button = egui::Button::new(label).min_size(egui::vec2(width, 46.0));
        if primary {
            button = button.fill(BLUE);
        }
        ui.add_enabled(enabled, button).on_disabled_hover_text(self.t(why_off)).clicked()
    }

    fn date(&self, time: SystemTime) -> String {
        const NL: [&str; 12] = ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"];
        const EN: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        let local: chrono::DateTime<chrono::Local> = time.into();
        let months = if self.lang == Lang::Nl { NL } else { EN };
        format!("{} {} {}", local.day(), months[local.month0() as usize], local.year())
    }

    fn pick_files(&mut self, frame: &eframe::Frame) {
        let mut dialog = rfd::FileDialog::new()
            .set_parent(frame)
            .set_title(self.t(Msg::SelectVideos))
            .add_filter(self.t(Msg::VideoFiles), &[&convert::EXTENSIONS[..], &convert::PHOTO_EXTENSIONS[..]].concat())
            .add_filter(self.t(Msg::AllFiles), &["*"]);
        if let Some(videos) = self.folders.videos.as_ref().filter(|v| v.is_dir()) {
            dialog = dialog.set_directory(videos);
        }
        if let Some(files) = dialog.pick_files() {
            self.add_files(files);
        }
    }

    fn pick_music(&mut self, frame: &eframe::Frame) {
        let mut dialog = rfd::FileDialog::new()
            .set_parent(frame)
            .set_title(self.t(Msg::ChooseMusic))
            .add_filter(self.t(Msg::MusicFiles), &convert::MUSIC_EXTENSIONS)
            .add_filter(self.t(Msg::AllFiles), &["*"]);
        if let Some(music) = self.folders.videos.as_ref().and_then(|v| v.parent()).map(|home| home.join("Music")).filter(|m| m.is_dir()) {
            dialog = dialog.set_directory(music);
        }
        if let Some(file) = dialog.pick_file() {
            self.set_music(file);
        }
    }

    fn format_options(&mut self, ui: &mut egui::Ui, idle: bool) {
        let ball = self.format == convert::Output::BALL;
        if self.more_settings {
            let lang = self.lang;
            let quality = |q| match q {
                convert::Quality::Normal => Msg::QualityNormal,
                convert::Quality::High => Msg::QualityHigh,
                convert::Quality::Best => Msg::QualityBest,
            };
            ui.add_enabled_ui(idle, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(Msg::SizeLabel.text(lang));
                    let combo = egui::ComboBox::from_id_salt("size")
                        .selected_text(Msg::SizeName(self.format.width, self.format.height).text(lang))
                        .width(240.0)
                        .show_ui(ui, |ui| {
                            for (w, h) in convert::SIZES {
                                let chosen = (self.format.width, self.format.height) == (w, h);
                                if ui.selectable_label(chosen, Msg::SizeName(w, h).text(lang)).clicked() {
                                    (self.format.width, self.format.height) = (w, h);
                                }
                            }
                        });
                    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, Msg::SizeLabel.text(lang)));
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(Msg::QualityLabel.text(lang));
                    let combo = egui::ComboBox::from_id_salt("quality")
                        .selected_text(quality(self.format.quality).text(lang))
                        .width(240.0)
                        .show_ui(ui, |ui| {
                            for q in [convert::Quality::Normal, convert::Quality::High, convert::Quality::Best] {
                                ui.selectable_value(&mut self.format.quality, q, quality(q).text(lang));
                            }
                        });
                    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, Msg::QualityLabel.text(lang)));
                });
            });
        }
        if !ball {
            let warning = egui::RichText::new(self.t(Msg::FormatOther)).color(egui::Color32::from_rgb(154, 82, 0));
            ui.add(egui::Label::new(warning).wrap());
            if ui.add_enabled(idle, egui::Button::new(self.t(Msg::BackToBall))).clicked() {
                self.format = convert::Output::BALL;
            }
        }
    }

    fn music_options(&mut self, ui: &mut egui::Ui, idle: bool) {
        heading(ui, self.t(Msg::Music));
        if self.music.is_none() {
            ui.add(egui::Label::new(egui::RichText::new(self.t(Msg::MusicDrop)).color(GREY)).wrap());
        }
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(idle, egui::Button::new(self.t(Msg::ChooseMusic))).clicked() {
                self.pick = Some(Pick::Music);
            }
            match &self.music {
                None => {}
                Some(music) => {
                    ui.add(egui::Label::new(convert::file_name(music)).wrap()).on_hover_text(music.display().to_string());
                    if ui.add_enabled(idle, egui::Button::new("×")).on_hover_text(self.t(Msg::RemoveMusic)).clicked() {
                        self.music = None;
                    }
                }
            }
        });
        if self.music.is_none() {
            return;
        }
        let (music, video) = (self.t(Msg::MusicVolume), self.t(Msg::VideoVolume));
        ui.add_enabled_ui(idle, |ui| {
            ui.add(egui::Slider::new(&mut self.music_volume, 0..=100).suffix("%").text(music));
            ui.add(egui::Slider::new(&mut self.video_volume, 0..=100).suffix("%").text(video));
        });
        ui.add(egui::Label::new(egui::RichText::new(self.t(Msg::MusicHint)).color(GREY)).wrap());
    }

    fn pick_output(&mut self, frame: &eframe::Frame) {
        let mut dialog = rfd::FileDialog::new().set_parent(frame).set_title(self.t(Msg::ChooseOutput));
        let current = PathBuf::from(self.output.trim());
        dialog = dialog.set_directory(if current.is_dir() { current } else { self.folders.output.clone() });
        if let Some(folder) = dialog.pick_folder() {
            self.output = folder.display().to_string();
            self.refresh_history();
        }
    }

    pub fn view(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // Files may have been removed or added outside the app.
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if (focused && !self.focused) || self.history_folder != self.output {
            self.refresh_history();
        }
        self.focused = focused;
        let page = egui::Frame::NONE.fill(egui::Color32::from_rgb(244, 246, 250)).inner_margin(egui::Margin::same(14));
        // The two main buttons stay in view, however long the list is.
        let bar = egui::Frame::NONE.fill(egui::Color32::WHITE).inner_margin(egui::Margin::symmetric(14, 10));
        egui::Panel::bottom("actions").frame(bar).show(ui, |ui| {
            if self.dialog.is_some() {
                ui.disable();
            }
            self.step_make(ui, &ctx);
        });
        egui::CentralPanel::default().frame(page).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                if self.dialog.is_some() {
                    ui.disable();
                }
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                // Very wide windows keep the content readable in the middle.
                let width = ui.available_width().min(1180.0);
                let margin = (ui.available_width() - width) / 2.0;
                ui.horizontal_top(|ui| {
                    ui.add_space(margin);
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        self.header(ui, &ctx);
                        if width >= 820.0 {
                            ui.horizontal_top(|ui| {
                                let right = 350.0;
                                let left = width - right - 8.0;
                                ui.vertical(|ui| {
                                    ui.set_width(left);
                                    self.media_column(ui);
                                });
                                ui.vertical(|ui| {
                                    ui.set_width(right);
                                    self.settings_column(ui);
                                });
                            });
                        } else {
                            self.media_column(ui);
                            self.settings_column(ui);
                        }
                    });
                });
            });
        });
        self.drop_overlay(&ctx);
        self.show_dialog(&ctx);
    }

    fn media_column(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| self.step_videos(ui));
        if !self.history.is_empty() {
            let label = self.t(Msg::Made(self.history.len()));
            switch(ui, &mut self.show_history, label);
            if self.show_history {
                card(ui, |ui| self.history_list(ui));
            }
        }
    }

    fn settings_column(&mut self, ui: &mut egui::Ui) {
        card(ui, |ui| self.step_options(ui));
        let idle = self.busy == Busy::Idle;
        card(ui, |ui| self.music_options(ui, idle));
        self.details_list(ui);
    }

    /// Shown while files are held above the window. Windows does not say where they are,
    /// so the whole window accepts them.
    fn drop_overlay(&self, ctx: &egui::Context) {
        if ctx.input(|i| i.raw.hovered_files.is_empty()) || self.busy != Busy::Idle {
            return;
        }
        let area = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop")));
        painter.rect_filled(area, 0, egui::Color32::from_rgba_unmultiplied(36, 80, 184, 225));
        painter.text(area.center() - egui::vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, self.t(Msg::DropNow),
            egui::FontId::proportional(24.0), egui::Color32::WHITE);
        painter.text(area.center() + egui::vec2(0.0, 18.0), egui::Align2::CENTER_CENTER, self.t(Msg::DropNowHint),
            egui::FontId::proportional(14.0), egui::Color32::WHITE);
    }

    fn header(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let narrow = ui.available_width() < 700.0;
        let title = egui::Label::new(egui::RichText::new(self.t(Msg::Title)).size(20.0).strong()).wrap();
        let controls = |app: &mut App, ui: &mut egui::Ui| {
            let name = |l| if l == Lang::En { "English" } else { "Nederlands" };
            let label = app.t(Msg::Language);
            let combo = egui::ComboBox::from_id_salt("language").selected_text(name(app.lang)).show_ui(ui, |ui| {
                for lang in [Lang::Nl, Lang::En] {
                    ui.selectable_value(&mut app.lang, lang, name(lang));
                }
            });
            combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &label));
            if ui.add_enabled(app.busy == Busy::Idle, egui::Button::new(app.t(Msg::CheckUpdates))).clicked() {
                app.check_updates(ctx);
            }
        };
        if narrow {
            ui.add(title);
            ui.horizontal_wrapped(|ui| controls(self, ui));
        } else {
            ui.horizontal(|ui| {
                ui.add(title);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| controls(self, ui));
            });
        }
            ui.add(egui::Label::new(egui::RichText::new(self.t(Msg::Subtitle)).color(GREY)).wrap());
    }

    fn step_videos(&mut self, ui: &mut egui::Ui) {
        let idle = self.busy == Busy::Idle;
        let title = self.t(Msg::Step1);
        section_header(ui, title, |ui| {
            if self.button(ui, idle, Msg::AddVideos) {
                self.pick = Some(Pick::Files);
            }
            if self.manual_order && self.files.len() > 1 && self.button(ui, idle, Msg::OldestFirst) {
                self.oldest_first();
            }
            if !self.files.is_empty() && self.button(ui, idle, Msg::Clear) {
                self.files.clear();
                self.list_changed();
                self.manual_order = false;
                self.status = Msg::Cleared;
            }
        });
        let mut view = None;
        let mut remove = None;
        let mut swap = None;
        let mut drag = None;
        let mut time = None;
        let count = self.files.len();
        let files = self.files.clone();
        let pictures: Vec<_> = files.iter().map(|f| self.preview(ui.ctx(), f)).collect();
        // The list uses the height of the window.
        let height = (ui.ctx().content_rect().height() - 330.0).clamp(220.0, 900.0);
        egui::ScrollArea::vertical().id_salt("files").min_scrolled_height(height).max_height(height).show(ui, |ui| {
            let dragged = egui::DragAndDrop::payload::<usize>(ui.ctx()).map(|p| *p);
            for (i, file) in files.iter().enumerate() {
                let item = Item {
                    name: convert::file_name(file),
                    full: file.display().to_string(),
                    date: self.dates.get(i).copied().flatten().map(|d| self.date(d)),
                    picture: pictures[i].clone(),
                    video: !convert::is_photo(file),
                    view: self.view_label(file),
                };
                let mut clicked = false;
                let line = row(ui, i, idle.then_some(i), item, &mut clicked, |ui| {
                    if ui.add_enabled(idle, egui::Button::new("×")).on_hover_text(self.t(Msg::Remove)).clicked() {
                        remove = Some(i);
                    }
                    if arrow(ui, idle && i + 1 < count, true, self.t(Msg::Later)) {
                        swap = Some((i, true));
                    }
                    if arrow(ui, idle && i > 0, false, self.t(Msg::Earlier)) {
                        swap = Some((i, false));
                    }
                    if convert::is_photo(file) {
                        let seconds = self.seconds(file);
                        if step(ui, idle, "+", self.t(Msg::Longer)) {
                            time = Some((i, seconds + 1));
                        }
                        let mut text = egui::RichText::new(self.t(Msg::Seconds(seconds)));
                        if self.own_seconds.contains_key(file) {
                            text = text.color(BLUE).strong();
                        }
                        ui.label(text);
                        if step(ui, idle, "-", self.t(Msg::Shorter)) {
                            time = Some((i, seconds.saturating_sub(1)));
                        }
                    }
                });
                if clicked {
                    view = Some(file.clone());
                }
                if let Some(from) = dragged {
                    if line.contains_pointer() && from != i {
                        // A line shows where the dragged one will end up.
                        let y = if from < i { line.rect.bottom() } else { line.rect.top() };
                        ui.painter().hline(line.rect.x_range(), y, egui::Stroke::new(3.0, BLUE));
                    }
                    if let Some(from) = line.dnd_release_payload::<usize>() {
                        drag = Some((*from, i));
                    }
                }
            }
            // Scroll along when dragging past the top or bottom of the list.
            if let (Some(_), Some(pointer)) = (dragged, ui.ctx().pointer_interact_pos()) {
                let area = ui.clip_rect();
                // Only while there is more to show in that direction.
                let content = ui.min_rect();
                if pointer.y < area.top() + 24.0 && content.top() < area.top() - 4.0 {
                    ui.scroll_with_delta(egui::vec2(0.0, 8.0));
                } else if pointer.y > area.bottom() - 24.0 && content.bottom() > area.bottom() + 4.0 {
                    ui.scroll_with_delta(egui::vec2(0.0, -8.0));
                }
            }
        });
        if let Some(i) = remove {
            self.remove_file(i);
        }
        if let Some((i, down)) = swap {
            self.move_file(i, down);
        }
        if let Some(path) = view {
            self.view_file(ui.ctx(), path);
        }
        if let Some((from, to)) = drag {
            self.move_to(from, to);
        }
        if let Some((i, seconds)) = time {
            self.set_seconds(i, seconds);
        }
        let hint = match self.files.len() {
            0 | 1 => Msg::DropHint,
            _ if self.manual_order => Msg::DropHintOwn,
            _ => Msg::DropHintOrder,
        };
        ui.add(egui::Label::new(egui::RichText::new(self.t(hint)).color(GREY)).wrap());
    }

    fn step_options(&mut self, ui: &mut egui::Ui) {
        let idle = self.busy == Busy::Idle;
        heading(ui, self.t(Msg::Step2));
        ui.add_enabled_ui(idle, |ui| {
            let (fit, fill, combine) = (self.t(Msg::Fit), self.t(Msg::Fill), self.t(Msg::Combine));
            ui.horizontal_wrapped(|ui| {
                ui.radio_value(&mut self.fill, false, fit);
                ui.add_space(12.0);
                ui.radio_value(&mut self.fill, true, fill);
            });
            if ui.checkbox(&mut self.combine, combine).changed() {
                self.set_combine();
            }
        });
        if self.files.iter().any(|f| convert::is_photo(f)) {
            ui.add_enabled_ui(idle, |ui| self.photo_time(ui));
        }
        let label = self.t(Msg::MoreSettings);
        switch(ui, &mut self.more_settings, label);
        if self.more_settings {
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new(self.t(Msg::SaveTo)).color(GREY));
                ui.add(egui::Label::new(egui::RichText::new(&self.output).color(GREY)).wrap());
                if ui.add_enabled(idle, egui::Button::new(self.t(Msg::Change))).clicked() {
                    self.pick = Some(Pick::Output);
                }
            });
            let (label, hint) = (self.t(Msg::UseGpu), self.t(Msg::GpuHint));
            ui.add_enabled(idle, egui::Checkbox::new(&mut self.gpu, label)).on_hover_text(&hint);
            ui.add(egui::Label::new(egui::RichText::new(hint).size(11.0).color(GREY)).wrap());
        }
        self.format_options(ui, idle);
    }

    fn photo_time(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(self.t(Msg::PhotoTime));
            let range = convert::PHOTO_SECONDS_RANGE;
            if step(ui, self.photo_seconds > *range.start(), "-", self.t(Msg::AllShorter)) {
                self.photo_seconds -= 1;
            }
            ui.label(egui::RichText::new(self.t(Msg::Seconds(self.photo_seconds))).strong());
            if step(ui, self.photo_seconds < *range.end(), "+", self.t(Msg::AllLonger)) {
                self.photo_seconds += 1;
            }
        });
    }

    fn step_make(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let idle = self.busy == Busy::Idle;
        let available = ui.available_width().min(1180.0);
        let width = ((available - 10.0) / 2.0).max(150.0);
        ui.vertical_centered(|ui| {
            ui.set_width(available);
            ui.horizontal(|ui| {
                if self.big_button(ui, idle, Msg::Start, true, width, Msg::BusyHint) {
                    self.start(ctx);
                }
                if self.big_button(ui, idle && self.device, Msg::Copy, false, width, if idle { Msg::ConnectHint } else { Msg::BusyHint }) {
                    self.prepare_copy();
                }
            });
        });
        // Says why something is greyed out, also without pointing at it.
        let why_off = if !idle { Some(Msg::BusyHint) } else if !self.device { Some(Msg::ConnectHint) } else { None };
        if let Some(why) = why_off {
            ui.add(egui::Label::new(egui::RichText::new(self.t(why)).color(GREY)).wrap());
        }
        if self.busy == Busy::Converting {
            self.converting(ui);
        } else if self.busy == Busy::Copying {
            let fraction = if self.progress.1 == 0 { 0.0 } else { self.progress.0 as f32 / self.progress.1 as f32 };
            ui.add(egui::ProgressBar::new(fraction));
            if self.button(ui, !self.cancel.load(Ordering::SeqCst), Msg::Stop) {
                self.stop();
            }
        }
        let status = match self.busy {
            Busy::Converting if self.control.pause.load(Ordering::SeqCst) => Msg::Paused,
            Busy::Converting if self.control.finish.load(Ordering::SeqCst) && !self.cancel.load(Ordering::SeqCst) => Msg::Finishing,
            _ => self.status.clone(),
        };
        ui.add(egui::Label::new(self.t(status)).wrap());
    }

    fn history_list(&mut self, ui: &mut egui::Ui) {
        let folder = PathBuf::from(self.output.trim());
        let mut open = None;
        let title = self.t(Msg::History);
        section_header(ui, title, |ui| {
            if self.button(ui, true, Msg::OpenFolder) {
                open = Some(folder.clone());
            }
        });
        ui.add(egui::Label::new(egui::RichText::new(self.t(Msg::HistoryHint)).color(GREY)).wrap());
        let files: Vec<PathBuf> = self.history.iter().take(30).map(|(f, _)| f.clone()).collect();
        let mut pictures: Vec<_> = files.iter().map(|f| self.preview(ui.ctx(), f)).collect();
        pictures.resize(self.history.len(), None);
        egui::ScrollArea::vertical().id_salt("history").min_scrolled_height(180.0).max_height(180.0).show(ui, |ui| {
            for (i, (file, date)) in self.history.iter().enumerate() {
                let item = Item {
                    name: convert::file_name(file),
                    full: file.display().to_string(),
                    date: Some(self.date(*date)),
                    picture: pictures[i].clone(),
                    video: true,
                    view: self.view_label(file),
                };
                let mut clicked = false;
                row(ui, i, None, item, &mut clicked, |ui| {
                    if ui.button(self.t(Msg::Play)).clicked() {
                        open = Some(file.clone());
                    }
                });
                if clicked {
                    open = Some(file.clone());
                }
            }
        });
        if let Some(path) = open {
            self.open(&path);
        }
    }

    fn details_list(&mut self, ui: &mut egui::Ui) {
        let label = self.t(Msg::Details);
        switch(ui, &mut self.details, label);
        if !self.details {
            return;
        }
        card(ui, |ui| {
            if self.log.is_empty() {
                ui.label(self.t(Msg::DetailsEmpty));
            }
            egui::ScrollArea::vertical().id_salt("log").min_scrolled_height(160.0).max_height(160.0).stick_to_bottom(true).show(ui, |ui| {
                for line in &self.log {
                    ui.add(egui::Label::new(line.text(self.lang)).wrap());
                }
            });
        });
    }

    fn show_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else { return };
        let lang = self.lang;
        if let Dialog::Photo { path, picture, failed } = &dialog {
            let mut close = false;
            let modal = egui::Modal::new(egui::Id::unique("photo")).show(ctx, |ui| {
                let room = ctx.content_rect().size() - egui::vec2(60.0, 140.0);
                ui.set_width(room.x.min(900.0));
                ui.add(egui::Label::new(convert::file_name(path)).truncate());
                ui.add_space(6.0);
                ui.vertical_centered(|ui| match picture {
                    Some(picture) => {
                        ui.add(egui::Image::new(picture).max_size(egui::vec2(ui.available_width(), room.y)));
                    }
                    None if *failed => {
                        ui.label(Msg::Damaged.text(lang));
                    }
                    None => {
                        ui.spinner();
                    }
                });
                ui.add_space(8.0);
                close = ui.add(egui::Button::new(Msg::Close.text(lang)).min_size(egui::vec2(90.0, 28.0))).clicked();
            });
            if !close && !modal.should_close() {
                self.dialog = Some(dialog);
            }
            return;
        }
        let (title, body) = match &dialog {
            Dialog::Info(title, body) => (title.clone(), body.clone()),
            Dialog::ConfirmDevice { target, .. } => (Msg::DeviceFoundTitle, Msg::DeviceFound {
                label: target.label.clone(),
                folder: target.video_folder.display().to_string(),
            }),
            Dialog::PickDevice { .. } => (Msg::PickTitle, Msg::Pick),
            Dialog::ConfirmCopy { folder, files } => (Msg::ConfirmCopyTitle, Msg::ConfirmCopy { n: files.len(), folder: folder.display().to_string(), other: files.iter().filter(|f| convert::other_size(f)).count() }),
            Dialog::ConfirmUpdate { version, .. } => (Msg::UpdateAvailableTitle, Msg::UpdateAvailable { latest: version.clone(), current: VERSION.into() }),
            Dialog::Photo { .. } => return,
            Dialog::AskSkip { name, reason, .. } => (Msg::AskSkipTitle, Msg::AskSkip { name: name.clone(), reason: Box::new(reason.clone()) }),
            Dialog::ConfirmStop => (Msg::ConfirmStopTitle, Msg::ConfirmStop(self.progress.0)),
            Dialog::ConfirmClose => (Msg::BusyTitle, if self.busy == Busy::Copying { Msg::BusyCopy } else { Msg::BusyConvert }),
        };
        let mut answer = None;
        let mut skip = None;
        egui::Modal::new(egui::Id::unique("dialog")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 60.0).min(440.0));
            ui.heading(title.text(lang));
            ui.add_space(6.0);
            ui.label(body.text(lang));
            if let Dialog::PickDevice { targets, choice, .. } = &mut dialog {
                for (i, target) in targets.iter().enumerate() {
                    ui.radio_value(choice, i, &target.label);
                }
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let mut button = |ui: &mut egui::Ui, text: Msg, value: bool| {
                    if ui.add(egui::Button::new(text.text(lang)).min_size(egui::vec2(90.0, 28.0))).clicked() {
                        answer = Some(value);
                    }
                };
                match &dialog {
                    Dialog::Info(..) => button(ui, Msg::Close, false),
                    Dialog::AskSkip { .. } => {
                        for (text, value) in [(Msg::Skip, convert::Answer::Skip), (Msg::SkipAll, convert::Answer::SkipAll), (Msg::Stop, convert::Answer::Stop)] {
                            if ui.add(egui::Button::new(text.text(lang)).min_size(egui::vec2(90.0, 28.0))).clicked() {
                                skip = Some(value);
                            }
                        }
                    }
                    Dialog::PickDevice { .. } => {
                        button(ui, Msg::Continue, true);
                        button(ui, Msg::Cancel, false);
                    }
                    _ => {
                        button(ui, Msg::Yes, true);
                        button(ui, Msg::No, false);
                    }
                }
            });
        });
        if let (Some(value), Dialog::AskSkip { reply, .. }) = (skip, &dialog) {
            let _ = reply.send(value);
            return;
        }
        match answer {
            None => self.dialog = Some(dialog),
            Some(false) => {}
            Some(true) => match dialog {
                Dialog::Info(..) | Dialog::Photo { .. } | Dialog::AskSkip { .. } => {}
                Dialog::ConfirmDevice { target, files } => self.check_target(target.video_folder, files),
                Dialog::PickDevice { mut targets, choice, files } => self.check_target(targets.swap_remove(choice).video_folder, files),
                Dialog::ConfirmCopy { folder, files } => self.start_copy(ctx, folder, files),
                Dialog::ConfirmUpdate { version, url, size, sha256 } => self.start_download(ctx, version, url, size, sha256),
                Dialog::ConfirmStop => self.stop(),
                Dialog::ConfirmClose => {
                    self.close_after = true;
                    self.cancel.store(true, Ordering::SeqCst);
                    self.status = Msg::StopRequested;
                }
            },
        }
    }
}

/// Time spent converting, without pauses, and when each file was done.
struct Clock {
    started: Instant,
    paused_since: Option<Instant>,
    paused: Duration,
    marks: VecDeque<(usize, Duration)>,
}

impl Clock {
    fn new() -> Self {
        Clock { started: Instant::now(), paused_since: None, paused: Duration::ZERO, marks: VecDeque::from([(0, Duration::ZERO)]) }
    }

    fn busy(&self) -> Duration {
        self.paused_since.unwrap_or_else(Instant::now).duration_since(self.started).saturating_sub(self.paused)
    }

    fn pause(&mut self, pause: bool) {
        if pause {
            self.paused_since.get_or_insert_with(Instant::now);
        } else if let Some(since) = self.paused_since.take() {
            self.paused += since.elapsed();
        }
    }

    fn mark(&mut self, done: usize) {
        self.marks.push_back((done, self.busy()));
        if self.marks.len() > 21 {
            self.marks.pop_front();
        }
    }

    /// Files per second over the last twenty, once there are enough to say something.
    fn per_second(&self) -> Option<f64> {
        let ((first, from), (last, to)) = (self.marks.front()?, self.marks.back()?);
        let seconds = to.saturating_sub(*from).as_secs_f64();
        (last - first >= 2 && seconds > 0.0).then(|| (last - first) as f64 / seconds)
    }
}

const BLUE: egui::Color32 = egui::Color32::from_rgb(36, 80, 184);
const GREY: egui::Color32 = egui::Color32::from_rgb(82, 91, 107);

fn card(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::NONE.fill(egui::Color32::WHITE).corner_radius(12).inner_margin(egui::Margin::symmetric(16, 12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        content(ui);
    });
}

fn heading(ui: &mut egui::Ui, text: String) {
    ui.label(egui::RichText::new(text).size(17.0).strong());
}

/// A section title with its buttons to the right, or below it in a narrow window.
fn section_header(ui: &mut egui::Ui, title: String, buttons: impl FnOnce(&mut egui::Ui)) {
    if ui.available_width() < 560.0 {
        heading(ui, title);
        ui.horizontal_wrapped(buttons);
    } else {
        ui.horizontal(|ui| {
            heading(ui, title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), buttons);
        });
    }
}

/// A button with a drawn arrow, so that it does not depend on the installed fonts.
fn arrow(ui: &mut egui::Ui, enabled: bool, down: bool, name: String) -> bool {
    let response = ui.add_enabled(enabled, egui::Button::new("").min_size(egui::vec2(24.0, 22.0)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name));
    let color = if enabled { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
    let (c, d) = (response.rect.center(), if down { 1.0 } else { -1.0 });
    let points = vec![c + egui::vec2(-5.0, -3.0 * d), c + egui::vec2(5.0, -3.0 * d), c + egui::vec2(0.0, 4.0 * d)];
    ui.painter().add(egui::Shape::convex_polygon(points, color, egui::Stroke::NONE));
    response.on_hover_text(name).clicked()
}

/// A small button to make a time longer or shorter.
fn step(ui: &mut egui::Ui, enabled: bool, sign: &str, name: String) -> bool {
    let response = ui.add_enabled(enabled, egui::Button::new(sign).min_size(egui::vec2(22.0, 22.0)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name));
    response.on_hover_text(name).clicked()
}

/// A button that opens and closes a part of the screen.
fn switch(ui: &mut egui::Ui, open: &mut bool, label: String) {
    if ui.add(egui::Button::new(label).selected(*open)).clicked() {
        *open = !*open;
    }
}

/// What one line of a list shows.
struct Item {
    name: String,
    full: String,
    date: Option<String>,
    picture: Option<egui::TextureHandle>,
    video: bool,
    view: String,
}

/// The small preview; pointing at it shows it larger, a click plays or enlarges it.
fn picture(ui: &mut egui::Ui, texture: Option<&egui::TextureHandle>, video: bool, label: &str) -> bool {
    let (area, response) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    match texture {
        Some(texture) => {
            egui::Image::new(texture).corner_radius(4).paint_at(ui, area);
        }
        None => {
            ui.painter().rect_filled(area, 4, egui::Color32::from_rgb(210, 216, 228));
        }
    }
    if video {
        ui.painter().circle_filled(area.center(), 10.0, egui::Color32::from_black_alpha(150));
        let c = area.center();
        let triangle = vec![c + egui::vec2(-3.5, -5.5), c + egui::vec2(6.0, 0.0), c + egui::vec2(-3.5, 5.5)];
        ui.painter().add(egui::Shape::convex_polygon(triangle, egui::Color32::WHITE, egui::Stroke::NONE));
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_ui(|ui| {
        if let Some(texture) = texture {
            ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(thumbs::SIZE as f32, thumbs::SIZE as f32)));
        }
        ui.label(label);
    });
    response.clicked()
}

/// A list line: preview, name and date on the left, `right` added from the right edge.
/// With `drag`, the line can be picked up by its name.
fn row(ui: &mut egui::Ui, index: usize, drag: Option<usize>, item: Item, clicked: &mut bool, right: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    let fill = if index.is_multiple_of(2) { egui::Color32::from_rgb(238, 242, 251) } else { egui::Color32::WHITE };
    egui::Frame::NONE.fill(fill).corner_radius(6).inner_margin(egui::Margin::symmetric(6, 3)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 42.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            right(ui);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let grip = drag.map(|_| {
                    let (grip, handle) = ui.allocate_exact_size(egui::vec2(10.0, 30.0), egui::Sense::drag());
                    for (x, y) in [(-2.5, -5.0), (2.5, -5.0), (-2.5, 0.0), (2.5, 0.0), (-2.5, 5.0), (2.5, 5.0)] {
                        ui.painter().circle_filled(grip.center() + egui::vec2(x, y), 1.5, GREY);
                    }
                    handle
                });
                *clicked = picture(ui, item.picture.as_ref(), item.video, &item.view);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_space(3.0);
                    let sense = if drag.is_some() { egui::Sense::drag() } else { egui::Sense::hover() };
                    let label = ui.add(egui::Label::new(item.name.as_str()).truncate().selectable(false).sense(sense))
                        .on_hover_text(&item.full);
                    if let Some(date) = &item.date {
                        ui.add(egui::Label::new(egui::RichText::new(date).size(11.0).color(GREY)).truncate());
                    }
                    let (Some(index), Some(handle)) = (drag, grip) else { return };
                    let source = handle | label;
                    source.dnd_set_drag_payload(index);
                    if source.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        if let Some(pointer) = ui.ctx().pointer_interact_pos() {
                            egui::Area::new(egui::Id::unique("dragged")).order(egui::Order::Tooltip)
                                .fixed_pos(pointer + egui::vec2(14.0, 0.0)).interactable(false)
                                .show(ui.ctx(), |ui| {
                                    egui::Frame::popup(ui.style()).show(ui, |ui| ui.add(egui::Label::new(item.name.as_str()).extend()));
                                });
                        }
                    } else if source.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                    }
                });
            });
        });
    }).response
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // File dialogs are opened here, where the window is known, so that they stay on top of it.
        match self.pick.take() {
            Some(Pick::Files) => self.pick_files(frame),
            Some(Pick::Output) => self.pick_output(frame),
            Some(Pick::Music) => self.pick_music(frame),
            None => {}
        }
        self.handle_window(ctx);
        self.poll(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.view(ui);
    }
}
