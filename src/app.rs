//! The window. Long-running work happens on worker threads that report through a channel.

use crate::convert;
use crate::i18n::{Lang, Msg};
use crate::{platform, update, usb};
use eframe::egui;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Copy)]
enum Pick {
    Files,
    Output,
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn title() -> String {
    format!("Crystal Ball Video Converter v{VERSION}")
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
            output: videos.clone().unwrap_or_else(std::env::temp_dir).join("CrystalBallVideoConverter"),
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
    ConfirmUpdate { version: String, url: String, size: u64 },
    ConfirmClose,
}

pub struct App {
    pub lang: Lang,
    folders: Folders,
    pub files: Vec<PathBuf>,
    selected: Option<usize>,
    manual_order: bool,
    pub output: String,
    pub fill: bool,
    pub combine: bool,
    pub busy: Busy,
    pub status: Msg,
    pub log: Vec<Msg>,
    progress: (usize, usize),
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
        App {
            lang,
            output: folders.output.display().to_string(),
            folders,
            files: Vec::new(),
            selected: None,
            manual_order: false,
            fill: false,
            combine: true,
            busy: Busy::Idle,
            status: Msg::Ready,
            log: Vec::new(),
            progress: (0, 0),
            cancel: Arc::new(AtomicBool::new(false)),
            close_after: false,
            allow_close: false,
            dialog: created.err().map(|e| Dialog::Info(Msg::OutputUnavailableTitle, Msg::FolderError(e.to_string()))),
            pick: None,
            sender,
            receiver,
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
        let mut added = 0;
        for path in paths {
            if !path.is_file() || !convert::is_video(&path) {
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
            self.selected = None;
        }
        self.status = Msg::Added { total: self.files.len(), added };
    }

    pub fn move_selected(&mut self, down: bool) {
        let Some(i) = self.selected else { return };
        let j = if down { i + 1 } else { i.wrapping_sub(1) };
        if j < self.files.len() {
            self.files.swap(i, j);
            self.selected = Some(j);
            self.manual_order = true;
        }
    }

    fn set_combine(&mut self) {
        if self.combine {
            self.manual_order = false;
            convert::sort_oldest_first(&mut self.files);
            self.selected = None;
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
            work(&send, &cancel);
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
        self.files.retain(|f| f.is_file());
        self.selected = None;
        if self.files.is_empty() {
            return self.info(Msg::NoSourcesTitle, Msg::NoSources);
        }
        if self.combine && !self.manual_order {
            convert::sort_oldest_first(&mut self.files);
        }
        let job = convert::Job {
            sources: self.files.clone(),
            destination,
            temp: self.folders.temp.clone(),
            fill: self.fill,
            combine: self.combine,
        };
        self.busy = Busy::Converting;
        self.cancel.store(false, Ordering::SeqCst);
        self.log.clear();
        self.progress = (0, job.sources.len() + usize::from(job.combine));
        self.spawn(ctx, move |send, cancel| {
            convert::process(&job, &tools, cancel, &|e| send(Worker::Convert(e)));
        });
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
        let files = usb::mp4_files(&source);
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

    fn start_download(&mut self, ctx: &egui::Context, version: String, url: String, size: u64) {
        self.busy = Busy::Updating;
        self.status = Msg::Downloading;
        let path = self.folders.temp.join(format!("CrystalBall-Setup-{version}.exe"));
        self.spawn(ctx, move |send, _| {
            let result = match update::download(&url, size, &path) {
                Ok(true) => Ok(path),
                Ok(false) => Err(Msg::DownloadIncomplete),
                Err(e) => Err(Msg::UpdateFailed(e)),
            };
            send(Worker::Downloaded(result));
        });
    }

    fn update_failed(&mut self, body: Msg) {
        self.status = Msg::UpdateFailedStatus;
        self.info(Msg::UpdateFailedTitle, body);
    }

    /// Handles everything the worker threads reported.
    pub fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.receiver.try_recv() {
            match event {
                Worker::Convert(convert::Event::Status(m)) | Worker::Copy(usb::Event::Status(m)) => {
                    if !self.cancel.load(Ordering::SeqCst) {
                        self.status = m;
                    }
                }
                Worker::Convert(convert::Event::Log(m)) | Worker::Copy(usb::Event::Log(m)) => self.log.push(m),
                Worker::Convert(convert::Event::Progress(p)) | Worker::Copy(usb::Event::Progress(p)) => self.progress.0 = p,
                Worker::Convert(convert::Event::Finished { ok, failed, cancelled }) => {
                    self.busy = Busy::Idle;
                    if cancelled {
                        self.status = Msg::CancelledStatus { ok, failed };
                        self.info(Msg::StoppedTitle, Msg::Stopped);
                    } else {
                        self.status = Msg::DoneStatus { ok, failed };
                        self.info(Msg::DoneTitle, Msg::Done { ok, failed });
                    }
                    self.finish_close(ctx);
                }
                Worker::Copy(usb::Event::Finished { ok, failed }) => {
                    self.busy = Busy::Idle;
                    self.status = Msg::CopyStatus { ok, failed };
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
                                Some((url, size)) => {
                                    self.dialog = Some(Dialog::ConfirmUpdate { version: release.version, url, size });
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
        } else if matches!(self.dialog, Some(Dialog::ConfirmClose)) {
            self.dialog = None;
        }
    }

    fn handle_window(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_close
            && matches!(self.busy, Busy::Converting | Busy::Copying)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !self.close_after {
                self.dialog = Some(Dialog::ConfirmClose);
            }
        }
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() && self.busy == Busy::Idle {
            self.add_files(dropped);
        }
    }

    fn button(&self, ui: &mut egui::Ui, enabled: bool, text: Msg) -> bool {
        ui.add_enabled(enabled, egui::Button::new(self.t(text)).min_size(egui::vec2(130.0, 32.0))).clicked()
    }

    fn pick_files(&mut self, frame: &eframe::Frame) {
        let mut dialog = rfd::FileDialog::new()
            .set_parent(frame)
            .set_title(self.t(Msg::SelectVideos))
            .add_filter(self.t(Msg::VideoFiles), &convert::EXTENSIONS)
            .add_filter(self.t(Msg::AllFiles), &["*"]);
        if let Some(videos) = self.folders.videos.as_ref().filter(|v| v.is_dir()) {
            dialog = dialog.set_directory(videos);
        }
        if let Some(files) = dialog.pick_files() {
            self.add_files(files);
        }
    }

    fn pick_output(&mut self, frame: &eframe::Frame) {
        let mut dialog = rfd::FileDialog::new().set_parent(frame).set_title(self.t(Msg::ChooseOutput));
        let current = PathBuf::from(self.output.trim());
        dialog = dialog.set_directory(if current.is_dir() { current } else { self.folders.output.clone() });
        if let Some(folder) = dialog.pick_folder() {
            self.output = folder.display().to_string();
        }
    }

    pub fn view(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let idle = self.busy == Busy::Idle;
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                if self.dialog.is_some() {
                    ui.disable();
                }
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(self.t(Msg::Title)).size(20.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let name = |l| if l == Lang::En { "English" } else { "Nederlands" };
                        let combo = egui::ComboBox::from_id_salt("language").selected_text(name(self.lang)).show_ui(ui, |ui| {
                            for lang in [Lang::Nl, Lang::En] {
                                ui.selectable_value(&mut self.lang, lang, name(lang));
                            }
                        });
                        let label = ui.label(if self.lang == Lang::En { "Language" } else { "Taal" });
                        combo.response.labelled_by(label.id);
                    });
                });
                ui.label(self.t(Msg::Intro));
                ui.add_space(4.0);
                ui.label(self.t(Msg::Selected));
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::both().id_salt("files").min_scrolled_height(110.0).max_height(110.0).auto_shrink(false).show(ui, |ui| {
                        for (i, file) in self.files.iter().enumerate() {
                            let text = egui::Button::selectable(self.selected == Some(i), file.display().to_string())
                                .wrap_mode(egui::TextWrapMode::Extend);
                            if ui.add(text).clicked() {
                                self.selected = Some(i);
                            }
                        }
                    });
                });
                ui.label(egui::RichText::new(self.t(Msg::DropHint)).weak());
                ui.horizontal(|ui| {
                    if self.button(ui, idle, Msg::AddVideos) {
                        self.pick = Some(Pick::Files);
                    }
                    if self.button(ui, idle, Msg::Clear) {
                        self.files.clear();
                        self.manual_order = false;
                        self.selected = None;
                        self.status = Msg::Cleared;
                    }
                    if self.button(ui, idle, Msg::Up) {
                        self.move_selected(false);
                    }
                    if self.button(ui, idle, Msg::Down) {
                        self.move_selected(true);
                    }
                });
                ui.add_space(4.0);
                let save_to = ui.label(self.t(Msg::SaveTo));
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 150.0).max(200.0);
                    ui.add_enabled(idle, egui::TextEdit::singleline(&mut self.output).desired_width(width))
                        .labelled_by(save_to.id);
                    if self.button(ui, idle, Msg::Browse) {
                        self.pick = Some(Pick::Output);
                    }
                });
                ui.add_space(4.0);
                ui.label(self.t(Msg::FitQuestion));
                ui.add_enabled_ui(idle, |ui| {
                    let (fit, fill, combine) = (self.t(Msg::Fit), self.t(Msg::Fill), self.t(Msg::Combine));
                    ui.radio_value(&mut self.fill, false, fit);
                    ui.radio_value(&mut self.fill, true, fill);
                    if ui.checkbox(&mut self.combine, combine).changed() {
                        self.set_combine();
                    }
                });
                ui.label(egui::RichText::new(self.t(Msg::OrderHint)).weak());
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if self.button(ui, idle, Msg::Start) {
                        self.start(&ctx);
                    }
                    if self.button(ui, idle, Msg::Copy) {
                        self.prepare_copy();
                    }
                    let stoppable = self.busy == Busy::Converting && !self.cancel.load(Ordering::SeqCst);
                    if self.button(ui, stoppable, Msg::Stop) {
                        self.stop();
                    }
                    if self.button(ui, idle, Msg::CheckUpdates) {
                        self.check_updates(&ctx);
                    }
                });
                let fraction = if self.progress.1 == 0 { 0.0 } else { self.progress.0 as f32 / self.progress.1 as f32 };
                ui.add(egui::ProgressBar::new(fraction));
                ui.label(self.t(self.status.clone()));
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical().id_salt("log").min_scrolled_height(120.0).max_height(120.0).auto_shrink(false).stick_to_bottom(true).show(ui, |ui| {
                        for line in &self.log {
                            ui.label(line.text(self.lang));
                        }
                    });
                });
            });
        });
        self.show_dialog(&ctx);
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
            Dialog::ConfirmCopy { folder, files } => (Msg::ConfirmCopyTitle, Msg::ConfirmCopy { n: files.len(), folder: folder.display().to_string() }),
            Dialog::ConfirmUpdate { version, .. } => (Msg::UpdateAvailableTitle, Msg::UpdateAvailable { latest: version.clone(), current: VERSION.into() }),
            Dialog::ConfirmClose => (Msg::BusyTitle, if self.busy == Busy::Copying { Msg::BusyCopy } else { Msg::BusyConvert }),
        };
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("dialog")).show(ctx, |ui| {
            ui.set_width(440.0);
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
        match answer {
            None => self.dialog = Some(dialog),
            Some(false) => {}
            Some(true) => match dialog {
                Dialog::Info(..) => {}
                Dialog::ConfirmDevice { target, files } => self.check_target(target.video_folder, files),
                Dialog::PickDevice { mut targets, choice, files } => self.check_target(targets.swap_remove(choice).video_folder, files),
                Dialog::ConfirmCopy { folder, files } => self.start_copy(ctx, folder, files),
                Dialog::ConfirmUpdate { version, url, size } => self.start_download(ctx, version, url, size),
                Dialog::ConfirmClose => {
                    self.close_after = true;
                    self.cancel.store(true, Ordering::SeqCst);
                    self.status = Msg::StopRequested;
                }
            },
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // File dialogs are opened here, where the window is known, so that they stay on top of it.
        match self.pick.take() {
            Some(Pick::Files) => self.pick_files(frame),
            Some(Pick::Output) => self.pick_output(frame),
            None => {}
        }
        self.handle_window(ctx);
        self.poll(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.view(ui);
    }
}
