// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crystalball_videoconverter::{app, i18n::Lang};
use eframe::egui;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let lang = match args.iter().position(|a| a == "--lang").and_then(|i| args.get(i + 1)) {
        Some(v) if v == "en" => Lang::En,
        _ => Lang::Nl,
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(app::title())
        .with_inner_size([880.0, 700.0])
        .with_min_inner_size([720.0, 560.0])
        .with_drag_and_drop(true);
    if let Some(icon) = app::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    eframe::run_native(
        "Crystal Ball Video Converter",
        options,
        Box::new(move |cc| {
            app::setup_style(&cc.egui_ctx);
            let mut application = app::App::new(lang, app::Folders::from_system());
            // Videos passed on the command line (or dropped on the exe) start in the list.
            let files: Vec<std::path::PathBuf> = args.iter().skip(1).map(Into::into).collect();
            if files.iter().any(|f| f.is_file()) {
                application.add_files(files);
            }
            Ok(Box::new(application))
        }),
    )
}
