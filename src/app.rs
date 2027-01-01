//! The window. Long-running work happens on worker threads that report through a channel.

use crate::convert;
use crate::i18n::{Lang, Msg};
use crate::{platform, thumbs, update, usb};

mod screen;
mod state;
pub use screen::setup_style;
pub use state::{load, Platform, PLATFORMS, Purpose, Settings, Shape, TextSize, ThemeChoice, hand_over};
use eframe::egui;
use std::collections::{HashMap, HashSet, VecDeque};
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
    TitlePicture,
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn title() -> String {
    format!("MomentReel v{VERSION}")
}

pub fn window_icon() -> Option<egui::IconData> {
    // The .ico holds PNG or bitmap images; on Windows the icon embedded in the exe is used too.
    let data = include_bytes!("../assets/MomentReel.ico");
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

#[derive(Clone, Debug)]
pub struct Folders {
    pub temp: PathBuf,
    pub output: PathBuf,
    /// Default save folders of earlier versions. Their videos stay there and are still listed.
    pub old_outputs: Vec<PathBuf>,
    pub videos: Option<PathBuf>,
    pub install: PathBuf,
}

impl Folders {
    pub fn from_system() -> Self {
        let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let local = env("LOCALAPPDATA").unwrap_or_else(std::env::temp_dir);
        let videos = videos_folder();
        migrate(&local);
        Folders {
            temp: local.join("MomentReel").join("Temp"),
            output: videos.clone().unwrap_or_else(std::env::temp_dir).join("MomentReel"),
            old_outputs: videos.iter().flat_map(|v| ["Memory Ball Video Maker", "CrystalBallVideoConverter"].map(|n| v.join(n))).collect(),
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

/// Takes the settings over from the app data folder that earlier versions used, and clears what
/// they left behind there. A file that already exists in the new folder is never replaced.
pub fn migrate(local: &std::path::Path) {
    let old = local.join("CrystalBallVideoConverter");
    if !old.is_dir() {
        return;
    }
    let (from, to) = (old.join("settings.json"), local.join("MomentReel").join("settings.json"));
    if let Ok(settings) = std::fs::read(&from) {
        let _ = std::fs::create_dir_all(local.join("MomentReel"));
        if let Ok(mut file) = std::fs::File::create_new(&to) {
            if std::io::Write::write_all(&mut file, &settings).is_ok() {
                let _ = std::fs::remove_file(&from);
            }
        }
    }
    convert::clean_temp(&old.join("Temp"), Duration::from_secs(48 * 3600));
    // Both only succeed when nothing is left in them.
    let _ = std::fs::remove_dir(old.join("Temp"));
    let _ = std::fs::remove_dir(&old);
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
pub enum Order {
    Oldest,
    Newest,
    Name,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Busy {
    Idle,
    Converting,
    Copying,
    Updating,
    /// Making the short sample.
    Sampling,
}

enum Worker {
    Crashed,
    /// Whether a device with a VIDEO folder is connected.
    Device(bool),
    /// The app was started again, possibly with files.
    Handover(Vec<PathBuf>),
    Convert(convert::Event),
    Copy(usb::Event),
    Checked(Result<update::Release, String>),
    /// What the look at start found; nothing is said when it fails.
    Found(Result<update::Release, String>),
    Downloaded(Result<PathBuf, Msg>),
    Sample(Result<PathBuf, Msg>),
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
    ConfirmClear,
    ConfirmNew,
    /// Shows what was chosen before the video is made.
    ConfirmMake,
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
    pub music_fade_in: bool,
    pub music_fade_out: bool,
    pub music_repeat: bool,
    /// The length of the chosen song, asked once.
    song: Option<(PathBuf, Option<f64>)>,
    dates: Vec<Option<SystemTime>>,
    /// How each date is known, and which files break the order of date.
    pub sources: Vec<convert::DateSource>,
    pub odd: Vec<bool>,
    pub history: Vec<(PathBuf, SystemTime)>,
    history_folder: String,
    focused: bool,
    pub details: bool,
    manual_order: bool,
    pub output: String,
    pub fill: bool,
    /// Always the Crystal Ball format at start.
    pub format: convert::Output,
    pub purpose: Purpose,
    /// Which entry of `PLATFORMS` is meant when the video is for social media.
    pub platform: usize,
    /// Set when the user picked a size by hand, so that the advice leaves it alone.
    picked: bool,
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
    /// A newer version with a checksum, found at start.
    newer: Option<(String, update::Installer)>,
    /// Let the graphics card read the videos.
    pub gpu: bool,
    /// Let the graphics card make the video too.
    pub card_encode: bool,
    /// What makes the video now, when the card was asked for.
    made_by: Option<Msg>,
    watching: bool,
    clock: Clock,
    cancel: Arc<AtomicBool>,
    close_after: bool,
    allow_close: bool,
    pub dialog: Option<Dialog>,
    pick: Option<Pick>,
    sender: Sender<Worker>,
    receiver: Receiver<Worker>,
    pub settings: Settings,
    saved: Option<(Settings, Lang)>,
    /// Changes per file; the files themselves are never touched.
    pub edits: HashMap<PathBuf, convert::Edit>,
    /// Whether the extra changes are open in the edit panel.
    pub more_edits: bool,
    pub more_music: bool,
    pub fade: bool,
    /// The colour style of the video.
    pub style: convert::Style,
    /// The pixels of the previews, to show each style on one of them.
    pixels: HashMap<PathBuf, Vec<u8>>,
    styled: HashMap<(PathBuf, convert::Style), egui::TextureHandle>,
    /// Dissolve between pictures like a film director does; goes before `fade`.
    pub director: bool,
    /// Every video as loud as the others.
    pub level: bool,
    /// The music makes room for talking.
    pub duck: bool,
    /// The user's own picture behind the title.
    pub title_picture: Option<PathBuf>,
    /// Gentle transitions and photos that move.
    pub lively: bool,
    pub title: String,
    pub title_on_picture: bool,
    pub title_open: bool,
    /// The file whose own choices are shown.
    pub selected: Option<PathBuf>,
    /// A sample or earlier video in the player.
    pub showing: Option<PathBuf>,
    player: Option<state::View>,
    lengths: HashMap<PathBuf, Option<f64>>,
    /// Width and height as shown, by file.
    dims: HashMap<PathBuf, Option<(u32, u32)>>,
    /// Bytes per file in the list.
    sizes: HashMap<PathBuf, u64>,
    meter: Option<state::Meter>,
    /// Whether second starts of the app are being watched for.
    listening: bool,
    waiting: Vec<PathBuf>,
    /// The list as last written to disk.
    stored: String,
    stored_at: Instant,
    /// Files in the list that are not there (any more).
    missing: HashSet<PathBuf>,
    /// Names that could not be added the last time.
    skipped: Vec<String>,
    taskbar: platform::Taskbar,
    /// Whether something waited for the user or work was going on, in the previous frame.
    seen: (bool, bool),
    search: String,
    pub selecting: bool,
    pub checked: HashSet<PathBuf>,
    scrubbed: Instant,
    pending: Option<(PathBuf, f64)>,
}

impl App {
    pub fn new(lang: Lang, folders: Folders) -> Self {
        let (sender, receiver) = channel();
        let created = std::fs::create_dir_all(&folders.temp)
            .and_then(|_| std::fs::create_dir_all(&folders.output));
        convert::clean_temp(&folders.temp, Duration::from_secs(48 * 3600));
        let settings = load(&folders).0;
        let mut app = App {
            settings,
            saved: None,
            edits: HashMap::new(),
            more_edits: false,
            more_music: false,
            fade: false,
            style: Default::default(),
            pixels: HashMap::new(),
            styled: HashMap::new(),
            director: true,
            level: true,
            duck: true,
            title_picture: None,
            lively: false,
            title: String::new(),
            title_on_picture: false,
            title_open: false,
            selected: None,
            showing: None,
            player: None,
            lengths: HashMap::new(),
            dims: HashMap::new(),
            sizes: HashMap::new(),
            meter: None,
            listening: false,
            waiting: Vec::new(),
            stored: String::new(),
            stored_at: Instant::now(),
            missing: HashSet::new(),
            skipped: Vec::new(),
            taskbar: platform::Taskbar::Off,
            seen: (false, false),
            search: String::new(),
            selecting: false,
            checked: HashSet::new(),
            scrubbed: Instant::now(),
            pending: None,
            lang,
            output: folders.output.display().to_string(),
            folders,
            files: Vec::new(),
            photo_seconds: convert::PHOTO_SECONDS,
            own_seconds: HashMap::new(),
            music: None,
            music_volume: 30,
            video_volume: 100,
            music_fade_in: true,
            music_fade_out: true,
            music_repeat: true,
            song: None,
            dates: Vec::new(),
            sources: Vec::new(),
            odd: Vec::new(),
            history: Vec::new(),
            history_folder: String::new(),
            focused: true,
            details: false,
            manual_order: false,
            fill: false,
            format: convert::Output::BALL,
            purpose: Purpose::Ball,
            platform: 0,
            picked: false,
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
            newer: None,
            gpu: true,
            card_encode: true,
            made_by: None,
            watching: false,
            cancel: Arc::new(AtomicBool::new(false)),
            close_after: false,
            allow_close: false,
            dialog: created.err().map(|e| Dialog::Info(Msg::OutputUnavailableTitle, Msg::FolderError(e.to_string()))),
            pick: None,
            sender,
            receiver,
        };
        app.restore_list();
        app.refresh_history();
        app
    }

    /// MP4s in the save folder; with the default folder also those of earlier versions.
    fn saved_videos(&self) -> Vec<PathBuf> {
        let folder = std::path::Path::new(self.output.trim());
        let mut files = usb::mp4_files(folder);
        if folder == self.folders.output {
            files.extend(self.folders.old_outputs.iter().flat_map(|old| usb::mp4_files(old)));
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
        let moments = convert::moments(&self.files);
        self.dates = moments.iter().map(|m| m.map(|(date, _)| date)).collect();
        self.sources = moments.iter().map(|m| m.map_or(convert::DateSource::File, |(_, source)| source)).collect();
        self.odd = convert::out_of_order(&self.dates);
        self.missing = self.files.iter().filter(|f| !f.is_file()).cloned().collect();
        for file in &self.files {
            if !self.sizes.contains_key(file) {
                self.sizes.insert(file.clone(), std::fs::metadata(file).map(|m| m.len()).unwrap_or(0));
            }
        }
        self.own_seconds.retain(|path, _| self.files.contains(path));
        self.edits.retain(|path, _| self.files.contains(path));
        self.checked.retain(|path| self.files.contains(path));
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
        self.sort(Order::Oldest);
    }

    /// The order of the list is the order in the video.
    pub fn sort(&mut self, order: Order) {
        match order {
            Order::Oldest => convert::sort_oldest_first(&mut self.files),
            Order::Newest => {
                convert::sort_oldest_first(&mut self.files);
                self.files.reverse();
            }
            Order::Name => self.files.sort_by_cached_key(|f| convert::file_name(f).to_lowercase()),
        }
        // Oldest first is what happens by itself; anything else must be kept.
        self.manual_order = order != Order::Oldest;
        self.list_changed();
    }

    fn open(&mut self, path: &std::path::Path) {
        if let Err(e) = platform::shell_open(path) {
            self.dialog = Some(Dialog::Info(Msg::History, Msg::OpenFailed(e.to_string())));
            self.refresh_history();
        }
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
            if let Some(p) = &pixels {
                self.pixels.insert(path.clone(), p.to_vec());
            }
            let texture = pixels.map(|p| {
                let image = egui::ColorImage::from_rgba_unmultiplied([thumbs::SIZE; 2], &p);
                ctx.load_texture(path.display().to_string(), image, egui::TextureOptions::LINEAR)
            });
            self.previews.insert(path, texture);
        }
    }

    /// The preview of a file as it looks in this style.
    fn styled_preview(&mut self, ctx: &egui::Context, path: &std::path::Path, style: convert::Style) -> Option<egui::TextureHandle> {
        let plain = self.preview(ctx, path);
        if style == convert::Style::Original {
            return plain;
        }
        let key = (path.to_path_buf(), style);
        if let Some(known) = self.styled.get(&key) {
            return Some(known.clone());
        }
        let mut pixels = self.pixels.get(path)?.clone();
        style.apply(&mut pixels);
        let image = egui::ColorImage::from_rgba_unmultiplied([thumbs::SIZE; 2], &pixels);
        let texture = ctx.load_texture(format!("{} {}", path.display(), style.key()), image, egui::TextureOptions::LINEAR);
        self.styled.insert(key, texture.clone());
        Some(texture)
    }

    fn t(&self, message: Msg) -> String {
        message.text(self.lang)
    }

    fn info(&mut self, title: Msg, body: Msg) {
        self.dialog = Some(Dialog::Info(title, body));
    }

    pub fn add_files(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        let key = |p: &PathBuf| p.to_string_lossy().to_lowercase();
        let mut added = Vec::new();
        self.skipped.clear();
        for path in paths {
            // A dropped song becomes the background music.
            if path.is_file() && convert::is_music(&path) {
                self.set_music(path);
                continue;
            }
            if !path.is_file() || !(convert::is_video(&path) || convert::is_photo(&path)) {
                // Options on the command line are not files.
                self.skipped.push(convert::file_name(&path));
                continue;
            }
            let path = std::path::absolute(&path).unwrap_or(path);
            if self.files.iter().chain(&added).any(|f| key(f) == key(&path)) {
                continue;
            }
            added.push(path);
        }
        if self.combine && self.manual_order {
            // The user's order stays; new files go in at their date.
            convert::sort_oldest_first(&mut added);
            let all: Vec<PathBuf> = self.files.iter().chain(&added).cloned().collect();
            let mut dates: Vec<_> = convert::moments(&all).into_iter().map(|m| m.map(|(date, _)| date)).collect();
            let new_dates = dates.split_off(self.files.len());
            for (file, date) in added.iter().zip(new_dates) {
                let at = dates.iter().position(|d| *d > date).unwrap_or(dates.len());
                self.files.insert(at, file.clone());
                dates.insert(at, date);
            }
        } else {
            self.files.extend(added.iter().cloned());
            if self.combine && !added.is_empty() {
                convert::sort_oldest_first(&mut self.files);
            }
        }
        let added = added.len();
        self.list_changed();
        let skipped = self.skipped.len();
        if added == 0 && skipped == 0 && self.music.is_some() && matches!(self.status, Msg::MusicSet(_)) {
            return;
        }
        self.status = if skipped > 0 { Msg::Skipped(skipped) } else { Msg::Added { total: self.files.len(), added } };
    }

    /// A piece that comes with the app: made once and kept, so a saved list finds it again.
    pub fn use_tune(&mut self, index: usize) {
        let folder = self.folders.temp.with_file_name("music");
        match crate::tunes::file(&folder, index, self.lang == Lang::En) {
            Ok(path) => {
                self.close_player();
                self.set_music(path);
            }
            Err(e) => self.info(Msg::MusicTitle, Msg::MusicFailed(e.to_string())),
        }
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
        self.close_player();
        self.showing = None;
        self.selected = None;
        self.title_open = false;
        self.selecting = false;
        let job = self.job(destination);
        self.control = job.control.clone();
        self.clock = Clock::new();
        self.busy = Busy::Converting;
        self.cancel.store(false, Ordering::SeqCst);
        self.details = !missing.is_empty();
        self.log = missing;
        self.made_by = None;
        self.progress = (0, job.sources.len() + usize::from(job.combine));
        self.spawn(ctx, move |send, cancel| {
            convert::process(&job, &tools, cancel, &|e| send(Worker::Convert(e)));
        });
    }

    /// Everything the conversion needs to know about the current choices.
    fn job(&self, destination: PathBuf) -> convert::Job {
        // The sample of a single file shows that file.
        let sources = match self.selected.as_ref().filter(|_| !self.title_open) {
            Some(file) => vec![file.clone()],
            None => self.files.clone(),
        };
        convert::Job {
            music: self.music.clone().map(|path| convert::Music { path, volume: self.music_volume, video_volume: self.video_volume,
                fade_in: self.music_fade_in, fade_out: self.music_fade_out, repeat: self.music_repeat, duck: self.duck }),
            destination,
            temp: self.folders.temp.clone(),
            fill: self.fill,
            combine: self.combine,
            output: self.format,
            seconds: sources.iter().map(|f| self.seconds(f)).collect(),
            control: Default::default(),
            gpu: self.gpu,
            encoders: if self.card_encode { convert::CARD_ENCODERS.to_vec() } else { Vec::new() },
            card_fails_at: None,
            edits: sources.iter().map(|f| self.edits.get(f).copied().unwrap_or_default()).collect(),
            fade: self.fade || self.director,
            blend: self.dissolves(&sources),
            level: self.level,
            style: self.style,
            motion: self.lively,
            title: (self.combine && !self.title.trim().is_empty())
                .then(|| convert::Title { text: self.title.clone(), on_picture: self.title_on_picture, picture: self.title_picture.clone() }),
            limit: None,
            sources,
        }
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

    /// Looks for a newer version in the background, without getting in the way.
    pub fn look_for_update(&mut self, ctx: &egui::Context) {
        self.spawn(ctx, |send, _| send(Worker::Found(update::latest())));
    }

    /// Remembers the release when it is newer and can be installed.
    pub fn found_release(&mut self, release: update::Release) {
        let installer = release.installer.filter(|i| i.sha256.is_some());
        if update::is_newer(&release.version, VERSION) == Some(true) {
            self.newer = installer.map(|i| (release.version, i));
        }
    }

    pub fn newer_version(&self) -> Option<String> {
        self.newer.as_ref().map(|(version, _)| version.clone())
    }

    /// The same question as after checking by hand; nothing is downloaded before "yes".
    fn offer_update(&mut self) {
        if let Some((version, update::Installer { url, size, sha256: Some(sha256) })) = self.newer.clone() {
            self.dialog = Some(Dialog::ConfirmUpdate { version, url, size, sha256 });
        }
    }

    fn check_updates(&mut self, ctx: &egui::Context) {
        self.busy = Busy::Updating;
        self.status = Msg::CheckingUpdates;
        self.spawn(ctx, |send, _| send(Worker::Checked(update::latest())));
    }

    fn start_download(&mut self, ctx: &egui::Context, version: String, url: String, size: u64, sha256: String) {
        self.busy = Busy::Updating;
        self.status = Msg::Downloading;
        let path = self.folders.temp.join(format!("MomentReel-Setup-{version}.exe"));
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
        self.measure(ctx);
        self.receive_handover(ctx);
        self.watch_devices(ctx);
        self.follow_slider(ctx);
        while let Ok(event) = self.receiver.try_recv() {
            match event {
                Worker::Sample(result) => {
                    self.busy = Busy::Idle;
                    match result {
                        Ok(video) if !self.cancel.load(Ordering::SeqCst) => {
                            self.status = Msg::SampleReady;
                            self.show_video(ctx, video);
                        }
                        _ if self.cancel.load(Ordering::SeqCst) => self.status = Msg::Ready,
                        Err(e) => {
                            self.status = Msg::Ready;
                            self.info(Msg::SampleTitle, e);
                        }
                        Ok(_) => {}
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
                Worker::Convert(convert::Event::Encoder(m)) => self.made_by = Some(m),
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
                Worker::Found(result) => {
                    if let Ok(release) = result {
                        self.found_release(release);
                    }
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
                Worker::Handover(files) => {
                    self.waiting.extend(files.into_iter().filter(|f| f.is_file()));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    ctx.request_repaint();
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

    /// How far the work is, for the taskbar button.
    pub fn progress_shown(&self) -> platform::Taskbar {
        let (done, total) = (self.progress.0 as u64, self.progress.1.max(1) as u64);
        match self.busy {
            Busy::Idle => platform::Taskbar::Off,
            Busy::Converting if self.control.pause.load(Ordering::SeqCst) => platform::Taskbar::Paused(done, total),
            Busy::Converting | Busy::Copying => platform::Taskbar::Running(done, total),
            Busy::Updating | Busy::Sampling => platform::Taskbar::Waiting,
        }
    }

    /// Lets the taskbar button follow the work, and light up when a question or the end of the
    /// work waits in a window that is not in front.
    fn tell_taskbar(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let shown = self.progress_shown();
        if shown != self.taskbar {
            if let Ok(RawWindowHandle::Win32(window)) = frame.window_handle().map(|h| h.as_raw()) {
                platform::taskbar(window.hwnd.get(), shown);
                self.taskbar = shown;
            }
        }
        let now = (self.dialog.is_some(), matches!(self.busy, Busy::Converting | Busy::Copying));
        let attention = (now.0 && !self.seen.0) || (!now.1 && self.seen.1);
        self.seen = now;
        if attention && !ctx.input(|i| i.viewport().focused.unwrap_or(true)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational));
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
            self.stop_showing();
            self.add_files(dropped);
        }
    }

    fn date(&self, time: SystemTime) -> String {
        const NL: [&str; 12] = ["januari", "februari", "maart", "april", "mei", "juni", "juli", "augustus", "september", "oktober", "november", "december"];
        const EN: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        let local: chrono::DateTime<chrono::Local> = time.into();
        let months = if self.lang == Lang::Nl { NL } else { EN };
        format!("{} {} {}", local.day(), months[local.month0() as usize], local.year())
    }

    /// "Januari 2023".
    fn month(&self, time: SystemTime) -> String {
        let full = self.date(time);
        let text = full.split_once(' ').map_or(full.as_str(), |(_, rest)| rest);
        let mut letters = text.chars();
        letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
    }

    pub fn platform_name(&self, index: usize) -> String {
        let (nl, en) = PLATFORMS[index].name;
        if self.lang == Lang::Nl { nl } else { en }.to_string()
    }

    /// What will be made, line by line.
    fn summary(&self) -> Vec<(String, String)> {
        let purpose = match self.purpose {
            Purpose::Ball => "Memory ball".to_string(),
            Purpose::Tv => self.t(Msg::ForTv),
            Purpose::Mobile => self.t(Msg::ForPhone),
            Purpose::Other => self.t(Msg::ForOther),
            Purpose::Social => format!("Socials · {}", self.platform_name(self.platform)),
        };
        let quality = match self.format.quality {
            convert::Quality::Normal => Msg::QualityNormal,
            convert::Quality::High => Msg::ShortHigh,
            convert::Quality::Best => Msg::ShortBest,
        };
        let mut rows = vec![
            (self.t(Msg::Purpose), purpose),
            (self.t(Msg::SizeLabel), format!("{} × {}", self.format.width, self.format.height)),
            (self.t(Msg::QualityLabel), self.t(quality)),
            (self.t(Msg::Picture), self.t(if self.fill { Msg::Fill } else { Msg::Fit })),
            (self.t(Msg::Style), self.t(Msg::StyleName(self.style))),
            (self.t(Msg::Transition), self.t(if self.director { Msg::Director } else if self.fade { Msg::Gentle } else { Msg::None })),
        ];
        if self.files.iter().any(|f| convert::is_photo(f)) {
            rows.push((self.t(Msg::RowPhoto), self.t(Msg::Seconds(self.photo_seconds))));
        }
        let title = Some(self.title.trim()).filter(|t| self.combine && !t.is_empty());
        rows.push((self.t(Msg::RowTitle), title.map_or_else(|| self.t(Msg::None), str::to_string)));
        rows.push((self.t(Msg::RowMusic), self.music.as_ref().map_or_else(|| self.t(Msg::None), |m| convert::file_name(m))));
        rows.push((self.t(Msg::RowFiles), self.t(Msg::FilesAs { n: self.files.len(), one: self.combine })));
        if let Some((bytes, seconds)) = self.totals().result {
            let time = chrono::NaiveTime::from_num_seconds_from_midnight_opt(seconds.round() as u32 % 86_400, 0)
                .map(|t| t.format("%H:%M:%S").to_string()).unwrap_or_default();
            let time = time.strip_prefix("00:").unwrap_or(&time).to_string();
            rows.push((self.t(Msg::RowSize), format!("{time} · ± {}", self.size_text(bytes))));
        }
        rows.push((self.t(Msg::RowSave), self.output.clone()));
        rows
    }

    fn pick_files(&mut self, frame: &eframe::Frame) {
        let mut dialog = rfd::FileDialog::new()
            .set_parent(frame)
            .set_title(self.t(Msg::SelectVideos))
            .add_filter(self.t(Msg::VideoFiles), &[&convert::EXTENSIONS[..], &convert::PHOTO_EXTENSIONS[..]].concat())
            .add_filter(self.t(Msg::VideosOnly), &convert::EXTENSIONS)
            .add_filter(self.t(Msg::PhotosOnly), &convert::PHOTO_EXTENSIONS)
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

    fn pick_title_picture(&mut self, frame: &eframe::Frame) {
        let dialog = rfd::FileDialog::new()
            .set_parent(frame)
            .set_title(self.t(Msg::ChoosePicture))
            .add_filter(self.t(Msg::PhotoFiles), &convert::PHOTO_EXTENSIONS);
        if let Some(file) = dialog.pick_file() {
            self.title_picture = Some(file);
            self.title_on_picture = false;
        }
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

    fn show_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else { return };
        let lang = self.lang;
        let (title, body) = match &dialog {
            Dialog::Info(title, body) => (title.clone(), body.clone()),
            Dialog::ConfirmDevice { target, .. } => (Msg::DeviceFoundTitle, Msg::DeviceFound {
                label: target.label.clone(),
                folder: target.video_folder.display().to_string(),
            }),
            Dialog::PickDevice { .. } => (Msg::PickTitle, Msg::Pick),
            Dialog::ConfirmCopy { folder, files } => (Msg::ConfirmCopyTitle, Msg::ConfirmCopy { n: files.len(), folder: folder.display().to_string(), other: files.iter().filter(|f| convert::other_size(f)).count() }),
            Dialog::ConfirmUpdate { version, .. } => (Msg::UpdateAvailableTitle, Msg::UpdateAvailable { latest: version.clone(), current: VERSION.into() }),
            Dialog::AskSkip { name, reason, .. } => (Msg::AskSkipTitle, Msg::AskSkip { name: name.clone(), reason: Box::new(reason.clone()) }),
            Dialog::ConfirmClear => (Msg::ConfirmClearTitle, Msg::ConfirmClear(self.files.len())),
            Dialog::ConfirmNew => (Msg::ConfirmNewTitle, Msg::ConfirmNew),
            Dialog::ConfirmMake => (Msg::ConfirmMakeTitle, Msg::CheckChoices),
            Dialog::ConfirmStop => (Msg::ConfirmStopTitle, Msg::ConfirmStop(self.progress.0)),
            Dialog::ConfirmClose => (Msg::BusyTitle, if self.busy == Busy::Copying { Msg::BusyCopy } else { Msg::BusyConvert }),
        };
        let mut answer = None;
        let mut skip = None;
        let rows = if matches!(dialog, Dialog::ConfirmMake) { self.summary() } else { Vec::new() };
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
            if !rows.is_empty() {
                let height = (ctx.content_rect().height() - 190.0).max(120.0);
                egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
                    egui::Grid::new("summary").num_columns(2).striped(true).spacing([16.0, 6.0]).show(ui, |ui| {
                        for (name, value) in &rows {
                            ui.label(name);
                            ui.add(egui::Label::new(egui::RichText::new(value).strong()).wrap());
                            ui.end_row();
                        }
                    });
                });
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
                    Dialog::ConfirmMake => {
                        button(ui, Msg::Agree, true);
                        button(ui, Msg::Adjust, false);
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
                Dialog::Info(..) | Dialog::AskSkip { .. } => {}
                Dialog::ConfirmDevice { target, files } => self.check_target(target.video_folder, files),
                Dialog::PickDevice { mut targets, choice, files } => self.check_target(targets.swap_remove(choice).video_folder, files),
                Dialog::ConfirmCopy { folder, files } => self.start_copy(ctx, folder, files),
                Dialog::ConfirmUpdate { version, url, size, sha256 } => self.start_download(ctx, version, url, size, sha256),
                Dialog::ConfirmStop => self.stop(),
                Dialog::ConfirmClear => self.clear_list(),
                Dialog::ConfirmNew => self.new_video(),
                Dialog::ConfirmMake => self.start(ctx),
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

impl eframe::App for App {
    fn on_exit(&mut self) {
        self.keep_list();
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // File dialogs are opened here, where the window is known, so that they stay on top of it.
        match self.pick.take() {
            Some(Pick::Files) => self.pick_files(frame),
            Some(Pick::Output) => self.pick_output(frame),
            Some(Pick::Music) => self.pick_music(frame),
            Some(Pick::TitlePicture) => self.pick_title_picture(frame),
            None => {}
        }
        self.handle_window(ctx);
        self.poll(ctx);
        self.tell_taskbar(ctx, frame);
        self.keep_list_now_and_then(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.view(ui);
    }
}
