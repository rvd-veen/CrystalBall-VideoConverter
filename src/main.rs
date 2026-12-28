// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crystalball_videoconverter::{app, i18n::Lang};
use eframe::egui;
use eframe::egui_wgpu::WgpuSetup;
use eframe::wgpu::Backends;

/// Direct3D 12 and OpenGL only. Vulkan is left out: Intel's Vulkan driver (igvk64.dll) crashed
/// the application at start-up, and such a crash cannot be caught. `WGPU_BACKEND` still overrides.
fn graphics() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut configuration = eframe::egui_wgpu::WgpuConfiguration::default();
    if cfg!(windows) {
        if let WgpuSetup::CreateNew(setup) = &mut configuration.wgpu_setup {
            setup.instance_descriptor.backends = Backends::from_env().unwrap_or(Backends::DX12 | Backends::GL);
        }
    }
    configuration
}

/// The application has no console, so a failed start has to be shown in a window.
fn report_start_failure(detail: &str) {
    let log = std::env::temp_dir().join("CrystalBallVideoConverter-error.txt");
    let _ = std::fs::write(&log, detail);
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Crystal Ball Video Converter")
        .set_description(format!(
            "De app kon niet starten.\nThe application could not start.\n\n{detail}\n\n{}",
            log.display()
        ))
        .show();
}

fn main() -> eframe::Result {
    std::panic::set_hook(Box::new(|info| report_start_failure(&info.to_string())));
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
    let options = eframe::NativeOptions { viewport, centered: true, wgpu_options: graphics(), ..Default::default() };
    let result = eframe::run_native(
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
    );
    if let Err(error) = &result {
        report_start_failure(&error.to_string());
    }
    result
}
