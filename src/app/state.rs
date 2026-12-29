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

/// How the files are shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Shape {
    #[default]
    Auto,
    List,
    Grid,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub big: bool,
    pub shape: Shape,
    /// Width of the settings column; 0 until the user drags it.
    pub side: u32,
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
        big: value.get("large_text").and_then(|v| v.as_bool()).unwrap_or(false),
        side: value.get("side_width").and_then(|v| v.as_u64()).unwrap_or(0).min(4000) as u32,
        shape: match text("files").as_str() { "list" => Shape::List, "pictures" => Shape::Grid, _ => Shape::Auto },
    };
    let lang = match text("language").as_str() { "en" => Some(Lang::En), "nl" => Some(Lang::Nl), _ => None };
    (settings, lang)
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
                "large_text": now.0.big,
                "side_width": now.0.side,
                "files": match now.0.shape { Shape::Auto => "auto", Shape::List => "list", Shape::Grid => "pictures" },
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
            turns: edit.turns,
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
