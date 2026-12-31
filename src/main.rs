// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use momentreel::{app, i18n::Lang, platform};
use eframe::egui;
use eframe::egui_wgpu::WgpuSetup;
use eframe::wgpu::Backends;
use std::sync::atomic::{AtomicBool, Ordering};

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

/// Set once the window exists; a later panic is not a start-up problem.
static STARTED: AtomicBool = AtomicBool::new(false);

/// The application has no console, so a failed start has to be shown in a window.
fn report_start_failure(detail: &str) {
    let log = std::env::temp_dir().join("MomentReel-error.txt");
    let _ = std::fs::write(&log, detail);
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("MomentReel")
        .set_description(format!(
            "De app kon niet starten.\nThe application could not start.\n\n{detail}\n\n{}",
            log.display()
        ))
        .show();
}

fn main() -> eframe::Result {
    std::panic::set_hook(Box::new(|info| {
        if STARTED.load(Ordering::SeqCst) {
            // Panics in worker threads are caught and shown in the window; keep the details.
            let _ = std::fs::write(std::env::temp_dir().join("MomentReel-error.txt"), info.to_string());
        } else {
            report_start_failure(&info.to_string());
        }
    }));
    let args: Vec<String> = std::env::args().collect();
    // --lang wins over the language chosen last time.
    let lang = match args.iter().position(|a| a == "--lang").and_then(|i| args.get(i + 1)) {
        Some(v) if v == "en" => Lang::En,
        Some(_) => Lang::Nl,
        None => app::load(&app::Folders::from_system()).1
            .unwrap_or_else(|| if platform::system_dutch() { Lang::Nl } else { Lang::En }),
    };
    // One window at a time: a second start only brings the first one forward, with its files.
    if !platform::first_instance() {
        let files: Vec<std::path::PathBuf> = args.iter().skip(1).map(std::path::PathBuf::from).filter(|f| f.is_file()).collect();
        platform::allow_foreground();
        let _ = app::hand_over(&app::Folders::from_system(), &files);
        return Ok(());
    }
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(app::title())
        .with_inner_size([1040.0, 720.0])
        .with_min_inner_size([480.0, 400.0])
        .with_drag_and_drop(true);
    if let Some(icon) = app::window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions { viewport, centered: true, wgpu_options: graphics(), ..Default::default() };
    let result = eframe::run_native(
        "MomentReel",
        options,
        Box::new(move |cc| {
            STARTED.store(true, Ordering::SeqCst);
            app::setup_style(&cc.egui_ctx);
            let mut application = app::App::new(lang, app::Folders::from_system());
            // Videos passed on the command line (or dropped on the exe) start in the list.
            let files: Vec<std::path::PathBuf> = args.iter().skip(1).map(Into::into).collect();
            if files.iter().any(|f| f.is_file()) {
                application.add_files(files);
            }
            if !application.settings.no_start_check {
                application.look_for_update(&cc.egui_ctx);
            }
            Ok(Box::new(application))
        }),
    );
    if let Err(error) = &result {
        report_start_failure(&error.to_string());
    }
    result
}
