//! Selection, player, sample and the settings that are kept between starts.

use super::*;
use crate::player::{self, Player, Request};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// What the video is for. Every start begins at the memory ball.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Purpose {
    #[default]
    Ball,
    Tv,
    Mobile,
    Other,
    Social,
}

/// A place to post to, with the size it asks for.
pub struct Platform {
    pub name: (&'static str, &'static str),
    pub size: (u32, u32),
    /// Longest video in seconds, where the platform has one that matters here.
    pub limit: Option<u32>,
    /// False where the platform names no best size itself and this is the usual one.
    pub own_advice: bool,
}

const fn platform(nl: &'static str, en: &'static str, size: (u32, u32), limit: Option<u32>, own_advice: bool) -> Platform {
    Platform { name: (nl, en), size, limit, own_advice }
}

/// Looked up in December 2026; Meta's sizes are those of its guide for advertisers.
pub const PLATFORMS: [Platform; 11] = [
    platform("YouTube", "YouTube", (1920, 1080), None, true),
    platform("YouTube Shorts", "YouTube Shorts", (1080, 1920), Some(180), false),
    platform("TikTok", "TikTok", (1080, 1920), None, false),
    platform("Instagram Reels", "Instagram Reels", (1080, 1920), None, false),
    platform("Instagram Story", "Instagram Story", (1080, 1920), None, false),
    platform("Instagram bericht", "Instagram post", (1080, 1350), None, false),
    platform("Facebook bericht", "Facebook post", (1440, 1800), None, true),
    platform("Facebook Reels en Story", "Facebook Reels and Story", (1440, 2560), None, true),
    platform("LinkedIn", "LinkedIn", (1080, 1350), None, true),
    platform("X (Twitter)", "X (Twitter)", (1920, 1080), Some(140), false),
    platform("WhatsApp-status", "WhatsApp status", (1080, 1920), None, false),
];

impl Purpose {
    pub fn sizes(self) -> &'static [(u32, u32)] {
        match self {
            Purpose::Ball => &[(480, 480)],
            Purpose::Tv => &[(1280, 720), (1920, 1080), (2560, 1440), (3840, 2160)],
            Purpose::Mobile => &[(1080, 1920), (1080, 1080), (1280, 720)],
            Purpose::Other | Purpose::Social => &convert::SIZES,
        }
    }
}

/// How the files are shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Shape {
    #[default]
    Auto,
    List,
    Grid,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TextSize {
    Small,
    #[default]
    Normal,
    Large,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub text: TextSize,
    pub shape: Shape,
    /// Width of the settings column; 0 until the user drags it.
    pub side: u32,
    /// Set when the user turned off looking for a new version at start.
    pub no_start_check: bool,
}

/// The list and what was done with it, so that closing the app loses nothing.
fn list_file(folders: &Folders) -> PathBuf {
    folders.temp.parent().unwrap_or(&folders.temp).join("list.json")
}

fn settings_file(folders: &Folders) -> PathBuf {
    folders.temp.parent().unwrap_or(&folders.temp).join("settings.json")
}

/// The saved settings; anything that cannot be read becomes the default.
pub fn load(folders: &Folders) -> (Settings, Option<Lang>) {
    let value: serde_json::Value = std::fs::read(settings_file(folders)).ok()
        .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let text = |key: &str| value.get(key).and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let settings = Settings {
        theme: match text("theme").as_str() { "light" => ThemeChoice::Light, "dark" => ThemeChoice::Dark, _ => ThemeChoice::System },
        // "large_text" is from before there were three sizes.
        text: match (text("text_size").as_str(), value.get("large_text").and_then(|v| v.as_bool())) {
            ("small", _) => TextSize::Small,
            ("large", _) | ("", Some(true)) => TextSize::Large,
            _ => TextSize::Normal,
        },
        no_start_check: !value.get("check_updates").and_then(|v| v.as_bool()).unwrap_or(true),
        side: value.get("side_width").and_then(|v| v.as_u64()).unwrap_or(0).min(4000) as u32,
        // "view" replaced "files" when the list became the usual view.
        shape: match (text("view").as_str(), text("files").as_str()) {
            ("auto", _) => Shape::Auto,
            ("pictures", _) | ("", "pictures") => Shape::Grid,
            _ => Shape::List,
        },
    };
    let lang = match text("language").as_str() { "en" => Some(Lang::En), "nl" => Some(Lang::Nl), _ => None };
    (settings, lang)
}

/// Passes the files of a second start to the app that is already open.
pub fn hand_over(folders: &Folders, files: &[PathBuf]) -> std::io::Result<()> {
    std::fs::create_dir_all(&folders.temp)?;
    let id = uuid::Uuid::new_v4().simple().to_string();
    let part = folders.temp.join(format!("handover-{id}.part"));
    let lines: Vec<String> = files.iter()
        .map(|f| std::path::absolute(f).unwrap_or_else(|_| f.clone()).to_string_lossy().into_owned())
        .collect();
    std::fs::write(&part, lines.join("\n"))?;
    // Renamed when complete, so that the other process never reads half a list.
    std::fs::rename(&part, folders.temp.join(format!("handover-{id}.txt")))
}

/// What second starts left behind; `None` when there was none.
fn handed_over(temp: &std::path::Path) -> Option<Vec<PathBuf>> {
    let mut found = None;
    for entry in std::fs::read_dir(temp).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name.starts_with("handover-") && name.ends_with(".txt")) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else { continue };
        if std::fs::remove_file(entry.path()).is_ok() {
            found.get_or_insert_with(Vec::new).extend(text.lines().map(PathBuf::from));
        }
    }
    found
}

/// File, length of a video, and width and height.
type Measured = (PathBuf, Option<f64>, Option<(u32, u32)>);

/// Asks FFprobe on one background thread how long and how large each file is.
pub(super) struct Meter {
    requests: std::sync::mpsc::Sender<PathBuf>,
    results: std::sync::mpsc::Receiver<Measured>,
    asked: std::collections::HashSet<PathBuf>,
}

/// Kilobits of sound per second in the videos that are made.
const SOUND: u32 = 128;

/// The list as it is now, and what will be made of it.
pub struct Totals {
    pub bytes_now: u64,
    /// Bytes and seconds of the result, once every video has been measured.
    pub result: Option<(u64, f64)>,
    pub measured: usize,
}

pub struct View {
    pub player: Player,
    pub texture: Option<egui::TextureHandle>,
}

impl App {
    pub(super) fn save_settings(&mut self) {
        let now = (self.settings, self.lang);
        if self.saved == Some(now) {
            return;
        }
        // Nothing is written before the user changes something.
        if self.saved.is_some() {
            let value = serde_json::json!({
                "theme": match now.0.theme { ThemeChoice::System => "system", ThemeChoice::Light => "light", ThemeChoice::Dark => "dark" },
                "text_size": match now.0.text { TextSize::Small => "small", TextSize::Normal => "normal", TextSize::Large => "large" },
                "side_width": now.0.side,
                "check_updates": !now.0.no_start_check,
                "view": match now.0.shape { Shape::Auto => "auto", Shape::List => "list", Shape::Grid => "pictures" },
                "language": if now.1 == Lang::En { "en" } else { "nl" },
            });
            let _ = std::fs::write(settings_file(&self.folders), value.to_string());
        }
        self.saved = Some(now);
    }

    pub fn select(&mut self, ctx: &egui::Context, file: PathBuf) {
        self.title_open = false;
        self.showing = None;
        self.details = false;
        self.selected = Some(file.clone());
        self.show_file(ctx, &file, false);
    }

    pub(super) fn deselect(&mut self) {
        self.selected = None;
        self.close_player();
    }

    pub(super) fn close_player(&mut self) {
        self.player = None;
    }

    pub(super) fn play(&mut self, ctx: &egui::Context, source: PathBuf, edit: convert::Edit, from: f64, until: Option<f64>, playing: bool) {
        self.player = None;
        let Some(tools) = self.folders.tools() else { return };
        let request = Request {
            ffmpeg: tools.ffmpeg,
            source,
            edit,
            fill: self.fill,
            shape: (self.format.width, self.format.height),
            from,
            until,
            playing,
        };
        let ctx = ctx.clone();
        self.player = Player::open(request, move || ctx.request_repaint()).map(|player| View { player, texture: None });
    }

    /// The chosen file as it will look: turned, and only the part that is kept.
    pub(super) fn show_file(&mut self, ctx: &egui::Context, file: &std::path::Path, playing: bool) {
        let edit = self.edits.get(file).copied().unwrap_or_default();
        let photo = convert::is_photo(file);
        self.play(ctx, file.to_path_buf(), edit, if photo { 0.0 } else { edit.start }, if photo { None } else { edit.end }, playing);
    }

    /// One picture at `position`, while a slider is moved. Not more often than five times a second.
    pub(super) fn scrub(&mut self, ctx: &egui::Context, file: PathBuf, edit: convert::Edit, position: f64) {
        if self.scrubbed.elapsed() < Duration::from_millis(200) {
            self.pending = Some((file, position));
            ctx.request_repaint_after(Duration::from_millis(200));
            return;
        }
        self.scrubbed = Instant::now();
        self.pending = None;
        self.play(ctx, file, edit, position, Some(position + 0.2), false);
    }

    /// Shows the last position of a slider that was moved faster than the pictures follow.
    pub(super) fn follow_slider(&mut self, ctx: &egui::Context) {
        let Some((file, position)) = self.pending.clone() else { return };
        if self.scrubbed.elapsed() >= Duration::from_millis(200) && self.selected.as_ref() == Some(&file) {
            let edit = self.edits.get(&file).copied().unwrap_or_default();
            self.scrub(ctx, file, edit, position);
        }
    }

    pub(super) fn toggle_play(&mut self, ctx: &egui::Context) {
        let Some(view) = &mut self.player else { return };
        if view.player.is_playing() {
            return view.player.pause(true);
        }
        let request = view.player.request.clone();
        // Paused halfway: go on. Finished or only looking at one picture: start again.
        if !view.player.ended() && view.player.position() > request.from + 0.05 {
            return view.player.pause(false);
        }
        match self.selected.clone().filter(|s| *s == request.source) {
            Some(file) => self.show_file(ctx, &file, true),
            None => self.play(ctx, request.source, Default::default(), 0.0, None, true),
        }
    }

    pub(super) fn show_video(&mut self, ctx: &egui::Context, video: PathBuf) {
        self.selected = None;
        self.title_open = false;
        self.details = false;
        self.play(ctx, video.clone(), Default::default(), 0.0, None, true);
        self.showing = Some(video);
    }

    pub(super) fn stop_showing(&mut self) {
        if self.showing.take().is_some() {
            self.close_player();
        }
    }

    /// Length of a video in seconds, asked once per file.
    pub(super) fn length(&mut self, file: &std::path::Path) -> Option<f64> {
        if let Some(known) = self.lengths.get(file) {
            return *known;
        }
        let length = self.folders.tools().and_then(|t| convert::length(&t, file));
        self.lengths.insert(file.to_path_buf(), length);
        length
    }

    /// A second start of the app comes here: show this window and take over its files.
    pub(super) fn receive_handover(&mut self, ctx: &egui::Context) {
        if !std::mem::replace(&mut self.listening, true) {
            let (temp, sender, ctx) = (self.folders.temp.clone(), self.sender.clone(), ctx.clone());
            std::thread::spawn(move || loop {
                if let Some(files) = handed_over(&temp) {
                    if sender.send(Worker::Handover(files)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
                std::thread::sleep(std::time::Duration::from_millis(400));
            });
        }
        // Files that arrived while the app was busy wait until it is done.
        if self.busy == Busy::Idle && !self.waiting.is_empty() {
            let files = std::mem::take(&mut self.waiting);
            self.stop_showing();
            self.add_files(files);
        }
    }

    /// Measures the files in the list, without holding up the window.
    pub(super) fn measure(&mut self, ctx: &egui::Context) {
        if let Some(meter) = &self.meter {
            for (file, length, dims) in meter.results.try_iter() {
                if !convert::is_photo(&file) {
                    self.lengths.insert(file.clone(), length);
                }
                self.dims.insert(file, dims);
            }
        }
        let wanted: Vec<PathBuf> = self.files.iter()
            .filter(|f| !self.dims.contains_key(*f))
            .filter(|f| self.meter.as_ref().is_none_or(|m| !m.asked.contains(*f)))
            .cloned().collect();
        if wanted.is_empty() {
            return;
        }
        if self.meter.is_none() {
            let Some(tools) = self.folders.tools().filter(|t| t.ffprobe.is_some()) else { return };
            let (requests, incoming) = std::sync::mpsc::channel::<PathBuf>();
            let (done, results) = std::sync::mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                for file in incoming {
                    let length = if convert::is_photo(&file) { None } else { convert::length(&tools, &file) };
                    let dims = convert::dimensions(&tools, &file);
                    if done.send((file, length, dims)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            });
            self.meter = Some(Meter { requests, results, asked: Default::default() });
        }
        if let Some(meter) = &mut self.meter {
            for file in wanted {
                meter.asked.insert(file.clone());
                let _ = meter.requests.send(file);
            }
        }
    }

    /// The size that suits the files in the list, once they have been measured.
    pub fn advice(&self) -> Option<(u32, u32)> {
        let known: Vec<_> = self.files.iter()
            .filter_map(|f| self.dims.get(f).copied().flatten().map(|(w, h)| (convert::is_photo(f), w, h)))
            .collect();
        convert::recommended(&known)
    }

    /// When every file has to be blown up to the chosen size, the largest of them.
    pub fn enlarged_from(&self) -> Option<(u32, u32)> {
        let known: Vec<_> = self.files.iter().filter_map(|f| self.dims.get(f).copied().flatten()).collect();
        let grows = |&(w, h): &(u32, u32)| (self.format.width as f32 / w as f32).min(self.format.height as f32 / h as f32) > 1.05;
        known.iter().all(grows).then(|| known.iter().copied().max_by_key(|&(w, h)| w as u64 * h as u64)).flatten()
    }

    /// Whether a higher quality is chosen for material that is not sharp itself.
    pub fn quality_wasted(&self) -> bool {
        let known: Vec<_> = self.files.iter().filter_map(|f| self.dims.get(f).copied().flatten()).collect();
        self.format.quality != convert::Quality::Normal && !known.is_empty() && known.iter().all(|&(w, h)| w.min(h) < 720)
    }

    /// The advice, put in terms of the chosen device.
    pub fn advised(&self) -> Option<(u32, u32)> {
        let found = self.advice()?;
        match self.purpose {
            Purpose::Ball => None,
            Purpose::Tv => Some(if found == (1080, 1920) { (1920, 1080) } else { found }),
            Purpose::Mobile => Some((1080, 1920)),
            Purpose::Other => Some(found),
            Purpose::Social => None,
        }
    }

    /// Choosing a device fills in what suits it. Titles, music and changes to files stay.
    pub fn set_purpose(&mut self, purpose: Purpose) {
        if purpose == self.purpose {
            return;
        }
        self.purpose = purpose;
        self.picked = false;
        let ((width, height), quality, fade, seconds) = match purpose {
            Purpose::Ball => ((480, 480), convert::Quality::Normal, false, 4),
            Purpose::Tv => ((1920, 1080), convert::Quality::High, true, 5),
            Purpose::Mobile => ((1080, 1920), convert::Quality::Normal, false, 3),
            Purpose::Other => ((1920, 1080), convert::Quality::Normal, false, 4),
            Purpose::Social => (PLATFORMS[self.platform].size, convert::Quality::High, false, 3),
        };
        self.format = convert::Output { width, height, quality };
        self.fill = false;
        // What was asked to be lively stays so.
        self.fade = fade || self.lively;
        self.photo_seconds = seconds;
    }

    pub fn set_platform(&mut self, index: usize) {
        self.platform = index.min(PLATFORMS.len() - 1);
        (self.format.width, self.format.height) = PLATFORMS[self.platform].size;
    }

    /// The size for a tv or phone follows the files, until the user picks one.
    pub(super) fn follow_advice(&mut self) {
        if self.picked || !matches!(self.purpose, Purpose::Tv | Purpose::Mobile) {
            return;
        }
        if let Some((width, height)) = self.advised() {
            (self.format.width, self.format.height) = (width, height);
        }
    }

    /// Asks before throwing away what was set up.
    pub(super) fn ask_new(&mut self) {
        if self.files.is_empty() && self.title.is_empty() && self.music.is_none() {
            self.new_video();
        } else {
            self.dialog = Some(Dialog::ConfirmNew);
        }
    }

    /// Everything about this video back to the start. No file is deleted or changed.
    pub(super) fn new_video(&mut self) {
        self.stop_showing();
        self.close_player();
        self.clear_list();
        self.music = None;
        self.music_volume = 30;
        self.video_volume = 100;
        self.music_fade_in = true;
        self.music_fade_out = true;
        self.music_repeat = true;
        self.title.clear();
        self.title_on_picture = false;
        self.title_picture = None;
        self.director = true;
        self.level = true;
        self.duck = true;
        self.style = Default::default();
        self.title_open = false;
        self.selected = None;
        self.selecting = false;
        self.search.clear();
        self.skipped.clear();
        self.log.clear();
        self.details = false;
        self.show_history = false;
        self.combine = true;
        self.purpose = Purpose::Ball;
        self.platform = 0;
        self.picked = false;
        self.format = convert::Output::BALL;
        self.fill = false;
        self.fade = false;
        self.lively = false;
        self.photo_seconds = convert::PHOTO_SECONDS;
        self.status = Msg::Ready;
    }

    /// How long a file lasts in the video; `None` while a video is still being measured.
    /// Where one file goes over into the next: within one moment they dissolve, after more than
    /// six hours the picture goes through black first. Empty when this is not asked for.
    pub fn dissolves(&self, sources: &[PathBuf]) -> Vec<bool> {
        if !self.director || !self.combine || sources.len() < 2 && self.title.trim().is_empty() {
            return Vec::new();
        }
        let date = |file: &PathBuf| self.files.iter().position(|f| f == file).and_then(|i| self.dates.get(i).copied().flatten());
        (0..sources.len()).map(|i| i > 0 && match (date(&sources[i - 1]), date(&sources[i])) {
            (Some(a), Some(b)) => a.duration_since(b).or_else(|_| b.duration_since(a)).is_ok_and(|gap| gap.as_secs() < 6 * 3600),
            _ => true,
        }).collect()
    }

    /// The seconds each file shares with what comes before it.
    pub fn overlaps(&self) -> Vec<f64> {
        let mut blend = self.dissolves(&self.files);
        if let Some(first) = blend.first_mut() {
            *first = !self.title.trim().is_empty();
        }
        (0..self.files.len()).map(|i| if blend.get(i) == Some(&true) { convert::BLEND } else { 0.0 }).collect()
    }

    pub fn part_seconds(&self, file: &std::path::Path) -> Option<f64> {
        if convert::is_photo(file) {
            return Some(f64::from(self.seconds(file)));
        }
        let length = self.lengths.get(file)?.unwrap_or(0.0);
        let edit = self.edits.get(file).copied().unwrap_or_default();
        Some((edit.end.unwrap_or(length).min(length) - edit.start).max(0.0) / edit.speed.factor())
    }

    pub fn totals(&self) -> Totals {
        let mut totals = Totals { bytes_now: 0, result: None, measured: 0 };
        let mut seconds = 0.0;
        for (file, shared) in self.files.iter().zip(self.overlaps()) {
            totals.bytes_now += self.sizes.get(file).copied().unwrap_or(0);
            if let Some(lasts) = self.part_seconds(file) {
                seconds += (lasts - shared).max(0.0);
                totals.measured += 1;
            }
        }
        if totals.measured == self.files.len() && seconds > 0.0 {
            let bytes = seconds * f64::from(self.format.bitrate() + SOUND) * 1000.0 / 8.0;
            totals.result = Some((bytes as u64, seconds));
        }
        totals
    }

    /// "950 MB" or "12,4 GB", as Windows counts.
    pub(super) fn size_text(&self, bytes: u64) -> String {
        let megabytes = bytes as f64 / 1_048_576.0;
        let text = if megabytes < 1000.0 {
            format!("{:.0} MB", megabytes.max(1.0))
        } else {
            format!("{:.1} GB", megabytes / 1024.0)
        };
        if self.lang == Lang::Nl { text.replace('.', ",") } else { text }
    }

    fn list_json(&self) -> String {
        let path = |p: &PathBuf| p.to_string_lossy().into_owned();
        let files: Vec<_> = self.files.iter().map(|file| {
            let edit = self.edits.get(file).copied().unwrap_or_default();
            serde_json::json!({
                "path": path(file), "turns": edit.turns, "start": edit.start, "end": edit.end,
                "mirror": edit.mirror, "tilt": edit.tilt, "light": edit.light, "mute": edit.mute,
                "speed": edit.speed.factor(),
                "seconds": self.own_seconds.get(file),
            })
        }).collect();
        serde_json::json!({
            "files": files, "own_order": self.manual_order, "photo_seconds": self.photo_seconds,
            "music": self.music.as_ref().map(path), "music_volume": self.music_volume, "video_volume": self.video_volume,
            "music_fade_in": self.music_fade_in, "music_fade_out": self.music_fade_out, "music_repeat": self.music_repeat,
            "title": self.title, "title_on_picture": self.title_on_picture, "fade": self.fade, "director": self.director, "level": self.level, "duck": self.duck, "style": self.style.key(), "title_picture": self.title_picture.as_ref().map(|p| p.to_string_lossy()), "lively": self.lively,
            "fill": self.fill, "combine": self.combine, "card_encoding": self.card_encode,
        }).to_string()
    }

    /// Brings back the list of the previous time. What cannot be read is left out.
    pub(super) fn restore_list(&mut self) {
        let value: serde_json::Value = std::fs::read(list_file(&self.folders)).ok()
            .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let number = |v: &serde_json::Value, or: u32| v.as_u64().map_or(or, |n| n.min(600) as u32);
        let flag = |v: &serde_json::Value, or: bool| v.as_bool().unwrap_or(or);
        for item in value["files"].as_array().into_iter().flatten() {
            let Some(file) = item["path"].as_str().map(PathBuf::from) else { continue };
            let edit = convert::Edit {
                turns: (number(&item["turns"], 0) % 4) as u8,
                start: item["start"].as_f64().unwrap_or(0.0).max(0.0),
                end: item["end"].as_f64(),
                mirror: flag(&item["mirror"], false),
                tilt: item["tilt"].as_i64().unwrap_or(0).clamp((-convert::TILT).into(), convert::TILT.into()) as i8,
                light: item["light"].as_i64().unwrap_or(0).clamp(-1, 1) as i8,
                mute: flag(&item["mute"], false),
                speed: match item["speed"].as_f64() {
                    Some(f) if f < 1.0 => convert::Speed::Slow,
                    Some(f) if f > 1.0 => convert::Speed::Fast,
                    _ => convert::Speed::Normal,
                },
            };
            if edit != Default::default() {
                self.edits.insert(file.clone(), edit);
            }
            if item["seconds"].is_u64() {
                self.own_seconds.insert(file.clone(), number(&item["seconds"], convert::PHOTO_SECONDS));
            }
            self.files.push(file);
        }
        self.manual_order = flag(&value["own_order"], false);
        self.photo_seconds = number(&value["photo_seconds"], self.photo_seconds);
        self.music = value["music"].as_str().map(PathBuf::from).filter(|m| m.is_file());
        self.music_volume = number(&value["music_volume"], self.music_volume);
        self.video_volume = number(&value["video_volume"], self.video_volume);
        self.music_fade_in = flag(&value["music_fade_in"], true);
        self.music_fade_out = flag(&value["music_fade_out"], true);
        self.music_repeat = flag(&value["music_repeat"], true);
        self.title = value["title"].as_str().unwrap_or_default().to_string();
        self.title_on_picture = flag(&value["title_on_picture"], false);
        self.fade = flag(&value["fade"], false);
        self.director = flag(&value["director"], true);
        self.level = flag(&value["level"], true);
        self.duck = flag(&value["duck"], true);
        self.style = convert::Style::from_key(value["style"].as_str().unwrap_or(""));
        self.title_picture = value["title_picture"].as_str().map(PathBuf::from);
        self.lively = flag(&value["lively"], false);
        self.fill = flag(&value["fill"], false);
        self.combine = flag(&value["combine"], true);
        self.card_encode = flag(&value["card_encoding"], true);
        self.list_changed();
        if !self.files.is_empty() {
            self.status = Msg::Restored(self.files.len());
        }
        self.stored = self.list_json();
    }

    /// Writes the list when it changed.
    pub fn keep_list(&mut self) {
        let text = self.list_json();
        if text == self.stored {
            return;
        }
        let file = list_file(&self.folders);
        let new = file.with_extension("new");
        // This is the app's own file; replacing it in one step never leaves half a list.
        if std::fs::write(&new, &text).and_then(|_| std::fs::rename(&new, &file)).is_ok() {
            self.stored = text;
        }
    }

    pub(super) fn keep_list_now_and_then(&mut self, ctx: &egui::Context) {
        if self.stored_at.elapsed() >= std::time::Duration::from_secs(1) {
            self.stored_at = Instant::now();
            self.keep_list();
        } else if ctx.input(|i| !i.events.is_empty()) {
            // Look once more when the user has stopped doing things.
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
    }

    pub(super) fn clear_list(&mut self) {
        self.files.clear();
        self.list_changed();
        self.manual_order = false;
        self.status = Msg::Cleared;
    }

    pub(super) fn remove_checked(&mut self) {
        let checked = std::mem::take(&mut self.checked);
        self.files.retain(|f| !checked.contains(f));
        self.selecting = false;
        self.list_changed();
        self.status = Msg::Added { total: self.files.len(), added: 0 };
    }

    /// A short video of the start, or of the title and the first file.
    pub(super) fn start_sample(&mut self, ctx: &egui::Context) {
        let Some(tools) = self.folders.tools() else {
            return self.info(Msg::FfmpegMissingTitle, Msg::FfmpegMissing);
        };
        self.stop_showing();
        self.close_player();
        player::forget_sample(&self.folders.temp);
        let job = self.job(self.folders.temp.clone());
        self.busy = Busy::Sampling;
        self.status = Msg::MakingSample;
        self.cancel.store(false, Ordering::SeqCst);
        self.spawn(ctx, move |send, cancel| {
            send(Worker::Sample(convert::sample(&job, &tools, cancel)));
        });
    }
}
