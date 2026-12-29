//! What the window looks like: the list on the left, the choices on the right.

use super::*;

/// The settings column: as narrow as it gets, and how much room the list always keeps.
const SIDE: f32 = 320.0;
const LIST: f32 = 400.0;
const ACCENT: egui::Color32 = egui::Color32::from_rgb(31, 95, 214);

fn dark(ui: &egui::Ui) -> bool {
    ui.visuals().dark_mode
}

/// Text that matters less, readable in both themes.
fn sub(ui: &egui::Ui) -> egui::Color32 {
    if dark(ui) { egui::Color32::from_rgb(176, 176, 182) } else { egui::Color32::from_rgb(91, 98, 112) }
}

fn link(ui: &egui::Ui) -> egui::Color32 {
    if dark(ui) { egui::Color32::from_rgb(122, 176, 255) } else { ACCENT }
}

fn danger(ui: &egui::Ui) -> egui::Color32 {
    if dark(ui) { egui::Color32::from_rgb(255, 138, 128) } else { egui::Color32::from_rgb(179, 38, 30) }
}

fn page(ui: &egui::Ui) -> egui::Color32 {
    if dark(ui) { egui::Color32::from_rgb(28, 28, 30) } else { egui::Color32::WHITE }
}

fn side_fill(ui: &egui::Ui) -> egui::Color32 {
    if dark(ui) { egui::Color32::from_rgb(44, 44, 46) } else { egui::Color32::from_rgb(245, 245, 247) }
}

fn selected_fill(ui: &egui::Ui) -> egui::Color32 {
    if dark(ui) { egui::Color32::from_rgb(35, 58, 99) } else { egui::Color32::from_rgb(232, 240, 254) }
}

pub fn setup_style(ctx: &egui::Context) {
    // Use the Windows UI font when it is there; otherwise egui's built-in font.
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("segoe".into(), Arc::new(egui::FontData::from_owned(bytes)));
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "segoe".into());
        ctx.set_fonts(fonts);
    }
    ctx.all_styles_mut(|style| {
        use egui::{FontId, TextStyle};
        style.text_styles.insert(TextStyle::Body, FontId::proportional(15.0));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(15.0));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(13.0));
        style.text_styles.insert(TextStyle::Heading, FontId::proportional(20.0));
        style.spacing.interact_size.y = 32.0;
        style.spacing.button_padding = egui::vec2(12.0, 5.0);
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.visuals.widgets.inactive.corner_radius = 8.into();
        style.visuals.widgets.hovered.corner_radius = 8.into();
        style.visuals.widgets.active.corner_radius = 8.into();
        // The chosen one in a row of choices, and text that is easy to read in both themes.
        style.visuals.selection.bg_fill = ACCENT;
        style.visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
        let text = if style.visuals.dark_mode { egui::Color32::from_rgb(235, 235, 240) } else { egui::Color32::from_rgb(29, 29, 31) };
        if !style.visuals.dark_mode {
            style.visuals.extreme_bg_color = egui::Color32::from_rgb(236, 236, 240);
        }
        style.visuals.widgets.noninteractive.fg_stroke.color = text;
        style.visuals.widgets.inactive.fg_stroke.color = text;
    });
}

fn small(ui: &mut egui::Ui, text: String) {
    let color = sub(ui);
    ui.add(egui::Label::new(egui::RichText::new(text).small().color(color)).wrap());
}

fn title_text(ui: &mut egui::Ui, text: String) {
    ui.add(egui::Label::new(egui::RichText::new(text).size(17.0).strong()).wrap());
}

fn wide(ui: &mut egui::Ui, enabled: bool, text: String, primary: bool) -> egui::Response {
    let height = if primary { 44.0 } else { 34.0 };
    let mut label = egui::RichText::new(text);
    if primary {
        label = label.color(egui::Color32::WHITE).strong().size(16.0);
    }
    let mut button = egui::Button::new(label).min_size(egui::vec2(ui.available_width(), height)).wrap();
    if primary {
        button = button.fill(ACCENT);
    }
    ui.add_enabled(enabled, button)
}

fn text_button(ui: &mut egui::Ui, text: String, color: egui::Color32) -> bool {
    ui.add(egui::Button::new(egui::RichText::new(text).color(color)).frame(false)).clicked()
}

/// Two or more choices next to each other; returns the one that was clicked.
fn segments<T: PartialEq + Copy>(ui: &mut egui::Ui, current: T, choices: &[(T, String)]) -> Option<T> {
    let mut chosen = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (value, text) in choices {
            if ui.add(egui::Button::new(text.as_str()).selected(*value == current)).clicked() {
                chosen = Some(*value);
            }
        }
    });
    chosen
}

/// One line of the settings: what it is on top, the choices under it.
fn setting<T: PartialEq + Copy>(ui: &mut egui::Ui, name: String, current: T, choices: &[(T, String)]) -> Option<T> {
    ui.label(egui::RichText::new(name).strong());
    let chosen = segments(ui, current, choices);
    ui.add_space(4.0);
    chosen
}

fn clock(seconds: f64) -> String {
    let tenths = (seconds.max(0.0) * 10.0).round() as u64;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

/// A button with a drawn arrow, so that it does not depend on the installed fonts.
fn step(ui: &mut egui::Ui, enabled: bool, sign: &str, name: String) -> bool {
    let response = ui.add_enabled(enabled, egui::Button::new(sign).min_size(egui::vec2(32.0, 32.0)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name));
    response.on_hover_text(name).clicked()
}

/// What one line of a list shows.
struct Item {
    name: String,
    full: String,
    note: String,
    picture: Option<egui::TextureHandle>,
    video: bool,
}

fn thumbnail(ui: &mut egui::Ui, texture: Option<&egui::TextureHandle>, video: bool, size: f32, sense: egui::Sense) -> egui::Response {
    let (area, response) = ui.allocate_exact_size(egui::vec2(size, size), sense);
    match texture {
        Some(texture) => {
            egui::Image::new(texture).corner_radius(6).paint_at(ui, area);
        }
        None => {
            let fill = if dark(ui) { egui::Color32::from_rgb(72, 72, 76) } else { egui::Color32::from_rgb(210, 216, 228) };
            ui.painter().rect_filled(area, 6, fill);
        }
    }
    if video {
        let c = area.center();
        ui.painter().circle_filled(c, 10.0, egui::Color32::from_black_alpha(150));
        let triangle = vec![c + egui::vec2(-3.5, -5.5), c + egui::vec2(6.0, 0.0), c + egui::vec2(-3.5, 5.5)];
        ui.painter().add(egui::Shape::convex_polygon(triangle, egui::Color32::WHITE, egui::Stroke::NONE));
    }
    response
}

/// A list line. With `drag`, it can be picked up and moved.
fn row(ui: &mut egui::Ui, drag: Option<usize>, selected: bool, item: Item, clicked: &mut bool, check: Option<&mut bool>) -> egui::Response {
    let fill = if selected { selected_fill(ui) } else { egui::Color32::TRANSPARENT };
    egui::Frame::NONE.fill(fill).corner_radius(8).inner_margin(egui::Margin::symmetric(6, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.set_height(40.0);
            if let Some(check) = check {
                let response = ui.checkbox(check, "");
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::CheckBox, true, &item.name));
            }
            let grip = drag.map(|_| {
                let (grip, handle) = ui.allocate_exact_size(egui::vec2(10.0, 32.0), egui::Sense::drag());
                let color = sub(ui);
                for (x, y) in [(-2.5, -5.0), (2.5, -5.0), (-2.5, 0.0), (2.5, 0.0), (-2.5, 5.0), (2.5, 5.0)] {
                    ui.painter().circle_filled(grip.center() + egui::vec2(x, y), 1.5, color);
                }
                handle
            });
            *clicked |= thumbnail(ui, item.picture.as_ref(), item.video, 40.0, egui::Sense::click()).clicked();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let color = sub(ui);
                ui.label(egui::RichText::new(&item.note).small().color(color));
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let sense = if drag.is_some() { egui::Sense::click_and_drag() } else { egui::Sense::click() };
                    let label = ui.add(egui::Label::new(item.name.as_str()).truncate().selectable(false).sense(sense))
                        .on_hover_text(&item.full);
                    *clicked |= label.clicked();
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
                    }
                });
            });
        });
    }).response
}

impl App {
    pub fn view(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.apply_settings(&ctx);
        // Files may have been removed or added outside the app.
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if (focused && !self.focused) || self.history_folder != self.output {
            self.refresh_history();
        }
        self.focused = focused;
        if self.selected.as_ref().is_some_and(|s| !self.files.contains(s)) {
            self.deselect();
        }
        let frame = egui::Frame::NONE.fill(page(ui)).inner_margin(egui::Margin::same(16));
        let side = egui::Frame::NONE.fill(side_fill(ui)).inner_margin(egui::Margin::same(16));
        if ctx.content_rect().width() >= 700.0 {
            // The line between the list and the settings can be dragged.
            let widest = (ctx.content_rect().width() - LIST).max(SIDE);
            let shown = egui::Panel::right("side").resizable(true).default_size((self.settings.side as f32).clamp(SIDE, widest))
                .size_range(SIDE..=widest).frame(side).show(ui, |ui| {
                if self.dialog.is_some() {
                    ui.disable();
                }
                ui.set_width(ui.available_width());
                self.controls(ui, &ctx);
                egui::Panel::bottom("actions").frame(egui::Frame::NONE.inner_margin(egui::Margin { top: 8, ..Default::default() })).show(ui, |ui| {
                    self.actions(ui, &ctx);
                });
                egui::ScrollArea::vertical().id_salt("choices").auto_shrink(false).show(ui, |ui| self.choices(ui, &ctx));
            });
            // Kept for the next start, once the mouse button is released.
            if !ctx.input(|i| i.pointer.any_down()) {
                let width = shown.response.rect.width().round() as u32;
                // A window that was made smaller for a moment does not change what was chosen.
                let chosen = (self.settings.side as f32).max(SIDE).round() as u32;
                if width != chosen && width < widest.round() as u32 {
                    self.settings.side = width;
                }
            }
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                if self.dialog.is_some() {
                    ui.disable();
                }
                self.list_side(ui, true);
            });
        } else {
            // A narrow window: one column, the main buttons stay in view.
            egui::Panel::bottom("actions").frame(side).show(ui, |ui| {
                if self.dialog.is_some() {
                    ui.disable();
                }
                self.actions(ui, &ctx);
            });
            egui::CentralPanel::default().frame(frame).show(ui, |ui| {
                if self.dialog.is_some() {
                    ui.disable();
                }
                egui::ScrollArea::vertical().id_salt("page").auto_shrink(false).show(ui, |ui| {
                    self.controls(ui, &ctx);
                    // What is being edited comes first, so that it is in view.
                    if self.selected.is_some() || self.title_open {
                        self.choices(ui, &ctx);
                        self.list_side(ui, false);
                    } else {
                        self.list_side(ui, false);
                        ui.separator();
                        self.choices(ui, &ctx);
                    }
                });
            });
        }
        self.drop_overlay(&ctx);
        self.show_dialog(&ctx);
    }

    /// Theme and text size, saved between starts.
    fn apply_settings(&mut self, ctx: &egui::Context) {
        ctx.set_theme(match self.settings.theme {
            ThemeChoice::System => egui::ThemePreference::System,
            ThemeChoice::Light => egui::ThemePreference::Light,
            ThemeChoice::Dark => egui::ThemePreference::Dark,
        });
        let zoom = if self.settings.big { 1.2 } else { 1.0 };
        if (ctx.zoom_factor() - zoom).abs() > 0.01 {
            ctx.set_zoom_factor(zoom);
        }
        self.save_settings();
    }

    fn controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal_wrapped(|ui| {
            ui.menu_button(self.t(Msg::View), |ui| {
                ui.set_min_width(280.0);
                let choices = [(ThemeChoice::System, self.t(Msg::LikeWindows)), (ThemeChoice::Light, self.t(Msg::Light)), (ThemeChoice::Dark, self.t(Msg::Dark))];
                if let Some(v) = setting(ui, self.t(Msg::Colour), self.settings.theme, &choices) {
                    self.settings.theme = v;
                }
                let choices = [(false, self.t(Msg::QualityNormal)), (true, self.t(Msg::Large))];
                if let Some(v) = setting(ui, self.t(Msg::TextSize), self.settings.big, &choices) {
                    self.settings.big = v;
                }
                let choices = [(Shape::Auto, self.t(Msg::Automatic)), (Shape::List, self.t(Msg::AsList)), (Shape::Grid, self.t(Msg::AsPictures))];
                if let Some(v) = setting(ui, self.t(Msg::ShowFiles), self.settings.shape, &choices) {
                    self.settings.shape = v;
                }
            });
            let name = |l| if l == Lang::En { "English" } else { "Nederlands" };
            let label = self.t(Msg::Language);
            let combo = egui::ComboBox::from_id_salt("language").selected_text(name(self.lang)).width(100.0).show_ui(ui, |ui| {
                for lang in [Lang::Nl, Lang::En] {
                    ui.selectable_value(&mut self.lang, lang, name(lang));
                }
            });
            combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &label));
            ui.menu_button(self.t(Msg::Help), |ui| {
                if ui.add_enabled(self.busy == Busy::Idle, egui::Button::new(self.t(Msg::CheckUpdates))).clicked() {
                    self.check_updates(ctx);
                    ui.close();
                }
                if ui.button(self.t(Msg::Details)).clicked() {
                    self.details = !self.details;
                    ui.close();
                }
                if ui.button(self.t(Msg::OpenFolder)).clicked() {
                    self.open(&PathBuf::from(self.output.trim()));
                    ui.close();
                }
            });
        });
        ui.add_space(4.0);
    }

    /// The right side: the choices for the whole video, or for the file that was clicked.
    fn choices(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let idle = self.busy == Busy::Idle;
        if self.details {
            title_text(ui, self.t(Msg::Details));
            if self.log.is_empty() {
                ui.label(self.t(Msg::DetailsEmpty));
            }
            for line in &self.log {
                ui.add(egui::Label::new(line.text(self.lang)).wrap());
            }
            if ui.button(self.t(Msg::Back)).clicked() {
                self.details = false;
            }
            return;
        }
        if self.showing.is_some() {
            return self.showing_panel(ui);
        }
        ui.add_enabled_ui(idle, |ui| {
            if self.title_open {
                self.title_panel(ui);
            } else if let Some(file) = self.selected.clone() {
                self.file_panel(ui, ctx, file);
            } else {
                self.main_panel(ui, ctx);
            }
        });
    }

    fn main_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        title_text(ui, self.t(Msg::YourVideo));
        // The sizes most people need; the others are under more settings.
        let choices = [((480, 480), "Memory ball".to_string()), ((1920, 1080), self.t(Msg::ForTv)), ((1080, 1920), self.t(Msg::ForPhone))];
        if let Some((w, h)) = setting(ui, self.t(Msg::Purpose), (self.format.width, self.format.height), &choices) {
            (self.format.width, self.format.height) = (w, h);
        }
        let choices = [(false, self.t(Msg::Fit)), (true, self.t(Msg::Fill))];
        if let Some(v) = setting(ui, self.t(Msg::Picture), self.fill, &choices) {
            self.fill = v;
        }
        if self.fill {
            small(ui, self.t(Msg::FillHint));
        }
        let choices = [(false, self.t(Msg::None)), (true, self.t(Msg::Gentle))];
        if let Some(v) = setting(ui, self.t(Msg::Transition), self.fade, &choices) {
            self.fade = v;
        }
        if self.combine {
            ui.label(egui::RichText::new(self.t(Msg::OpeningTitle)).strong());
            let text = if self.title.trim().is_empty() { self.t(Msg::AddTitle) } else { self.title.trim().to_string() };
            if ui.add(egui::Button::new(text).wrap()).clicked() {
                self.close_player();
                self.title_open = true;
            }
            ui.add_space(4.0);
        }
        self.music_part(ui, ctx);
        let combine = self.t(Msg::Combine);
        if ui.checkbox(&mut self.combine, combine).changed() {
            self.set_combine();
        }
        if self.files.iter().any(|f| convert::is_photo(f)) {
            ui.horizontal_wrapped(|ui| {
                ui.label(self.t(Msg::PhotoTime));
                let range = convert::PHOTO_SECONDS_RANGE;
                if step(ui, self.photo_seconds > *range.start(), "-", self.t(Msg::AllShorter)) {
                    self.photo_seconds -= 1;
                }
                ui.label(self.t(Msg::Seconds(self.photo_seconds)));
                if step(ui, self.photo_seconds < *range.end(), "+", self.t(Msg::AllLonger)) {
                    self.photo_seconds += 1;
                }
            });
        }
        let label = self.t(Msg::MoreSettings);
        if ui.add(egui::Button::new(label).selected(self.more_settings)).clicked() {
            self.more_settings = !self.more_settings;
        }
        if self.more_settings {
            self.more(ui);
        }
        if self.format != convert::Output::BALL {
            let color = if dark(ui) { egui::Color32::from_rgb(255, 196, 120) } else { egui::Color32::from_rgb(154, 82, 0) };
            ui.add(egui::Label::new(egui::RichText::new(self.t(Msg::FormatOther)).color(color)).wrap());
            if ui.button(self.t(Msg::BackToBall)).clicked() {
                self.format = convert::Output::BALL;
            }
        }
    }

    fn more(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let quality = |q| match q {
            convert::Quality::Normal => Msg::QualityNormal,
            convert::Quality::High => Msg::QualityHigh,
            convert::Quality::Best => Msg::QualityBest,
        };
        ui.label(Msg::SizeLabel.text(lang));
        let combo = egui::ComboBox::from_id_salt("size").selected_text(Msg::SizeName(self.format.width, self.format.height).text(lang))
            .width(240.0).show_ui(ui, |ui| {
                for (w, h) in convert::SIZES {
                    let chosen = (self.format.width, self.format.height) == (w, h);
                    if ui.selectable_label(chosen, Msg::SizeName(w, h).text(lang)).clicked() {
                        (self.format.width, self.format.height) = (w, h);
                    }
                }
            });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, Msg::SizeLabel.text(lang)));
        ui.label(Msg::QualityLabel.text(lang));
        let combo = egui::ComboBox::from_id_salt("quality").selected_text(quality(self.format.quality).text(lang))
            .width(240.0).show_ui(ui, |ui| {
                for q in [convert::Quality::Normal, convert::Quality::High, convert::Quality::Best] {
                    ui.selectable_value(&mut self.format.quality, q, quality(q).text(lang));
                }
            });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, Msg::QualityLabel.text(lang)));
        ui.label(Msg::SaveTo.text(lang));
        small(ui, self.output.clone());
        if ui.button(Msg::Change.text(lang)).clicked() {
            self.pick = Some(Pick::Output);
        }
        let (label, hint) = (self.t(Msg::UseGpu), self.t(Msg::GpuHint));
        ui.checkbox(&mut self.gpu, label);
        small(ui, hint);
        let (label, hint) = (self.t(Msg::CardEncode), self.t(Msg::CardEncodeHint));
        ui.checkbox(&mut self.card_encode, label);
        small(ui, hint);
    }

    fn music_part(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(egui::RichText::new(self.t(Msg::Music)).strong());
        let Some(music) = self.music.clone() else {
            if ui.button(self.t(Msg::ChooseMusic)).clicked() {
                self.pick = Some(Pick::Music);
            }
            ui.add_space(4.0);
            return;
        };
        ui.add(egui::Label::new(convert::file_name(&music)).truncate()).on_hover_text(music.display().to_string());
        let listening = self.player.as_ref().is_some_and(|p| p.player.request.source == music);
        ui.horizontal_wrapped(|ui| {
            if ui.button(self.t(if listening { Msg::Pause } else { Msg::Listen })).clicked() {
                if listening {
                    self.close_player();
                } else {
                    self.play(ctx, music.clone(), Default::default(), 0.0, None, true);
                }
            }
            if ui.button(self.t(Msg::ChooseMusic)).clicked() {
                self.pick = Some(Pick::Music);
            }
            if ui.button(self.t(Msg::RemoveMusic)).clicked() {
                self.music = None;
                self.close_player();
            }
        });
        if listening {
            // The clock of a song runs while this part is drawn.
            if let Some(view) = &mut self.player {
                view.player.frame();
                if let Some(wait) = view.player.next() {
                    ui.ctx().request_repaint_after(wait);
                }
            }
        }
        let (music_label, video_label) = (self.t(Msg::MusicVolume), self.t(Msg::VideoVolume));
        ui.label(music_label);
        ui.add(egui::Slider::new(&mut self.music_volume, 0..=100).suffix("%"));
        ui.label(video_label);
        ui.add(egui::Slider::new(&mut self.video_volume, 0..=100).suffix("%"));
        small(ui, self.t(Msg::MusicHint));
    }

    /// The picture of the player with play and pause under it.
    fn player_view(&mut self, ui: &mut egui::Ui) {
        // As wide as the column, in the shape of the video, but never more than half the window high.
        let width = ui.available_width();
        let shape = self.player.as_ref().map_or(1.5, |v| {
            let (w, h) = v.player.request.size();
            w as f32 / h as f32
        });
        let height = (width / shape).min(ui.ctx().content_rect().height() * 0.5).max(200.0);
        let (area, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
        ui.painter().rect_filled(area, 12, egui::Color32::BLACK);
        let Some(view) = &mut self.player else { return };
        if let Some(pixels) = view.player.frame() {
            let (w, h) = view.player.request.size();
            let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels);
            match &mut view.texture {
                Some(texture) => texture.set(image, egui::TextureOptions::LINEAR),
                none => *none = Some(ui.ctx().load_texture("player", image, egui::TextureOptions::LINEAR)),
            }
        }
        if let Some(texture) = &view.texture {
            let size = texture.resolution_vec2();
            let scale = (width / size.x).min(height / size.y);
            egui::Image::new(texture).paint_at(ui, egui::Rect::from_center_size(area.center(), size * scale));
        }
        if let Some(wait) = view.player.next() {
            ui.ctx().request_repaint_after(wait);
        }
        if response.clicked() {
            self.toggle_play(ui.ctx());
        }
    }

    fn play_button(&mut self, ui: &mut egui::Ui) {
        let playing = self.player.as_ref().is_some_and(|p| p.player.is_playing());
        ui.horizontal(|ui| {
            if ui.button(self.t(if playing { Msg::Pause } else { Msg::Play })).clicked() {
                self.toggle_play(ui.ctx());
            }
            if let Some(view) = &self.player {
                let color = sub(ui);
                ui.label(egui::RichText::new(clock(view.player.position())).color(color));
            }
        });
    }

    fn file_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, file: PathBuf) {
        let color = link(ui);
        if text_button(ui, self.t(Msg::Back), color) {
            return self.deselect();
        }
        title_text(ui, convert::file_name(&file));
        let photo = convert::is_photo(&file);
        self.player_view(ui);
        if !photo {
            self.play_button(ui);
        }
        let mut edit = self.edits.get(&file).copied().unwrap_or_default();
        let before = edit;
        if wide(ui, true, self.t(Msg::Turn), false).clicked() {
            edit.turns = (edit.turns + 1) % 4;
        }
        // Where the picture should be shown after moving a slider.
        let mut look_at = None;
        if photo {
            ui.horizontal(|ui| {
                ui.label(self.t(Msg::HowLong));
                let seconds = self.seconds(&file);
                let i = self.files.iter().position(|f| *f == file).unwrap_or(0);
                if step(ui, true, "-", self.t(Msg::Shorter)) {
                    self.set_seconds(i, seconds.saturating_sub(1));
                }
                ui.label(self.t(Msg::Seconds(seconds)));
                if step(ui, true, "+", self.t(Msg::Longer)) {
                    self.set_seconds(i, seconds + 1);
                }
            });
            let color = link(ui);
            if text_button(ui, self.t(Msg::AllPhotosThisLong), color) {
                self.photo_seconds = self.seconds(&file);
                self.own_seconds.clear();
            }
        } else if let Some(length) = self.length(&file).filter(|l| *l > 1.0) {
            ui.label(egui::RichText::new(self.t(Msg::WhichPart)).strong());
            let mut start = edit.start.min(length - 1.0);
            let mut end = edit.end.unwrap_or(length).clamp(start + 1.0, length);
            ui.spacing_mut().slider_width = ui.available_width() - 80.0;
            let format = |v: f64, _: std::ops::RangeInclusive<usize>| clock(v);
            ui.label(self.t(Msg::StartsAt));
            if ui.add(egui::Slider::new(&mut start, 0.0..=length - 1.0).step_by(0.1).custom_formatter(format)).changed() {
                end = end.max(start + 1.0);
                look_at = Some(start);
            }
            ui.label(self.t(Msg::StopsAt));
            if ui.add(egui::Slider::new(&mut end, 1.0..=length).step_by(0.1).custom_formatter(format)).changed() {
                start = start.min(end - 1.0);
                look_at = Some((end - 0.1).max(0.0));
            }
            edit.start = start;
            edit.end = (end < length - 0.05).then_some(end);
            small(ui, self.t(Msg::Keeping(clock(end - start))));
        }
        let color = link(ui);
        if self.edits.contains_key(&file) && text_button(ui, self.t(Msg::PutBack), color) {
            edit = Default::default();
        }
        if edit != before {
            if edit == Default::default() {
                self.edits.remove(&file);
            } else {
                self.edits.insert(file.clone(), edit);
            }
            match look_at {
                Some(position) => self.scrub(ctx, file.clone(), edit, position),
                None => self.show_file(ctx, &file, false),
            }
        }
        let i = self.files.iter().position(|f| *f == file);
        if let Some(i) = i {
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(i > 0, egui::Button::new(self.t(Msg::Earlier))).clicked() {
                    self.move_file(i, false);
                }
                if ui.add_enabled(i + 1 < self.files.len(), egui::Button::new(self.t(Msg::Later))).clicked() {
                    self.move_file(i, true);
                }
            });
            let color = danger(ui);
            if text_button(ui, self.t(Msg::Remove), color) {
                self.remove_file(i);
                self.deselect();
            }
        }
    }

    fn title_panel(&mut self, ui: &mut egui::Ui) {
        let color = link(ui);
        if text_button(ui, self.t(Msg::Back), color) {
            self.title_open = false;
        }
        title_text(ui, self.t(Msg::OpeningTitle));
        let width = ui.available_width().min(300.0);
        let (area, _) = ui.allocate_exact_size(egui::vec2(width, 200.0), egui::Sense::hover());
        ui.painter().rect_filled(area, 12, egui::Color32::BLACK);
        let lines = convert::title_lines(&self.title).join("\n");
        let mut job = egui::text::LayoutJob::simple(lines, egui::FontId::proportional(22.0), egui::Color32::WHITE, width - 16.0);
        job.halign = egui::Align::Center;
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(area.center().x, area.center().y - galley.size().y / 2.0), galley, egui::Color32::WHITE);
        let label = ui.label(self.t(Msg::TitleText));
        ui.add(egui::TextEdit::singleline(&mut self.title).char_limit(convert::TITLE_LENGTH).desired_width(f32::INFINITY))
            .labelled_by(label.id);
        small(ui, self.t(Msg::TitleHint));
        let choices = [(false, self.t(Msg::Black)), (true, self.t(Msg::FirstPicture))];
        if let Some(v) = setting(ui, self.t(Msg::Background), self.title_on_picture, &choices) {
            self.title_on_picture = v;
        }
        let color = link(ui);
        if text_button(ui, self.t(Msg::NoTitleChoice), color) {
            self.title.clear();
            self.title_open = false;
        }
    }

    /// A sample or an earlier video in the player.
    fn showing_panel(&mut self, ui: &mut egui::Ui) {
        let Some(video) = self.showing.clone() else { return };
        let color = link(ui);
        if text_button(ui, self.t(Msg::Back), color) {
            return self.stop_showing();
        }
        let sample = video.starts_with(&self.folders.temp);
        title_text(ui, if sample { self.t(Msg::SampleTitle) } else { convert::file_name(&video) });
        self.player_view(ui);
        self.play_button(ui);
        if ui.button(self.t(Msg::OtherPlayer)).clicked() {
            self.open(&video);
        }
        if sample {
            small(ui, self.t(Msg::SampleHint));
        }
    }

    /// The main buttons, or the progress while busy.
    fn actions(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let idle = self.busy == Busy::Idle;
        match self.busy {
            Busy::Converting => self.converting(ui),
            Busy::Copying => {
                let fraction = if self.progress.1 == 0 { 0.0 } else { self.progress.0 as f32 / self.progress.1 as f32 };
                ui.add(egui::ProgressBar::new(fraction));
                if wide(ui, !self.cancel.load(Ordering::SeqCst), self.t(Msg::Stop), false).clicked() {
                    self.stop();
                }
            }
            Busy::Sampling => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(self.t(Msg::MakingSample));
                });
                if wide(ui, !self.cancel.load(Ordering::SeqCst), self.t(Msg::Stop), false).clicked() {
                    self.stop();
                }
            }
            _ if self.title_open || self.selected.is_some() => {
                if self.title_open && wide(ui, idle && !self.files.is_empty(), self.t(Msg::Sample), false).clicked() {
                    self.start_sample(ctx);
                }
                if wide(ui, true, self.t(Msg::Ready2), true).clicked() {
                    self.title_open = false;
                    self.deselect();
                }
            }
            _ => {
                if !self.files.is_empty() && wide(ui, idle, self.t(Msg::Sample), false).clicked() {
                    self.start_sample(ctx);
                }
                if !self.files.is_empty() {
                    let totals = self.totals();
                    if let Some((bytes, seconds)) = totals.result {
                        let time = clock(seconds.round()).trim_end_matches(".0").to_string();
                        small(ui, self.t(Msg::Estimate { size: self.size_text(bytes), time, one: self.combine }));
                    } else if totals.measured < self.files.len() && self.meter.is_some() {
                        small(ui, self.t(Msg::Measuring { done: totals.measured, total: self.files.len() }));
                    }
                }
                if wide(ui, idle, self.t(Msg::Start), true).clicked() {
                    self.start(ctx);
                }
                if wide(ui, idle && self.device, self.t(Msg::Copy), false).on_disabled_hover_text(self.t(Msg::ConnectHint)).clicked() {
                    self.prepare_copy();
                }
                if !self.device {
                    small(ui, self.t(Msg::ConnectHint));
                }
            }
        }
        let status = match self.busy {
            Busy::Converting if self.control.pause.load(Ordering::SeqCst) => Msg::Paused,
            Busy::Converting if self.control.finish.load(Ordering::SeqCst) && !self.cancel.load(Ordering::SeqCst) => Msg::Finishing,
            _ => self.status.clone(),
        };
        // The number of files is already above the list.
        if !matches!(status, Msg::Added { .. }) {
            let skipped = matches!(status, Msg::Skipped(_));
            small(ui, self.t(status));
            let color = link(ui);
            if skipped && text_button(ui, self.t(Msg::WhichSkipped), color) {
                const SHOWN: usize = 12;
                let names = self.skipped.iter().take(SHOWN).cloned().collect::<Vec<_>>().join("\n");
                let more = self.skipped.len().saturating_sub(SHOWN);
                self.info(Msg::SkippedTitle, Msg::SkippedList { names, more });
            }
        }
    }

    /// Progress, speed and buttons while converting.
    fn converting(&mut self, ui: &mut egui::Ui) {
        let steps = self.progress.1;
        // The last step of a combined video is the merging itself.
        let total = steps.saturating_sub(usize::from(self.combine));
        let done = self.progress.0.min(total);
        let fraction = if steps == 0 { 0.0 } else { self.progress.0 as f32 / steps as f32 };
        title_text(ui, self.t(Msg::Making));
        ui.add(egui::ProgressBar::new(fraction).show_percentage());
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
        small(ui, self.t(speed));
        if let Some(made_by) = self.made_by.clone() {
            small(ui, self.t(made_by));
        }
        let running = !self.cancel.load(Ordering::SeqCst);
        if wide(ui, running, self.t(if paused { Msg::Resume } else { Msg::Pause }), false).clicked() {
            self.toggle_pause();
        }
        let why = if done < total { Msg::Finishing } else { Msg::SavingHint };
        if wide(ui, running && !finishing && done < total, self.t(Msg::FinishAndKeep), false).on_disabled_hover_text(self.t(why)).clicked() {
            self.finish_early();
        }
        let color = danger(ui);
        if running && text_button(ui, self.t(Msg::Cancel), color) {
            if self.combine && done > 0 {
                self.dialog = Some(Dialog::ConfirmStop);
            } else {
                self.stop();
            }
        }
        // The time shown keeps counting, also between two files.
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }

    /// The left side: the files of the new video, or the videos made earlier.
    fn list_side(&mut self, ui: &mut egui::Ui, fill_height: bool) {
        let idle = self.busy == Busy::Idle;
        ui.horizontal_wrapped(|ui| {
            let choices = [(false, self.t(Msg::NewVideo)), (true, self.t(Msg::Made(self.history.len())))];
            if let Some(v) = segments(ui, self.show_history, &choices) {
                self.show_history = v;
                self.stop_showing();
            }
            if !self.show_history {
                if ui.add_enabled(idle, egui::Button::new(self.t(Msg::AddVideos))).clicked() {
                    self.pick = Some(Pick::Files);
                }
                if !self.files.is_empty() && ui.add_enabled(idle, egui::Button::new(self.t(Msg::Select)).selected(self.selecting)).clicked() {
                    self.selecting = !self.selecting;
                    self.checked.clear();
                }
            }
        });
        if self.show_history {
            return self.history_list(ui);
        }
        if self.files.is_empty() {
            let height = if fill_height { ui.available_height() } else { 220.0 };
            let (area, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::hover());
            let color = sub(ui);
            ui.painter().rect_stroke(area, 12, egui::Stroke::new(1.5, color), egui::StrokeKind::Inside);
            let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink(20.0)));
            inside.vertical_centered(|ui| {
                ui.add_space((ui.available_height() / 2.0 - 60.0).max(0.0));
                title_text(ui, self.t(Msg::DropHere));
                small(ui, self.t(Msg::OwnFilesSafe));
                if ui.add_enabled(idle, egui::Button::new(self.t(Msg::SelectVideos))).clicked() {
                    self.pick = Some(Pick::Files);
                }
            });
            return;
        }
        ui.horizontal_wrapped(|ui| {
            title_text(ui, self.t(Msg::Step1));
            small(ui, self.t(Msg::Added { total: self.files.len(), added: 0 }));
            small(ui, self.t(Msg::NowSize(self.size_text(self.totals().bytes_now))));
        });
        ui.horizontal_wrapped(|ui| {
            if self.files.len() > 8 {
                let hint = self.t(Msg::Search);
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(hint).desired_width(200.0));
            } else {
                self.search.clear();
            }
            if self.files.len() > 1 {
                ui.add_enabled_ui(idle, |ui| {
                    ui.menu_button(self.t(Msg::Sort), |ui| {
                        for (message, order) in [(Msg::OldestFirst, Order::Oldest), (Msg::NewestFirst, Order::Newest), (Msg::ByName, Order::Name)] {
                            if ui.button(self.t(message)).clicked() {
                                self.sort(order);
                                ui.close();
                            }
                        }
                    });
                });
            }
            if self.selecting {
                if ui.button(self.t(Msg::SelectAll)).clicked() {
                    self.checked = self.files.iter().cloned().collect();
                }
                if ui.add_enabled(idle && !self.checked.is_empty(), egui::Button::new(self.t(Msg::RemoveChosen(self.checked.len())))).clicked() {
                    self.remove_checked();
                }
            }
        });
        let search = self.search.to_lowercase();
        let files = self.files.clone();
        let wanted: Vec<usize> = (0..files.len()).filter(|&i| convert::file_name(&files[i]).to_lowercase().contains(&search)).collect();
        let pictures: Vec<_> = files.iter().map(|f| self.preview(ui.ctx(), f)).collect();
        let below = 30.0;
        let height = if fill_height { (ui.available_height() - below).max(120.0) } else { 360.0 };
        let cell = 104.0;
        let columns = ((ui.available_width() / cell) as usize).max(1);
        let grid = !self.selecting && match self.settings.shape {
            Shape::Grid => true,
            Shape::List => false,
            // Pictures as long as they all fit, a list when there are more.
            Shape::Auto => wanted.len().div_ceil(columns) as f32 * (cell + 24.0) <= height,
        };
        let mut chosen = None;
        let mut drag = None;
        egui::ScrollArea::vertical().id_salt("files").auto_shrink([false, !fill_height]).min_scrolled_height(height).max_height(height).show(ui, |ui| {
            if grid {
                ui.horizontal_wrapped(|ui| {
                    for &i in &wanted {
                        let file = &files[i];
                        ui.allocate_ui_with_layout(egui::vec2(cell, cell + 16.0), egui::Layout::top_down(egui::Align::Center), |ui| {
                            let movable = idle && search.is_empty();
                            let sense = if movable { egui::Sense::click_and_drag() } else { egui::Sense::click() };
                            let response = thumbnail(ui, pictures[i].as_ref(), !convert::is_photo(file), cell - 8.0, sense);
                            if movable {
                                response.dnd_set_drag_payload(i);
                                if response.dragged() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                                }
                                if response.dnd_hover_payload::<usize>().is_some_and(|from| *from != i) {
                                    ui.painter().rect_stroke(response.rect, 6, egui::Stroke::new(3.0, ACCENT), egui::StrokeKind::Outside);
                                }
                                if let Some(from) = response.dnd_release_payload::<usize>() {
                                    drag = Some((*from, i));
                                }
                            }
                            let name = convert::file_name(file);
                            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
                            if self.selected.as_ref() == Some(file) {
                                ui.painter().rect_stroke(response.rect, 6, egui::Stroke::new(3.0, ACCENT), egui::StrokeKind::Inside);
                            }
                            if response.on_hover_text(&name).clicked() {
                                chosen = Some(file.clone());
                            }
                            ui.add(egui::Label::new(egui::RichText::new(name).small()).truncate());
                        });
                    }
                });
                return;
            }
            let dragged = egui::DragAndDrop::payload::<usize>(ui.ctx()).map(|p| *p);
            // Months above the files, as long as the list is in order of date.
            let dates: Vec<SystemTime> = wanted.iter().filter_map(|&i| self.dates.get(i).copied().flatten()).collect();
            let by_date = wanted.len() > 8 && (dates.is_sorted() || dates.is_sorted_by(|a, b| a >= b));
            let mut month = None;
            for &i in &wanted {
                if let Some(date) = self.dates.get(i).copied().flatten().filter(|_| by_date) {
                    let this = self.month(date);
                    if month.as_ref() != Some(&this) {
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(&this).strong());
                        month = Some(this);
                    }
                }
                let file = &files[i];
                let photo = convert::is_photo(file);
                let mut note = self.dates.get(i).copied().flatten().map(|d| self.date(d)).unwrap_or_default();
                if photo {
                    note = format!("{} · {note}", self.t(Msg::Seconds(self.seconds(file))));
                }
                if self.missing.contains(file) {
                    note = self.t(Msg::NotFound);
                }
                if self.edits.contains_key(file) {
                    note = format!("{} · {note}", self.t(Msg::Changed));
                }
                let item = Item { name: convert::file_name(file), full: file.display().to_string(), note, picture: pictures[i].clone(), video: !photo };
                let mut clicked = false;
                let mut checked = self.checked.contains(file);
                let movable = idle && search.is_empty() && !self.selecting;
                let line = row(ui, movable.then_some(i), self.selected.as_ref() == Some(file), item, &mut clicked,
                    self.selecting.then_some(&mut checked));
                if self.selecting {
                    if clicked {
                        checked = !checked;
                    }
                    if checked {
                        self.checked.insert(file.clone());
                    } else {
                        self.checked.remove(file);
                    }
                } else if clicked {
                    chosen = Some(file.clone());
                }
                if let Some(from) = dragged {
                    if line.contains_pointer() && from != i {
                        // A line shows where the dragged one will end up.
                        let y = if from < i { line.rect.bottom() } else { line.rect.top() };
                        ui.painter().hline(line.rect.x_range(), y, egui::Stroke::new(3.0, ACCENT));
                    }
                    if let Some(from) = line.dnd_release_payload::<usize>() {
                        drag = Some((*from, i));
                    }
                }
            }
            // Scroll along when dragging past the top or bottom of the list.
            if let (Some(_), Some(pointer)) = (dragged, ui.ctx().pointer_interact_pos()) {
                let area = ui.clip_rect();
                let content = ui.min_rect();
                if pointer.y < area.top() + 24.0 && content.top() < area.top() - 4.0 {
                    ui.scroll_with_delta(egui::vec2(0.0, 8.0));
                } else if pointer.y > area.bottom() - 24.0 && content.bottom() > area.bottom() + 4.0 {
                    ui.scroll_with_delta(egui::vec2(0.0, -8.0));
                }
            }
        });
        if let Some((from, to)) = drag {
            self.move_to(from, to);
        }
        if let Some(file) = chosen {
            self.select(ui.ctx(), file);
        }
        ui.horizontal_wrapped(|ui| {
            small(ui, self.t(if self.manual_order { Msg::DropHintOwn } else { Msg::ClickToEdit }));
            let color = link(ui);
            if idle && text_button(ui, self.t(Msg::Clear), color) {
                self.dialog = Some(Dialog::ConfirmClear);
            }
        });
    }

    fn history_list(&mut self, ui: &mut egui::Ui) {
        title_text(ui, self.t(Msg::History));
        small(ui, self.t(Msg::HistoryHint));
        if ui.button(self.t(Msg::OpenFolder)).clicked() {
            self.open(&PathBuf::from(self.output.trim()));
        }
        let files: Vec<(PathBuf, SystemTime)> = self.history.clone();
        let mut pictures: Vec<_> = files.iter().take(30).map(|(f, _)| self.preview(ui.ctx(), f)).collect();
        pictures.resize(files.len(), None);
        let mut play = None;
        egui::ScrollArea::vertical().id_salt("history").auto_shrink([false, true]).max_height(ui.available_height().max(240.0)).show(ui, |ui| {
            for (i, (file, date)) in files.iter().enumerate() {
                let item = Item { name: convert::file_name(file), full: file.display().to_string(), note: self.date(*date), picture: pictures[i].clone(), video: true };
                let mut clicked = false;
                row(ui, None, self.showing.as_ref() == Some(file), item, &mut clicked, None);
                if clicked {
                    play = Some(file.clone());
                }
            }
        });
        if let Some(file) = play {
            let ctx = ui.ctx().clone();
            self.show_video(&ctx, file);
        }
    }

    /// Shown while files are held above the window. Windows does not say where they are,
    /// so the whole window accepts them.
    fn drop_overlay(&self, ctx: &egui::Context) {
        if ctx.input(|i| i.raw.hovered_files.is_empty()) || self.busy != Busy::Idle {
            return;
        }
        let area = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop")));
        painter.rect_filled(area, 0, egui::Color32::from_rgba_unmultiplied(31, 95, 214, 230));
        painter.text(area.center() - egui::vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, self.t(Msg::DropNow),
            egui::FontId::proportional(24.0), egui::Color32::WHITE);
        painter.text(area.center() + egui::vec2(0.0, 18.0), egui::Align2::CENTER_CENTER, self.t(Msg::DropNowHint),
            egui::FontId::proportional(14.0), egui::Color32::WHITE);
    }
}
