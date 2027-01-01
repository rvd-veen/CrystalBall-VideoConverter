//! What the window looks like: the list on the left, the choices on the right.

use super::*;

/// The settings column: as narrow as it gets, and how much room the list always keeps.
const SIDE: f32 = 320.0;
const LIST: f32 = 400.0;
/// What the settings column is at first, in a window that has the room.
const ROOMY: f32 = 328.0;
/// Below this width the window counts as small: a narrower column and smaller pictures.
const SMALL: f32 = 1000.0;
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

/// The calm surface that the content sits on; a little of the background shows through.
fn surface(ui: &egui::Ui) -> egui::Color32 {
    if dark(ui) { egui::Color32::from_rgba_unmultiplied(28, 28, 30, 218) } else { egui::Color32::from_rgba_unmultiplied(255, 255, 255, 220) }
}

/// A rounded card. Corners are concentric: cards 22, parts inside them 14 or round.
fn card(fill: egui::Color32) -> egui::Frame {
    egui::Frame::NONE.fill(fill).corner_radius(26).inner_margin(egui::Margin::same(14)).outer_margin(egui::Margin::same(6))
}

/// The bar with the main buttons: see-through, with a light rim, like glass.
fn glass(ui: &egui::Ui) -> egui::Frame {
    let (fill, rim) = if dark(ui) {
        (egui::Color32::from_rgba_unmultiplied(72, 72, 80, 150), egui::Color32::from_white_alpha(60))
    } else {
        (egui::Color32::from_rgba_unmultiplied(255, 255, 255, 165), egui::Color32::WHITE)
    };
    egui::Frame::NONE.fill(fill).stroke(egui::Stroke::new(1.0, rim)).corner_radius(26).inner_margin(egui::Margin::same(10))
        .shadow(egui::Shadow { offset: [0, 4], blur: 18, spread: 0, color: egui::Color32::from_black_alpha(if dark(ui) { 90 } else { 30 }) })
}

/// The soft colours behind everything, top to bottom.
fn wash(ui: &egui::Ui) {
    let colors = if dark(ui) { [(19, 41, 68), (42, 32, 51), (15, 38, 28)] } else { [(219, 232, 247), (244, 236, 228), (224, 238, 228)] };
    let area = ui.ctx().content_rect();
    let mut mesh = egui::Mesh::default();
    for (i, (r, g, b)) in colors.into_iter().enumerate() {
        let y = egui::lerp(area.top()..=area.bottom(), i as f32 / 2.0);
        mesh.colored_vertex(egui::pos2(area.left(), y), egui::Color32::from_rgb(r, g, b));
        mesh.colored_vertex(egui::pos2(area.right(), y), egui::Color32::from_rgb(r, g, b));
    }
    for row in 0..2 {
        let a = row * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// An on/off switch with its name, in place of a tick box.
fn switch(ui: &mut egui::Ui, on: &mut bool, name: &str) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let galley = ui.painter().layout(name.to_string(), font, ui.visuals().text_color(), (ui.available_width() - 59.0).max(40.0));
    let size = egui::vec2(59.0 + galley.size().x, galley.size().y.max(32.0));
    let (area, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let (enabled, state, label) = (ui.is_enabled(), *on, name.to_string());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, state, label.clone()));
    if ui.is_rect_visible(area) {
        let track = egui::Rect::from_min_size(egui::pos2(area.left(), area.center().y - 15.5), egui::vec2(51.0, 31.0));
        let fill = if *on { egui::Color32::from_rgb(48, 209, 88) } else { egui::Color32::from_rgba_unmultiplied(120, 120, 128, 105) };
        let painter = ui.painter();
        painter.rect_filled(track, 16, fill);
        let edge = if response.has_focus() || response.hovered() { egui::Stroke::new(1.5, link(ui)) } else { egui::Stroke::NONE };
        painter.rect_stroke(track, 16, edge, egui::StrokeKind::Outside);
        let x = if *on { track.right() - 15.5 } else { track.left() + 15.5 };
        painter.circle_filled(egui::pos2(x, track.center().y), 13.5, egui::Color32::WHITE);
        painter.galley(egui::pos2(area.left() + 59.0, area.center().y - galley.size().y / 2.0), galley, ui.visuals().text_color());
    }
    response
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
        style.text_styles.insert(TextStyle::Body, FontId::proportional(16.0));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(15.0));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(13.0));
        style.text_styles.insert(TextStyle::Heading, FontId::proportional(20.0));
        // Compact, like other video tools; "large text" in the menu scales everything up for touch.
        style.spacing.interact_size.y = 32.0;
        style.spacing.button_padding = egui::vec2(11.0, 5.0);
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        // Round buttons without borders, on a see-through grey that works on any surface.
        let grey = |alpha: u8| egui::Color32::from_rgba_unmultiplied(118, 118, 128, alpha);
        let (rest, over) = if style.visuals.dark_mode { (66, 100) } else { (34, 56) };
        let widgets = &mut style.visuals.widgets;
        for (w, fill) in [(&mut widgets.inactive, rest), (&mut widgets.hovered, over), (&mut widgets.active, over + 20)] {
            w.corner_radius = 16.into();
            w.weak_bg_fill = grey(fill);
            w.bg_fill = grey(fill);
            w.bg_stroke = egui::Stroke::NONE;
        }
        widgets.open.corner_radius = 16.into();
        widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, grey(70));
        style.visuals.window_corner_radius = 26.into();
        style.spacing.menu_margin = egui::Margin::same(14);
        style.spacing.window_margin = egui::Margin::same(16);
        style.visuals.menu_corner_radius = 16.into();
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

/// For things to look at, readable on both themes.
fn amber(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode { egui::Color32::from_rgb(255, 184, 77) } else { egui::Color32::from_rgb(150, 85, 0) }
}

fn small(ui: &mut egui::Ui, text: String) {
    let color = sub(ui);
    ui.add(egui::Label::new(egui::RichText::new(text).small().color(color)).wrap());
}

fn title_text(ui: &mut egui::Ui, text: String) {
    ui.add(egui::Label::new(egui::RichText::new(text).size(17.0).strong()).wrap());
}

fn wide(ui: &mut egui::Ui, enabled: bool, text: String, primary: bool) -> egui::Response {
    let height = if primary { 38.0 } else { 32.0 };
    let mut label = egui::RichText::new(text);
    if primary {
        label = label.color(egui::Color32::WHITE).strong().size(14.5);
    }
    let mut button = egui::Button::new(label).wrap();
    if primary {
        button = button.fill(ACCENT);
    }
    let size = egui::vec2(ui.available_width(), height);
    ui.add_enabled_ui(enabled, |ui| ui.add_sized(size, button)).inner
}

fn text_button(ui: &mut egui::Ui, text: String, color: egui::Color32) -> bool {
    ui.add(egui::Button::new(egui::RichText::new(text).color(color)).frame(false)).clicked()
}

fn track(ui: &egui::Ui) -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(118, 118, 128, if dark(ui) { 66 } else { 34 })
}

/// Two or more choices in one bar; returns the one that was clicked. With `fill`, as wide as the column.
fn segments<T: PartialEq + Copy>(ui: &mut egui::Ui, current: T, choices: &[(T, String)], fill: bool) -> Option<T> {
    let mut chosen = None;
    egui::Frame::NONE.fill(track(ui)).corner_radius(17).inner_margin(egui::Margin::same(2)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if fill {
            let count = choices.len().max(1);
            ui.spacing_mut().button_padding.x = 4.0;
            ui.columns(count, |columns| {
                for (column, (value, text)) in columns.iter_mut().zip(choices) {
                    let on = *value == current;
                    let button = egui::Button::new(text.as_str()).selected(on).frame_when_inactive(on).wrap();
                    let size = egui::vec2(column.available_width(), 28.0);
                    if column.add_sized(size, button).clicked() {
                        chosen = Some(*value);
                    }
                }
            });
        } else {
            ui.horizontal(|ui| {
                for (value, text) in choices {
                    let on = *value == current;
                    if ui.add(egui::Button::new(text.as_str()).selected(on).frame_when_inactive(on)).clicked() {
                        chosen = Some(*value);
                    }
                }
            });
        }
    });
    chosen
}

/// One line of the settings: what it is on top, the choices under it.
fn setting<T: PartialEq + Copy>(ui: &mut egui::Ui, name: String, current: T, choices: &[(T, String)]) -> Option<T> {
    ui.label(egui::RichText::new(name).strong());
    let chosen = segments(ui, current, choices, true);
    ui.add_space(4.0);
    chosen
}

fn quality_name(quality: convert::Quality) -> Msg {
    match quality {
        convert::Quality::Normal => Msg::QualityNormal,
        convert::Quality::High => Msg::ShortHigh,
        convert::Quality::Best => Msg::ShortBest,
    }
}

/// The four devices side by side, each with a small drawing.
fn tiles(ui: &mut egui::Ui, current: Purpose, choices: &[(Purpose, String)]) -> Option<Purpose> {
    let mut chosen = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.columns(choices.len(), |columns| {
            for (column, (value, name)) in columns.iter_mut().zip(choices) {
                let on = *value == current;
                let (area, response) = column.allocate_exact_size(egui::vec2(column.available_width(), 66.0), egui::Sense::click());
                response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
                let color = if on { link(column) } else { column.visuals().text_color() };
                let edge = if response.hovered() || response.has_focus() { egui::Stroke::new(1.0, link(column)) } else { egui::Stroke::NONE };
                let fill = if on { selected_fill(column) } else { track(column) };
                let painter = column.painter();
                painter.rect(area, 14, fill, edge, egui::StrokeKind::Inside);
                drawing(painter, *value, area.center_top() + egui::vec2(0.0, 17.0), egui::Stroke::new(1.5, color));
                let galley = painter.layout(name.clone(), egui::FontId::proportional(13.0), color, area.width() - 4.0);
                let at = area.center_bottom() - egui::vec2(0.0, 5.0 + galley.size().y);
                let mut job = (*galley.job).clone();
                job.halign = egui::Align::Center;
                painter.galley(at, painter.layout_job(job), color);
                if response.clicked() {
                    chosen = Some(*value);
                }
            }
        });
    });
    chosen
}

fn drawing(painter: &egui::Painter, purpose: Purpose, at: egui::Pos2, line: egui::Stroke) {
    let point = |x: f32, y: f32| at + egui::vec2(x, y);
    let frame = |w: f32, h: f32, up: f32| {
        painter.rect_stroke(egui::Rect::from_center_size(point(0.0, up), egui::vec2(w, h)), 2, line, egui::StrokeKind::Middle);
    };
    match purpose {
        Purpose::Ball => {
            painter.circle_stroke(point(0.0, -1.0), 7.0, line);
            painter.line_segment([point(-6.0, 9.0), point(6.0, 9.0)], line);
        }
        Purpose::Tv => {
            frame(20.0, 13.0, -2.0);
            painter.line_segment([point(-5.0, 9.0), point(5.0, 9.0)], line);
        }
        Purpose::Mobile => {
            frame(11.0, 19.0, 0.0);
            painter.line_segment([point(-2.0, 6.0), point(2.0, 6.0)], line);
        }
        Purpose::Social => {
            let dots = [point(-7.0, 0.0), point(6.0, -7.0), point(6.0, 7.0)];
            painter.line_segment([dots[0], dots[1]], line);
            painter.line_segment([dots[0], dots[2]], line);
            for dot in dots {
                painter.circle_filled(dot, 3.0, line.color);
            }
        }
        Purpose::Other => {
            for (y, x) in [(-4.0, -4.0), (4.0, 4.0)] {
                painter.line_segment([point(-9.0, y), point(9.0, y)], line);
                painter.circle_filled(point(x, y), 3.0, line.color);
            }
        }
    }
}

/// A button as wide as its place, with a thin line around it.
fn outlined(ui: &mut egui::Ui, text: String) -> egui::Response {
    let line = egui::Stroke::new(1.0, if dark(ui) { egui::Color32::from_rgb(92, 92, 98) } else { egui::Color32::from_rgb(208, 208, 214) });
    let fill = page(ui);
    let size = egui::vec2(ui.available_width(), 32.0);
    ui.add_sized(size, egui::Button::new(text).fill(fill).stroke(line).wrap())
}

/// A small dark label on a picture.
fn badge(ui: &egui::Ui, anchor: egui::Pos2, align: egui::Align2, text: &str) {
    let galley = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(13.0), egui::Color32::WHITE);
    let area = align.anchor_size(anchor, galley.size() + egui::vec2(14.0, 6.0));
    ui.painter().rect_filled(area, 11, egui::Color32::from_black_alpha(190));
    ui.painter().galley(area.min + egui::vec2(7.0, 3.0), galley, egui::Color32::WHITE);
}

fn clock(seconds: f64) -> String {
    let tenths = (seconds.max(0.0) * 10.0).round() as u64;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

/// A button with a drawn arrow, so that it does not depend on the installed fonts.
fn step(ui: &mut egui::Ui, enabled: bool, sign: &str, name: String) -> bool {
    let response = ui.add_enabled(enabled, egui::Button::new(sign).min_size(egui::vec2(30.0, 30.0)));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name));
    response.on_hover_text(name).clicked()
}

/// What one line of a list shows.
struct Item {
    /// Something about its date deserves a look.
    warn: bool,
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
            egui::Image::new(texture).corner_radius(12).paint_at(ui, area);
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

/// A round button with a chevron, drawn here because the font has no arrows.
fn arrow(ui: &mut egui::Ui, down: f32, enabled: bool, name: &str) -> egui::Response {
    let response = ui.add_enabled_ui(enabled, |ui| ui.add_sized([36.0, 36.0], egui::Button::new(""))).inner.on_hover_text(name);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    let c = response.rect.center();
    let points = vec![c + egui::vec2(-6.0, -3.0 * down), c + egui::vec2(0.0, 3.0 * down), c + egui::vec2(6.0, -3.0 * down)];
    ui.painter().add(egui::Shape::line(points, egui::Stroke::new(2.0, sub(ui).gamma_multiply(if enabled { 1.0 } else { 0.3 }))));
    response
}

/// The buttons that move a line one place.
struct Arrows {
    first: bool,
    last: bool,
    up: String,
    down: String,
}

/// A list line. With `drag`, it can be picked up and moved.
#[allow(clippy::too_many_arguments)]
fn row(ui: &mut egui::Ui, drag: Option<usize>, selected: bool, item: Item, clicked: &mut bool, check: Option<&mut bool>, place: usize, arrows: Option<Arrows>, moved: &mut isize) -> egui::Response {
    let fill = if selected { selected_fill(ui) } else { egui::Color32::TRANSPARENT };
    egui::Frame::NONE.fill(fill).corner_radius(14).inner_margin(egui::Margin::symmetric(6, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.set_height(72.0);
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
            if place > 0 {
                let number = egui::RichText::new(place.to_string()).color(sub(ui));
                ui.add_sized([24.0, 24.0], egui::Label::new(number));
            }
            *clicked |= thumbnail(ui, item.picture.as_ref(), item.video, 72.0, egui::Sense::click()).clicked();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(arrows) = arrows {
                    if arrow(ui, 1.0, !arrows.last, &arrows.down).clicked() {
                        *moved = 1;
                    }
                    if arrow(ui, -1.0, !arrows.first, &arrows.up).clicked() {
                        *moved = -1;
                    }
                }
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    let sense = if drag.is_some() { egui::Sense::click_and_drag() } else { egui::Sense::click() };
                    ui.add_space(14.0);
                    let label = ui.add(egui::Label::new(item.name.as_str()).truncate().selectable(false).sense(sense))
                        .on_hover_text(&item.full);
                    let color = if item.warn { amber(ui) } else { sub(ui) };
                    ui.add(egui::Label::new(egui::RichText::new(&item.note).small().color(color)).truncate()).on_hover_text(&item.full);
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
        wash(ui);
        let frame = card(surface(ui));
        let side = card(surface(ui));
        let bar = glass(ui).outer_margin(egui::Margin::same(6));
        let window = ctx.content_rect().size();
        if window.x >= 600.0 && window.y > window.x {
            self.upright(ui, &ctx, frame, side);
        } else if window.x >= 700.0 {
            // The line between the list and the settings can be dragged.
            let widest = (window.x - LIST).max(SIDE);
            let first = if window.x < SMALL { SIDE } else { ROOMY };
            let chosen = if self.settings.side == 0 { first } else { (self.settings.side as f32).max(SIDE) };
            let shown = egui::Panel::right("side").resizable(true).show_separator_line(false).default_size(chosen.min(widest))
                .size_range(SIDE..=widest).frame(side).show(ui, |ui| {
                if self.dialog.is_some() {
                    ui.disable();
                }
                ui.set_width(ui.available_width());
                self.controls(ui, &ctx);
                egui::Panel::bottom("actions").frame(glass(ui)).show_separator_line(false).show(ui, |ui| {
                    self.actions(ui, &ctx);
                });
                egui::ScrollArea::vertical().id_salt("choices").auto_shrink(false).show(ui, |ui| self.choices(ui, &ctx, false));
            });
            // Kept for the next start, once the mouse button is released.
            if !ctx.input(|i| i.pointer.any_down()) {
                let width = shown.response.rect.width().round() as u32;
                // A window that was made smaller for a moment does not change what was chosen.
                if width != chosen.round() as u32 && width < widest.round() as u32 {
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
            egui::Panel::bottom("actions").frame(bar).show_separator_line(false).show(ui, |ui| {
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
                        self.choices(ui, &ctx, false);
                        self.list_side(ui, false);
                    } else {
                        self.list_side(ui, false);
                        ui.separator();
                        self.choices(ui, &ctx, false);
                    }
                });
            });
        }
        self.drop_overlay(&ctx);
        self.show_dialog(&ctx);
    }

    /// A screen held upright: the files on top, the settings below them in two columns.
    fn upright(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, frame: egui::Frame, side: egui::Frame) {
        egui::Panel::bottom("actions").frame(glass(ui).outer_margin(egui::Margin::same(6))).show_separator_line(false).show(ui, |ui| {
            if self.dialog.is_some() {
                ui.disable();
            }
            self.actions(ui, ctx);
        });
        // Editing one file needs more height than the choices for the whole video.
        let editing = self.selected.is_some() || self.title_open || self.showing.is_some() || self.details;
        let share = if editing { 0.55 } else { 0.36 };
        let height = (ctx.content_rect().height() * share).max(300.0);
        egui::Panel::bottom(if editing { "below-editing" } else { "below" }).exact_size(height).frame(side).show_separator_line(false).show(ui, |ui| {
            if self.dialog.is_some() {
                ui.disable();
            }
            self.controls(ui, ctx);
            egui::ScrollArea::vertical().id_salt("choices").auto_shrink(false).show(ui, |ui| self.choices(ui, ctx, true));
        });
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            if self.dialog.is_some() {
                ui.disable();
            }
            self.list_side(ui, true);
        });
    }

    /// Theme and text size, saved between starts.
    fn apply_settings(&mut self, ctx: &egui::Context) {
        ctx.set_theme(match self.settings.theme {
            ThemeChoice::System => egui::ThemePreference::System,
            ThemeChoice::Light => egui::ThemePreference::Light,
            ThemeChoice::Dark => egui::ThemePreference::Dark,
        });
        let zoom = match self.settings.text {
            TextSize::Small => 0.9,
            TextSize::Normal => 1.0,
            TextSize::Large => 1.2,
        };
        if (ctx.zoom_factor() - zoom).abs() > 0.01 {
            ctx.set_zoom_factor(zoom);
        }
        self.save_settings();
    }

    /// The top of the settings: what they are about, and one menu for everything else.
    fn controls(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let main = !self.details && self.showing.is_none() && !self.title_open && self.selected.is_none();
        ui.horizontal(|ui| {
            if main {
                title_text(ui, self.t(Msg::Purpose));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.menu(ui, ctx));
        });
        ui.add_space(4.0);
    }

    fn menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.menu_button(self.t(Msg::Help), |ui| {
            ui.set_min_width(300.0);
            title_text(ui, self.t(Msg::View));
            let choices = [(ThemeChoice::System, self.t(Msg::LikeWindows)), (ThemeChoice::Light, self.t(Msg::Light)), (ThemeChoice::Dark, self.t(Msg::Dark))];
            if let Some(v) = setting(ui, self.t(Msg::Colour), self.settings.theme, &choices) {
                self.settings.theme = v;
            }
            let choices = [(TextSize::Small, self.t(Msg::Small)), (TextSize::Normal, self.t(Msg::QualityNormal)), (TextSize::Large, self.t(Msg::Large))];
            if let Some(v) = setting(ui, self.t(Msg::TextSize), self.settings.text, &choices) {
                self.settings.text = v;
            }
            let choices = [(Shape::Auto, self.t(Msg::Automatic)), (Shape::List, self.t(Msg::AsList)), (Shape::Grid, self.t(Msg::AsPictures))];
            if let Some(v) = setting(ui, self.t(Msg::ShowFiles), self.settings.shape, &choices) {
                self.settings.shape = v;
            }
            let choices = [(Lang::Nl, "Nederlands".to_string()), (Lang::En, "English".to_string())];
            if let Some(v) = setting(ui, self.t(Msg::Language), self.lang, &choices) {
                self.lang = v;
            }
            ui.separator();
            let mut look = !self.settings.no_start_check;
            let label = self.t(Msg::CheckAtStart);
            if switch(ui, &mut look, &label).changed() {
                self.settings.no_start_check = !look;
            }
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
    }

    /// The right side: the choices for the whole video, or for the file that was clicked.
    fn choices(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, two: bool) {
        let idle = self.busy == Busy::Idle;
        // Room for the scroll bar, so that it does not cover the buttons.
        ui.set_max_width(ui.available_width() - 8.0);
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
                self.main_panel(ui, ctx, two);
            }
        });
    }

    fn main_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, two: bool) {
        if two {
            ui.columns(2, |columns| {
                self.look_part(&mut columns[0]);
                self.extras_part(&mut columns[1], ctx);
            });
        } else {
            self.look_part(ui);
            self.extras_part(ui, ctx);
        }
        let label = self.t(Msg::MoreSettings);
        let color = link(ui);
        if ui.add(egui::Button::new(egui::RichText::new(label).color(color)).frame(false)).clicked() {
            self.more_settings = !self.more_settings;
        }
        if self.more_settings {
            self.more(ui);
        }
    }

    /// What the video is for and how it looks.
    fn look_part(&mut self, ui: &mut egui::Ui) {
        let names = [(Purpose::Ball, "Memory ball".to_string()), (Purpose::Tv, self.t(Msg::ForTv)),
            (Purpose::Mobile, self.t(Msg::ForPhone)), (Purpose::Other, self.t(Msg::ForOther)), (Purpose::Social, "Socials".to_string())];
        if let Some(chosen) = tiles(ui, self.purpose, &names) {
            self.set_purpose(chosen);
        }
        self.follow_advice();
        if self.purpose == Purpose::Social {
            self.social_part(ui);
        } else {
            self.advice_part(ui);
        }
        if self.purpose != Purpose::Ball {
            self.size_part(ui);
        }
        let choices = [(false, self.t(Msg::Fit)), (true, self.t(Msg::Fill))];
        if let Some(v) = setting(ui, self.t(Msg::Picture), self.fill, &choices) {
            self.fill = v;
        }
        if self.fill {
            small(ui, self.t(Msg::FillHint));
        }
        let choices = [(0, self.t(Msg::Director)), (1, self.t(Msg::Gentle)), (2, self.t(Msg::None))];
        let current = if self.director { 0 } else if self.fade { 1 } else { 2 };
        if let Some(v) = setting(ui, self.t(Msg::Transition), current, &choices) {
            (self.director, self.fade) = (v == 0, v == 1);
        }
        if self.director {
            small(ui, self.t(Msg::DirectorHint));
        }
        let label = self.t(Msg::EvenSound);
        switch(ui, &mut self.level, &label);
        let label = self.t(Msg::Lively);
        if switch(ui, &mut self.lively, &label).changed() {
            self.fade = self.lively;
        }
        small(ui, self.t(Msg::LivelyHint));
        self.style_part(ui);
    }

    /// Six styles, each shown on the first picture, like the filters on a phone.
    fn style_part(&mut self, ui: &mut egui::Ui) {
        // The name of the chosen one stands beside the heading, so the pictures need no labels.
        ui.label(egui::RichText::new(format!("{}: {}", self.t(Msg::Style), self.t(Msg::StyleName(self.style)))).strong());
        let first = self.files.first().cloned();
        // All six side by side: nothing to scroll or to look for.
        let size = ((ui.available_width() - 5.0 * 4.0) / 6.0).clamp(40.0, 64.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for style in convert::Style::ALL {
                let name = self.t(Msg::StyleName(style));
                let texture = first.as_ref().and_then(|file| self.styled_preview(ui.ctx(), file, style));
                let (area, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::click());
                match texture {
                    Some(texture) => {
                        egui::Image::new(&texture).corner_radius(12).paint_at(ui, area.shrink(2.0));
                    }
                    // Without a picture yet: a sample colour in that style.
                    None => {
                        let mut sample = [90, 150, 210, 255];
                        style.apply(&mut sample);
                        ui.painter().rect_filled(area.shrink(2.0), 12, egui::Color32::from_rgb(sample[0], sample[1], sample[2]));
                    }
                }
                let chosen = self.style == style;
                if chosen || response.has_focus() || response.hovered() {
                    let width = if chosen { 3.0 } else { 1.0 };
                    ui.painter().rect_stroke(area, 14, egui::Stroke::new(width, ACCENT), egui::StrokeKind::Inside);
                }
                response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen, name.clone()));
                if response.on_hover_text(name.clone()).clicked() {
                    self.style = style;
                }
            }
        });
        ui.add_space(4.0);
    }

    /// What the chosen device calls for. Nothing is changed here; see `follow_advice`.
    fn advice_part(&mut self, ui: &mut egui::Ui) {
        let best = self.advised();
        let (head, why) = match (self.purpose, best) {
            (Purpose::Ball, _) => (Msg::FixedSize, Some(Msg::BallPixels)),
            (_, None) => (Msg::AdviceNone, None),
            (purpose, Some((w, h))) => {
                let upright = self.advice() == Some((1080, 1920));
                let why = match purpose {
                    Purpose::Tv if upright => Msg::WhyUpright,
                    Purpose::Mobile if !upright => Msg::WhyWide,
                    _ => Msg::WhyFits,
                };
                (Msg::Advice(w, h), Some(why))
            }
        };
        let (head, why) = (self.t(head), why.map(|w| self.t(w)));
        let mut take = false;
        let other = best.filter(|b| (self.format.width, self.format.height) != *b);
        egui::Frame::NONE.fill(selected_fill(ui)).corner_radius(14).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(egui::RichText::new(head).strong()).wrap());
            if let Some(why) = why {
                small(ui, why);
            }
            if other.is_some() {
                let color = link(ui);
                take = text_button(ui, self.t(Msg::UseAdvice), color);
            }
        });
        if let (true, Some((w, h))) = (take, other) {
            (self.format.width, self.format.height) = (w, h);
            self.picked = false;
        }
        ui.add_space(4.0);
    }

    /// Size and quality; a memory ball has no choice in these.
    fn size_part(&mut self, ui: &mut egui::Ui) {
        // A platform decides the size itself.
        if self.purpose != Purpose::Social {
            self.size_choice(ui);
        }
        let choices = [convert::Quality::Normal, convert::Quality::High, convert::Quality::Best].map(|q| (q, self.t(quality_name(q))));
        if let Some(q) = setting(ui, self.t(Msg::QualityLabel), self.format.quality, &choices) {
            self.format.quality = q;
        }
        // Never sharper than the original; say so before a needlessly large file is made.
        let note = match self.enlarged_from() {
            Some((w, h)) => Some(Msg::Enlarged(w, h)),
            None => self.quality_wasted().then_some(Msg::QualityWasted),
        };
        if let Some(note) = note {
            let color = amber(ui);
            let text = egui::RichText::new(self.t(note)).small().color(color);
            ui.add(egui::Label::new(text).wrap());
        }
    }

    /// Which platform, the size it gets and how long it may be.
    fn social_part(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("Platform").strong());
        let combo = egui::ComboBox::from_id_salt("platform").selected_text(self.platform_name(self.platform))
            .width(ui.available_width()).height(420.0).show_ui(ui, |ui| {
                for i in 0..PLATFORMS.len() {
                    if ui.selectable_label(self.platform == i, self.platform_name(i)).clicked() {
                        self.set_platform(i);
                    }
                }
            });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Platform"));
        ui.add_space(4.0);
        let platform = &PLATFORMS[self.platform];
        let (w, h) = platform.size;
        let head = self.t(Msg::Advice(w, h));
        let why = self.t(if platform.own_advice { Msg::PlatformAdvice } else { Msg::PlatformUsual });
        let limit = platform.limit.map(|l| self.t(Msg::Longest(clock(f64::from(l)).trim_end_matches(".0").to_string())));
        let over = platform.limit.is_some_and(|l| self.combine && self.totals().result.is_some_and(|(_, s)| s > f64::from(l)));
        egui::Frame::NONE.fill(selected_fill(ui)).corner_radius(14).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(egui::RichText::new(head).strong()).wrap());
            small(ui, why);
            if let Some(limit) = limit {
                small(ui, limit);
            }
            if over {
                let color = danger(ui);
                ui.add(egui::Label::new(egui::RichText::new(self.t(Msg::OverLimit)).color(color).strong()).wrap());
            }
        });
        ui.add_space(4.0);
    }

    fn size_choice(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        ui.label(egui::RichText::new(Msg::SizeLabel.text(lang)).strong());
        let combo = egui::ComboBox::from_id_salt("size").selected_text(Msg::SizeName(self.format.width, self.format.height).text(lang))
            .width(ui.available_width()).show_ui(ui, |ui| {
                for &(w, h) in self.purpose.sizes() {
                    let chosen = (self.format.width, self.format.height) == (w, h);
                    if ui.selectable_label(chosen, Msg::SizeName(w, h).text(lang)).clicked() {
                        (self.format.width, self.format.height) = (w, h);
                        self.picked = true;
                    }
                }
            });
        combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, Msg::SizeLabel.text(lang)));
        if self.format.width > 1920 {
            small(ui, self.t(Msg::LargeHint));
        }
        ui.add_space(4.0);
    }

    /// Title, music, the time of photos and whether it becomes one video.
    fn extras_part(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let title = if self.title.trim().is_empty() { self.t(Msg::AddTitle) } else { self.title.trim().to_string() };
        let mut open_title = false;
        if self.combine && self.music.is_none() {
            ui.columns(2, |columns| {
                open_title = outlined(&mut columns[0], title.clone()).clicked();
                self.music_menu(&mut columns[1]);
            });
        } else {
            if self.combine {
                open_title = outlined(ui, title).clicked();
            }
            self.music_part(ui, ctx);
        }
        if open_title {
            self.close_player();
            self.title_open = true;
        }
        ui.add_space(4.0);
        if self.files.iter().any(|f| convert::is_photo(f)) {
            ui.horizontal(|ui| {
                ui.label(self.t(Msg::PhotoTime));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let range = convert::PHOTO_SECONDS_RANGE;
                    if step(ui, self.photo_seconds < *range.end(), "+", self.t(Msg::AllLonger)) {
                        self.photo_seconds += 1;
                    }
                    ui.label(self.t(Msg::Seconds(self.photo_seconds)));
                    if step(ui, self.photo_seconds > *range.start(), "-", self.t(Msg::AllShorter)) {
                        self.photo_seconds -= 1;
                    }
                });
            });
        }
        let combine = self.t(Msg::Combine);
        if switch(ui, &mut self.combine, &combine).changed() {
            self.set_combine();
        }
    }

    fn more(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        ui.label(Msg::SaveTo.text(lang));
        small(ui, self.output.clone());
        if ui.button(Msg::Change.text(lang)).clicked() {
            self.pick = Some(Pick::Output);
        }
        let (label, hint) = (self.t(Msg::UseGpu), self.t(Msg::GpuHint));
        switch(ui, &mut self.gpu, &label);
        small(ui, hint);
        let (label, hint) = (self.t(Msg::CardEncode), self.t(Msg::CardEncodeHint));
        switch(ui, &mut self.card_encode, &label);
        small(ui, hint);
    }

    /// One of the pieces that come with the app, or a song of your own.
    fn music_menu(&mut self, ui: &mut egui::Ui) {
        let title = self.t(Msg::ChooseMusic);
        ui.menu_button(title, |ui| {
            if ui.button(self.t(Msg::OwnMusic)).clicked() {
                self.pick = Some(Pick::Music);
                ui.close();
            }
            ui.separator();
            for (i, tune) in crate::tunes::TUNES.iter().enumerate() {
                let name = if self.lang == Lang::Nl { tune.name.0 } else { tune.name.1 };
                if ui.button(name).clicked() {
                    self.use_tune(i);
                    ui.close();
                }
            }
        });
    }

    fn music_part(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(music) = self.music.clone() else {
            self.music_menu(ui);
            ui.add_space(4.0);
            return;
        };
        ui.label(egui::RichText::new(self.t(Msg::Music)).strong());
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
            self.music_menu(ui);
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
        self.music_timeline(ui, &music);
        // Good as it is for most videos; the rest is one click away.
        let color = link(ui);
        if ui.add(egui::Button::new(egui::RichText::new(self.t(Msg::MoreMusic)).color(color)).frame(false)).clicked() {
            self.more_music = !self.more_music;
        }
        if !self.more_music {
            return;
        }
        let (music_label, video_label) = (self.t(Msg::MusicVolume), self.t(Msg::VideoVolume));
        ui.label(music_label);
        ui.add(egui::Slider::new(&mut self.music_volume, 0..=100).suffix("%"));
        ui.label(video_label);
        ui.add(egui::Slider::new(&mut self.video_volume, 0..=100).suffix("%"));
        let (a, b, c) = (self.t(Msg::SoftStart), self.t(Msg::SoftEnd), self.t(Msg::RepeatSong));
        let duck = self.t(Msg::Duck);
        switch(ui, &mut self.duck, &duck);
        small(ui, self.t(Msg::DuckHint));
        switch(ui, &mut self.music_fade_in, &a);
        switch(ui, &mut self.music_fade_out, &b);
        switch(ui, &mut self.music_repeat, &c);
        small(ui, self.t(Msg::MusicHint));
    }

    /// Which file is seen while which part of the song is heard.
    fn music_timeline(&mut self, ui: &mut egui::Ui, music: &std::path::Path) {
        if self.song.as_ref().is_none_or(|(path, _)| path != music) {
            let length = self.folders.tools().and_then(|t| convert::length(&t, music));
            self.song = Some((music.to_path_buf(), length));
        }
        let Some(song) = self.song.as_ref().and_then(|(_, length)| *length) else { return };
        let mut parts = Vec::new();
        if !self.title.trim().is_empty() {
            parts.push((self.t(Msg::RowTitle), f64::from(convert::TITLE_SECONDS)));
        }
        for (file, shared) in self.files.iter().zip(self.overlaps()) {
            let Some(lasts) = self.part_seconds(file) else { return };
            parts.push((convert::file_name(file), (lasts - shared).max(0.0)));
        }
        let total: f64 = parts.iter().map(|p| p.1).sum();
        if total <= 0.0 {
            return;
        }
        let time = |seconds: f64| clock(seconds.round()).trim_end_matches(".0").to_string();

        ui.add_space(8.0);
        let (area, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 44.0), egui::Sense::hover());
        let x = |seconds: f64| area.left() + area.width() * (seconds / total).min(1.0) as f32;
        let dim = sub(ui);
        // Above: the files of the video.
        let mut from = 0.0;
        for (i, (_, lasts)) in parts.iter().enumerate() {
            let block = egui::Rect::from_min_max(egui::pos2(x(from), area.top()), egui::pos2((x(from + lasts) - 1.0).max(x(from)), area.top() + 20.0));
            ui.painter().rect_filled(block, 4, dim.gamma_multiply(if i % 2 == 0 { 0.45 } else { 0.25 }));
            if block.width() >= 16.0 {
                ui.painter().text(block.center(), egui::Align2::CENTER_CENTER, (i + 1).to_string(), egui::FontId::proportional(13.0), ui.visuals().text_color());
            }
            from += lasts;
        }
        // Below: the music, once or repeated, with its soft start and end.
        let (top, bottom) = (area.top() + 26.0, area.bottom());
        let end = if self.music_repeat { total } else { song.min(total) };
        let mut start = 0.0;
        while start < end - 0.01 {
            let stop = (start + song).min(end);
            let mut shape = vec![egui::pos2(x(start), bottom)];
            let first = start == 0.0 && self.music_fade_in;
            let last = stop >= end - 0.01 && self.music_fade_out;
            let rise = if first { convert::FADE_IN.min((stop - start) / 2.0) } else { 0.0 };
            let fall = if last { convert::FADE_OUT.min((stop - start) / 2.0) } else { 0.0 };
            shape.push(egui::pos2(x(start + rise), top));
            shape.push(egui::pos2((x(stop - fall) - 1.0).max(x(start + rise)), top));
            shape.push(egui::pos2((x(stop) - 1.0).max(x(start)), bottom));
            ui.painter().add(egui::Shape::convex_polygon(shape, ACCENT, egui::Stroke::NONE));
            start += song.max(1.0);
        }
        // What is under the pointer.
        if let Some(pointer) = response.hover_pos() {
            let at = f64::from((pointer.x - area.left()) / area.width()) * total;
            let mut from = 0.0;
            for (i, (name, lasts)) in parts.iter().enumerate() {
                if at < from + lasts || i + 1 == parts.len() {
                    response.on_hover_text(format!("{} · {name}\n{} – {}", i + 1, time(from), time(from + lasts)));
                    break;
                }
                from += lasts;
            }
        }
        // And in words, for the part that needs attention: where the song ends.
        let during = |moment: f64| {
            let mut from = 0.0;
            parts.iter().find(|p| {
                from += p.1;
                moment < from
            }).map_or_else(String::new, |p| p.0.clone())
        };
        let text = if song >= total - 0.5 {
            Msg::SongLonger(time(song), time(total))
        } else if self.music_repeat {
            Msg::SongRepeats(time(song), during(song))
        } else {
            Msg::SongStops(time(song), during(song))
        };
        small(ui, self.t(text));
    }

    /// The picture of the player with play and pause under it.
    fn player_view(&mut self, ui: &mut egui::Ui) {
        // As wide as the column, in the shape of the video, but never more than half the window high.
        let width = ui.available_width();
        let shape = self.player.as_ref().map_or(1.5, |v| {
            let (w, h) = v.player.request.size();
            w as f32 / h as f32
        });
        let window = ui.ctx().content_rect().size();
        let share = if window.y > window.x { 0.24 } else { 0.36 };
        let height = (width / shape).min(window.y * share).max(180.0);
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
        ui.columns(2, |columns| {
            if wide(&mut columns[0], true, self.t(Msg::Turn), false).clicked() {
                edit.turns = (edit.turns + 1) % 4;
            }
            let size = egui::vec2(columns[1].available_width(), 32.0);
            let mirror = egui::Button::new(self.t(Msg::Mirror)).selected(edit.mirror).frame_when_inactive(true);
            if columns[1].add_sized(size, mirror).clicked() {
                edit.mirror = !edit.mirror;
            }
        });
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
            small(ui, self.t(Msg::Keeping(clock((end - start) / edit.speed.factor()))));
        }
        let color = link(ui);
        let label = egui::RichText::new(self.t(Msg::MoreEdits)).color(color);
        if ui.add(egui::Button::new(label).frame(false)).clicked() {
            self.more_edits = !self.more_edits;
        }
        if self.more_edits {
            ui.label(self.t(Msg::Tilt));
            ui.spacing_mut().slider_width = ui.available_width() - 80.0;
            let limit = convert::TILT;
            ui.add(egui::Slider::new(&mut edit.tilt, -limit..=limit).suffix("°"));
            if edit.tilt != 0 {
                small(ui, self.t(Msg::TiltHint));
            }
            let choices = [(-1i8, self.t(Msg::Darker)), (0, self.t(Msg::AsItIs)), (1, self.t(Msg::Lighter))];
            if let Some(v) = setting(ui, self.t(Msg::Brightness), edit.light, &choices) {
                edit.light = v;
            }
            if !photo {
                use convert::Speed;
                let choices = [(Speed::Slow, self.t(Msg::Slower)), (Speed::Normal, self.t(Msg::AsItIs)), (Speed::Fast, self.t(Msg::Faster))];
                if let Some(v) = setting(ui, self.t(Msg::SpeedLabel), edit.speed, &choices) {
                    edit.speed = v;
                }
                let mut sound = !edit.mute;
                if switch(ui, &mut sound, &self.t(Msg::OwnSound)).changed() {
                    edit.mute = !sound;
                }
                small(ui, self.t(Msg::SampleShows));
            }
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
            ui.columns(2, |columns| {
                let (earlier, later) = (self.t(Msg::Earlier), self.t(Msg::Later));
                let size = egui::vec2(columns[0].available_width(), 32.0);
                if columns[0].add_enabled(i > 0, egui::Button::new(earlier).min_size(size).wrap()).clicked() {
                    self.move_file(i, false);
                }
                if columns[1].add_enabled(i + 1 < self.files.len(), egui::Button::new(later).min_size(size).wrap()).clicked() {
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
        let behind = self.title_picture.clone().or_else(|| self.files.first().filter(|_| self.title_on_picture).cloned());
        if let Some(texture) = behind.and_then(|file| self.preview(ui.ctx(), &file)) {
            let size = texture.resolution_vec2();
            let fit = size * (area.width() / size.x).min(area.height() / size.y);
            let whole = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
            // Dimmed, as in the video, so that the words stay readable.
            ui.painter().image(texture.id(), egui::Rect::from_center_size(area.center(), fit), whole, egui::Color32::from_gray(140));
        }
        let lines = convert::title_lines(&self.title).join("\n");
        let mut job = egui::text::LayoutJob::simple(lines, egui::FontId::proportional(22.0), egui::Color32::WHITE, width - 16.0);
        job.halign = egui::Align::Center;
        let galley = ui.painter().layout_job(job);
        ui.painter().galley(egui::pos2(area.center().x, area.center().y - galley.size().y / 2.0), galley, egui::Color32::WHITE);
        let label = ui.label(self.t(Msg::TitleText));
        ui.add(egui::TextEdit::singleline(&mut self.title).char_limit(convert::TITLE_LENGTH).desired_width(f32::INFINITY))
            .labelled_by(label.id);
        small(ui, self.t(Msg::TitleHint));
        let choices = [(0, self.t(Msg::Black)), (1, self.t(Msg::FirstPicture)), (2, self.t(Msg::OwnPicture))];
        let current = if self.title_picture.is_some() { 2 } else { u8::from(self.title_on_picture) };
        if let Some(v) = setting(ui, self.t(Msg::Background), current, &choices) {
            if v == 2 {
                self.pick = Some(Pick::TitlePicture);
            } else {
                self.title_on_picture = v == 1;
                self.title_picture = None;
            }
        }
        if let Some(picture) = self.title_picture.clone() {
            small(ui, convert::file_name(&picture));
            let color = link(ui);
            if text_button(ui, self.t(Msg::OtherPicture), color) {
                self.pick = Some(Pick::TitlePicture);
            }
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
        // Two buttons share one row; narrow padding keeps their names on one line.
        ui.spacing_mut().button_padding.x = 4.0;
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
                let empty = self.files.is_empty();
                if !empty {
                    let totals = self.totals();
                    if let Some((bytes, seconds)) = totals.result {
                        let time = clock(seconds.round()).trim_end_matches(".0").to_string();
                        small(ui, self.t(Msg::Estimate { size: self.size_text(bytes), time, one: self.combine }));
                    } else if totals.measured < self.files.len() && self.meter.is_some() {
                        small(ui, self.t(Msg::Measuring { done: totals.measured, total: self.files.len() }));
                    }
                }
                // One blue button: the next thing to do. The status line under it says why it is off.
                let why = self.t(Msg::NoSelection);
                if wide(ui, idle && !empty, self.t(Msg::Start), true).on_disabled_hover_text(why).clicked() {
                    self.dialog = Some(Dialog::ConfirmMake);
                }
                let count = if empty { 1 } else { 2 };
                ui.columns(count, |columns| {
                    if !empty && wide(&mut columns[0], idle, self.t(Msg::Sample), false).clicked() {
                        self.start_sample(ctx);
                    }
                    let copy = wide(&mut columns[count - 1], idle && self.device, self.t(Msg::Copy), false);
                    if copy.on_disabled_hover_text(self.t(Msg::ConnectHint)).clicked() {
                        self.prepare_copy();
                    }
                });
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

    /// Says whether the video follows the dates, and where it does not.
    fn order_notice(&mut self, ui: &mut egui::Ui, idle: bool) {
        if !self.combine || self.files.len() < 2 {
            return;
        }
        let odd = self.odd.iter().filter(|&&odd| odd).count();
        let unsure = self.sources.iter().filter(|s| s.unsure()).count();
        if odd == 0 && unsure == 0 {
            return small(ui, self.t(Msg::AllByDate));
        }
        ui.horizontal_wrapped(|ui| {
            let color = amber(ui);
            if odd > 0 {
                ui.label(egui::RichText::new(self.t(Msg::OddCount(odd))).color(color));
            }
            if unsure > 0 {
                ui.label(egui::RichText::new(self.t(Msg::UnsureCount(unsure))).color(color))
                    .on_hover_text(self.t(Msg::UnsureHint));
            }
            if odd > 0 && ui.add_enabled(idle, egui::Button::new(self.t(Msg::PutByDate))).clicked() {
                self.oldest_first();
            }
        });
    }

    /// Whether a line needs a look, and what is known about its date.
    fn date_info(&self, i: usize) -> (bool, bool, String) {
        let source = self.sources.get(i).copied().unwrap_or(convert::DateSource::File);
        let odd = self.combine && self.odd.get(i).copied().unwrap_or(false);
        let mut hint = self.t(match source {
            convert::DateSource::Camera => Msg::DateFromCamera,
            convert::DateSource::Name => Msg::DateFromName,
            convert::DateSource::NameDay => Msg::DateFromNameDay,
            convert::DateSource::Number => Msg::DateFromNumber,
            convert::DateSource::File => Msg::DateFromFile,
        });
        if odd {
            hint = format!("{}\n{hint}", self.t(Msg::OddHint));
        }
        (odd, source.unsure(), hint)
    }

    /// The left side: the files of the new video, or the videos made earlier.
    fn list_side(&mut self, ui: &mut egui::Ui, fill_height: bool) {
        let idle = self.busy == Busy::Idle;
        self.newer_line(ui);
        ui.horizontal_wrapped(|ui| {
            let choices = [(false, self.t(Msg::ThisVideo)), (true, self.t(Msg::Made(self.history.len())))];
            if let Some(v) = segments(ui, self.show_history, &choices, false) {
                self.show_history = v;
                self.stop_showing();
            }
            if !self.show_history && !self.files.is_empty() && ui.add_enabled(idle, egui::Button::new(self.t(Msg::AddVideos))).clicked() {
                self.pick = Some(Pick::Files);
            }
            if ui.add_enabled(idle, egui::Button::new(self.t(Msg::NewVideo))).clicked() {
                self.ask_new();
            }
        });
        if self.show_history {
            return self.history_list(ui);
        }
        if self.files.is_empty() {
            return self.empty_list(ui, fill_height);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(self.t(Msg::FileCount(self.files.len()))).size(19.0).strong());
            let totals = self.totals();
            if let Some((_, seconds)) = totals.result {
                let time = clock(seconds.round()).trim_end_matches(".0").to_string();
                small(ui, self.t(Msg::Together(time)));
            }
            small(ui, self.t(Msg::NowSize(self.size_text(totals.bytes_now))));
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
            if ui.add_enabled(idle, egui::Button::new(self.t(Msg::Select)).selected(self.selecting)).clicked() {
                self.selecting = !self.selecting;
                self.checked.clear();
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
        self.order_notice(ui, idle);
        let search = self.search.to_lowercase();
        let files = self.files.clone();
        let wanted: Vec<usize> = (0..files.len()).filter(|&i| convert::file_name(&files[i]).to_lowercase().contains(&search)).collect();
        let pictures: Vec<_> = files.iter().map(|f| self.preview(ui.ctx(), f)).collect();
        let below = 48.0;
        let height = if fill_height { (ui.available_height() - below).max(120.0) } else { 360.0 };
        // Pictures as large as the window allows; smaller ones before falling back to a list.
        let large = if ui.ctx().content_rect().width() < SMALL { 138.0 } else { 180.0 };
        let width = ui.available_width() - 8.0;
        let rows = |cell: f32| wanted.len().div_ceil(((width / (cell + 8.0)) as usize).max(1)) as f32 * (cell + 28.0);
        let cell = if rows(large) <= height || self.settings.shape == Shape::Grid { large } else { 112.0 };
        let grid = !self.selecting && match self.settings.shape {
            Shape::Grid => true,
            Shape::List => false,
            // Pictures as long as they all fit, a list when there are more.
            Shape::Auto => rows(cell) <= height,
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
                            let response = thumbnail(ui, pictures[i].as_ref(), false, cell - 8.0, sense);
                            // The place in the video, and how long it lasts there.
                            let area = response.rect;
                            badge(ui, area.left_top() + egui::vec2(6.0, 6.0), egui::Align2::LEFT_TOP, &(i + 1).to_string());
                            let time = if convert::is_photo(file) {
                                Some(self.t(Msg::Seconds(self.seconds(file))))
                            } else {
                                self.lengths.get(file).copied().flatten().map(|length| {
                                    let edit = self.edits.get(file).copied().unwrap_or_default();
                                    let kept = (edit.end.unwrap_or(length).min(length) - edit.start).max(0.0) / edit.speed.factor();
                                    clock(kept.round()).trim_end_matches(".0").to_string()
                                })
                            };
                            if self.missing.contains(file) {
                                badge(ui, area.center(), egui::Align2::CENTER_CENTER, &self.t(Msg::NotFound));
                            } else if let Some(time) = time {
                                badge(ui, area.right_bottom() - egui::vec2(6.0, 6.0), egui::Align2::RIGHT_BOTTOM, &time);
                            }
                            if self.edits.contains_key(file) {
                                badge(ui, area.left_bottom() + egui::vec2(6.0, -6.0), egui::Align2::LEFT_BOTTOM, &self.t(Msg::Changed));
                            }
                            let (odd, unsure, hint) = self.date_info(i);
                            if odd || unsure {
                                badge(ui, area.right_top() + egui::vec2(-6.0, 6.0), egui::Align2::RIGHT_TOP, if odd { "!" } else { "?" });
                            }
                            let response = response.on_hover_text(hint);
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
                let (odd, unsure, hint) = self.date_info(i);
                if unsure {
                    note = format!("{} · {note}", self.t(Msg::DateUnsure));
                }
                if odd {
                    note = format!("{} · {note}", self.t(Msg::NotByDate));
                }
                if let Some(length) = self.lengths.get(file).copied().flatten().filter(|_| !photo) {
                    note = format!("{} · {note}", clock(length.round()).trim_end_matches(".0"));
                }
                let item = Item { warn: odd || unsure, name: convert::file_name(file), full: format!("{}\n{hint}", file.display()), note, picture: pictures[i].clone(), video: !photo };
                let mut clicked = false;
                let mut checked = self.checked.contains(file);
                let movable = idle && search.is_empty() && !self.selecting;
                let mut step = 0;
                let arrows = movable.then(|| Arrows { first: i == 0, last: i + 1 == files.len(), up: self.t(Msg::MoveUp), down: self.t(Msg::MoveDown) });
                let line = row(ui, movable.then_some(i), self.selected.as_ref() == Some(file), item, &mut clicked,
                    self.selecting.then_some(&mut checked), i + 1, arrows, &mut step);
                if step != 0 {
                    drag = i.checked_add_signed(step).map(|to| (i, to));
                }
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

    /// A line above the list when a newer version was found at start. It never interrupts.
    fn newer_line(&mut self, ui: &mut egui::Ui) {
        let Some(version) = self.newer_version() else { return };
        egui::Frame::NONE.fill(selected_fill(ui)).corner_radius(14).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(self.t(Msg::NewerReady(version)));
                if ui.add_enabled(self.busy == Busy::Idle, egui::Button::new(self.t(Msg::UpdateNow))).clicked() {
                    self.offer_update();
                }
            });
        });
    }

    /// Nothing added yet: one large place to drop files on, and the three steps.
    fn empty_list(&mut self, ui: &mut egui::Ui, fill_height: bool) {
        let idle = self.busy == Busy::Idle;
        let height = if fill_height { ui.available_height() } else { 260.0 };
        let (area, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::hover());
        let inner = area.shrink(1.0);
        let corners = [inner.left_top(), inner.right_top(), inner.right_bottom(), inner.left_bottom(), inner.left_top()];
        let line = egui::Stroke::new(1.5, sub(ui));
        ui.painter().extend(egui::Shape::dashed_line(&corners, line, 8.0, 6.0));
        let steps = area.width() >= 600.0 && area.height() >= 320.0;
        let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(area.shrink(20.0)));
        inside.vertical_centered(|ui| {
            ui.add_space((ui.available_height() / 2.0 - if steps { 110.0 } else { 70.0 }).max(0.0));
            title_text(ui, self.t(Msg::DropHere));
            small(ui, self.t(Msg::OwnFilesSafe));
            ui.add_space(8.0);
            let label = egui::RichText::new(self.t(Msg::SelectVideos)).color(egui::Color32::WHITE).strong().size(16.0);
            if ui.add_enabled(idle, egui::Button::new(label).fill(ACCENT).min_size(egui::vec2(240.0, 40.0))).clicked() {
                self.pick = Some(Pick::Files);
            }
            if steps {
                ui.add_space(20.0);
                for message in [Msg::HowPick, Msg::HowChoose, Msg::HowMake] {
                    small(ui, self.t(message));
                }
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
                let item = Item { warn: false, name: convert::file_name(file), full: file.display().to_string(), note: self.date(*date), picture: pictures[i].clone(), video: true };
                let mut clicked = false;
                row(ui, None, self.showing.as_ref() == Some(file), item, &mut clicked, None, 0, None, &mut 0);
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
