//! Drives the real window logic through its accessibility tree.
use momentreel::app::{App, Busy, Folders, Shape};
use momentreel::i18n::{Lang, Msg};
use momentreel::usb::Target;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

fn app(lang: Lang) -> (App, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("cbvc-ui-{}", uuid::Uuid::new_v4().simple()));
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), old_outputs: Vec::new(), videos: None, install: dir.clone() };
    (App::new(lang, folders), dir)
}

fn harness(mut app: App) -> Harness<'static, App> {
    // Most tests look at lines; the pictures have their own test.
    app.settings.shape = Shape::List;
    let files = !app.files.is_empty();
    let mut h = Harness::builder().with_size(egui::vec2(880.0, 700.0)).with_max_steps(64).build_ui_state(
        |ui, app: &mut App| {
            let ctx = ui.ctx().clone();
            app.poll(&ctx);
            app.view(ui);
        },
        app,
    );
    // Previews and measurements arrive from the background and move things; let them finish first.
    if files {
        for _ in 0..40 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        h.run();
    }
    h
}

#[test]
fn every_control_is_shown_in_both_languages() {
    for lang in [Lang::Nl, Lang::En] {
        let mut h = harness(app(lang).0);
        // The panel scrolls; a tall window shows all of it at once.
        h.set_size(egui::vec2(880.0, 1800.0));
        h.run();
        h.get_by_label(&Msg::MoreSettings.text(lang)).click();
        h.run();
        for msg in [Msg::Help, Msg::Purpose, Msg::ForTv, Msg::ForPhone, Msg::Picture, Msg::Transition, Msg::AddTitle, Msg::ChooseMusic,
            Msg::SelectVideos, Msg::Change, Msg::Fit, Msg::Fill, Msg::Combine, Msg::Start, Msg::Copy, Msg::DropHere, Msg::Ready] {
            h.get_by_label(&msg.text(lang));
        }
    }
}

#[test]
fn start_without_videos_explains_why() {
    let mut h = harness(app(Lang::En).0);
    // The button is off, and the screen says what to do first.
    h.get_by_label(&Msg::Ready.text(Lang::En));
    h.get_by_label("Make video…").click();
    h.run();
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().busy, Busy::Idle);
}

/// Every size of window shows the list, the settings and the main button inside the window.
#[test]
fn the_window_adapts_to_its_size() {
    for (w, h) in [(1368.0, 860.0), (912.0, 1368.0), (900.0, 640.0), (700.0, 500.0), (600.0, 900.0), (480.0, 800.0)] {
        for files in [0, 3] {
            let (mut a, dir) = app(Lang::Nl);
            let names: Vec<_> = (0..files).map(|i| dir.join(format!("{i}.mp4"))).collect();
            for n in &names {
                std::fs::write(n, "x").unwrap();
            }
            a.add_files(names);
            let mut h2 = harness(a);
            h2.set_size(egui::vec2(w, h));
            h2.run();
            let make = h2.get_by_label("Maak video…").rect();
            assert!(make.min.x >= 0.0 && make.max.x <= w && make.max.y <= h, "{w}x{h}: {make:?}");
            h2.get_by_label("Instellingen");
        }
    }
}

#[test]
fn only_video_files_are_added_once_and_can_be_reordered() {
    let (mut a, dir) = app(Lang::Nl);
    let names = ["a.mp4", "b.mov", "c.txt"].map(|n| dir.join(n));
    for n in &names {
        std::fs::write(n, "x").unwrap();
    }
    a.add_files(names.clone());
    a.add_files(names.clone());
    assert_eq!(a.files, vec![names[0].clone(), names[1].clone()]);
    let mut h = harness(a);
    // Choose the second file, then move it earlier.
    h.get_by_label("b.mov").click();
    h.run();
    h.get_by_label("Eerder in de video").click();
    h.run();
    assert_eq!(h.state().files, vec![names[1].clone(), names[0].clone()]);
}

#[test]
fn two_devices_require_a_choice_before_copying() {
    let (mut a, dir) = app(Lang::En);
    std::fs::write(dir.join("out").join("clip.mp4"), "data").unwrap();
    let targets: Vec<Target> = ["first", "second"].map(|n| {
        let video_folder = dir.join(n).join("VIDEO");
        std::fs::create_dir_all(&video_folder).unwrap();
        Target { label: n.to_string(), video_folder }
    }).to_vec();
    a.choose_target(targets, vec![dir.join("out").join("clip.mp4")]);
    let mut h = harness(a);
    h.get_by_label("second").click();
    h.run();
    h.get_by_label("Continue").click();
    h.run();
    assert_eq!(h.state().busy, Busy::Idle, "copying must wait for confirmation");
    h.get_by_label("Yes").click();
    for _ in 0..500 {
        h.step();
        if h.state().log.len() >= 2 && h.state().busy == Busy::Idle {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(dir.join("second/VIDEO/clip.mp4").is_file());
    assert!(!dir.join("first/VIDEO/clip.mp4").exists());
}

#[test]
fn earlier_videos_are_listed_only_while_they_exist() {
    let (mut a, dir) = app(Lang::En);
    let video = dir.join("out").join("made.mp4");
    std::fs::write(&video, "x").unwrap();
    a.refresh_history();
    assert_eq!(a.history.len(), 1);
    let mut h = harness(a);
    h.get_by_label("Made earlier (1)").click();
    h.run();
    h.get_by_label("made.mp4");
    drop(h);
    let (mut b, dir) = app(Lang::En);
    assert!(b.history.is_empty());
    b.output = dir.join("nowhere").display().to_string();
    b.refresh_history();
    assert!(b.history.is_empty());
}

#[test]
fn photos_have_a_time_and_lines_can_be_dragged() {
    let (mut a, dir) = app(Lang::En);
    let names = ["a.jpg", "b.mp4", "c.png"].map(|n| dir.join(n));
    for (age, n) in [(300, &names[0]), (200, &names[1]), (100, &names[2])] {
        std::fs::write(n, "x").unwrap();
        let time = std::time::SystemTime::now() - std::time::Duration::from_secs(age);
        std::fs::File::options().write(true).open(n).unwrap().set_modified(time).unwrap();
    }
    a.add_files(names.clone());
    let order = a.files.clone();
    let mut h = harness(a);
    // Tall enough for the whole side panel, so that the pointer reaches every button.
    h.set_size(eframe::egui::vec2(880.0, 1800.0));
    h.run();
    h.get_by_label("Show all photos longer").click();
    h.run();
    let first = order[0].file_name().unwrap().to_string_lossy().into_owned();
    h.get_by_label(&first).click();
    h.run();
    h.get_by_label("Show this photo shorter").click();
    h.run();
    h.get_by_label("Done").click();
    h.run();
    assert_eq!(h.state().photo_seconds, 5);
    assert_eq!(h.state().own_seconds.len(), 1);
    // Drag the first line onto the last one.
    let name = |p: &std::path::PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
    let from = h.get_by_label(&name(&order[0])).rect().center();
    let to = h.get_by_label(&name(&order[2])).rect().center();
    h.drag_at(from);
    h.run();
    h.hover_at(to);
    h.run();
    h.drop_at(to);
    h.run();
    assert_eq!(h.state().files, vec![order[1].clone(), order[2].clone(), order[0].clone()]);
    h.get_by_label("Sort").click();
    h.run();
    h.get_by_label("Oldest first").click();
    h.run();
    assert_eq!(h.state().files, order);
}

#[test]
fn the_ball_is_the_default_and_each_device_fills_in_its_own_choices() {
    use momentreel::app::Purpose;
    use momentreel::convert::{Output, Quality};
    let mut h = harness(app(Lang::En).0);
    assert_eq!((h.state().purpose, h.state().format), (Purpose::Ball, Output::BALL));
    // A ball has no choice of size or quality.
    assert!(h.query_by_label("Size").is_none() && h.query_by_label("Quality").is_none());
    for (name, width, height, quality, fade, seconds) in [("TV", 1920, 1080, Quality::High, true, 5),
        ("Mobile", 1080, 1920, Quality::Normal, false, 3), ("Memory ball", 480, 480, Quality::Normal, false, 4)] {
        h.get_by_label(name).scroll_to_me();
        h.run();
        h.get_by_label(name).click();
        h.run();
        let s = h.state();
        assert_eq!((s.format.width, s.format.height, s.format.quality, s.fade, s.photo_seconds, s.fill),
            (width, height, quality, fade, seconds, false), "{name}");
    }
}

#[test]
fn a_platform_fills_in_its_own_size() {
    use momentreel::app::{Purpose, PLATFORMS};
    let mut h = harness(app(Lang::En).0);
    h.get_by_label("Socials").click();
    h.run();
    assert_eq!((h.state().purpose, h.state().format.width, h.state().format.height), (Purpose::Social, 1920, 1080));
    for (i, platform) in PLATFORMS.iter().enumerate() {
        h.state_mut().set_platform(i);
        h.run();
        assert_eq!((h.state().format.width, h.state().format.height), platform.size);
        assert!(momentreel::convert::SIZES.contains(&platform.size), "{}", platform.name.1);
    }
}

#[test]
fn making_asks_first_and_a_new_video_starts_empty() {
    use momentreel::app::Purpose;
    let (mut a, dir) = app(Lang::En);
    let video = dir.join("a.mp4");
    std::fs::write(&video, "x").unwrap();
    a.add_files([video.clone()]);
    a.title = "Summer".into();
    let mut h = harness(a);
    h.get_by_label("TV").click();
    h.run();
    h.get_by_label("Make video…").click();
    h.run();
    h.get_by_label("Is this right?");
    h.get_by_label("1920 × 1080");
    h.get_by_label("Adjust").click();
    h.run();
    assert_eq!(h.state().busy, Busy::Idle);
    assert!(h.state().dialog.is_none());
    h.get_by_label("New video").click();
    h.run();
    h.get_by_label("No").click();
    h.run();
    assert_eq!(h.state().files.len(), 1);
    h.get_by_label("New video").click();
    h.run();
    h.get_by_label("Yes").click();
    h.run();
    let s = h.state();
    assert!(s.files.is_empty() && s.title.is_empty() && !s.fade);
    assert_eq!((s.purpose, s.format), (Purpose::Ball, momentreel::convert::Output::BALL));
    assert!(video.is_file(), "the source stays");
}

#[test]
fn skipped_and_removed_files_are_handled() {
    let (mut a, dir) = app(Lang::En);
    let (video, text) = (dir.join("a.mp4"), dir.join("b.txt"));
    std::fs::write(&video, "x").unwrap();
    std::fs::write(&text, "x").unwrap();
    a.add_files([video, text]);
    assert_eq!(a.status, Msg::Skipped(1));
    a.remove_file(0);
    a.remove_file(5);
    assert!(a.files.is_empty());
}

#[test]
fn choosing_a_file_shows_its_own_choices_and_they_can_be_undone() {
    let (mut a, dir) = app(Lang::En);
    let video = dir.join("clip.mp4");
    std::fs::write(&video, "x").unwrap();
    a.add_files([video.clone()]);
    let mut h = harness(a);
    h.get_by_label("clip.mp4").click();
    h.run();
    assert_eq!(h.state().selected.as_ref(), Some(&video));
    h.get_by_label("Turn").click();
    h.run();
    assert_eq!(h.state().edits[&video].turns, 1);
    h.get_by_label("Put back as it was").click();
    h.run();
    assert!(h.state().edits.is_empty());
    h.get_by_label("Remove from list").click();
    h.run();
    assert!(h.state().files.is_empty() && h.state().selected.is_none());
}

#[test]
fn a_title_can_be_set_and_removed() {
    let mut h = harness(app(Lang::En).0);
    h.get_by_label("Add a title").click();
    h.run();
    h.state_mut().title = "Summer".into();
    h.run();
    h.get_by_label("Done").click();
    h.run();
    h.get_by_label("Summer").click();
    h.run();
    h.get_by_label("No title").click();
    h.run();
    assert!(h.state().title.is_empty() && !h.state().title_open);
}

#[test]
fn several_files_can_be_removed_at_once() {
    let (mut a, dir) = app(Lang::En);
    let names = ["a.mp4", "b.mp4"].map(|n| dir.join(n));
    for n in &names {
        std::fs::write(n, "x").unwrap();
    }
    a.add_files(names);
    let mut h = harness(a);
    h.get_by_label("Choose several").click();
    h.run();
    h.get_by_label("Select all").click();
    h.run();
    h.get_by_label("Remove 2 from the list").click();
    h.run();
    assert!(h.state().files.is_empty());
}

#[test]
fn theme_and_text_size_are_kept_for_the_next_start() {
    use momentreel::app::{load, TextSize, ThemeChoice};
    let dir = std::env::temp_dir().join(format!("cbvc-ui-{}", uuid::Uuid::new_v4().simple()));
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), old_outputs: Vec::new(), videos: None, install: dir.clone() };
    let mut h = harness(App::new(Lang::En, folders.clone()));
    h.run();
    assert!(!dir.join("settings.json").exists(), "nothing is written without a change");
    h.state_mut().settings.theme = ThemeChoice::Dark;
    h.state_mut().settings.text = TextSize::Small;
    h.run();
    let (settings, lang) = load(&folders);
    assert_eq!((settings.theme, settings.text, lang), (ThemeChoice::Dark, TextSize::Small, Some(Lang::En)));
}

#[test]
fn pictures_can_be_dragged_too() {
    let (mut a, dir) = app(Lang::En);
    let names = ["a.mp4", "b.mp4"].map(|n| dir.join(n));
    for n in &names {
        std::fs::write(n, "x").unwrap();
    }
    a.add_files(names);
    let order = a.files.clone();
    let mut h = harness(a);
    h.state_mut().settings.shape = Shape::Grid;
    h.run();
    let name = |p: &std::path::PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
    let picture = |h: &Harness<'static, App>, n: &str| h.get_by_role_and_label(egui::Role::Button, n).rect().center();
    let from = picture(&h, &name(&order[0]));
    let to = picture(&h, &name(&order[1]));
    h.drag_at(from);
    h.run();
    h.hover_at(to);
    h.run();
    h.drop_at(to);
    h.run();
    assert_eq!(h.state().files, vec![order[1].clone(), order[0].clone()]);
}

#[test]
fn the_list_can_be_sorted_and_the_order_is_kept() {
    let (mut a, dir) = app(Lang::Nl);
    let names = ["b.mp4", "a.mp4", "c.mp4"].map(|n| dir.join(n));
    for n in &names {
        std::fs::write(n, "x").unwrap();
    }
    a.add_files(names.clone());
    let mut h = harness(a);
    h.get_by_label("Sorteren").click();
    h.run();
    h.get_by_label("Op naam").click();
    h.run();
    assert_eq!(h.state().files, vec![names[1].clone(), names[0].clone(), names[2].clone()]);
}

#[test]
fn the_width_of_the_settings_column_is_remembered() {
    let (a, dir) = app(Lang::Nl);
    std::fs::write(dir.join("settings.json"), r#"{"side_width":440}"#).unwrap();
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), old_outputs: Vec::new(), videos: None, install: dir.clone() };
    drop(a);
    assert_eq!(momentreel::app::load(&folders).0.side, 440);
    let mut h = harness(App::new(Lang::Nl, folders));
    h.run();
    assert_eq!(h.state().settings.side, 440);
}

#[test]
fn the_taskbar_follows_the_work_and_the_size_is_shown() {
    use momentreel::platform::Taskbar;
    let (mut a, dir) = app(Lang::Nl);
    let photo = dir.join("foto.jpg");
    std::fs::write(&photo, vec![0u8; 3 << 20]).unwrap();
    a.add_files([photo]);
    assert_eq!(a.progress_shown(), Taskbar::Off);
    let totals = a.totals();
    assert_eq!(totals.bytes_now, 3 << 20);
    // One photo of four seconds at the memory ball's rate, picture and sound.
    assert_eq!(totals.result, Some((664_000, 4.0)));
    let mut h = harness(a);
    h.run();
    h.get_by_label("bestanden 3 MB");
    h.get_by_label("Je video: ongeveer 1 MB, speelduur 0:04");
}

#[test]
fn files_of_a_second_start_arrive_in_the_open_window() {
    let (a, dir) = app(Lang::En);
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), old_outputs: Vec::new(), videos: None, install: dir.clone() };
    let clip = dir.join("later.mp4");
    std::fs::write(&clip, "x").unwrap();
    momentreel::app::hand_over(&folders, std::slice::from_ref(&clip)).unwrap();
    let mut h = harness(a);
    for _ in 0..100 {
        h.step();
        if !h.state().files.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(h.state().files, vec![clip]);
    assert!(std::fs::read_dir(dir.join("temp")).unwrap().flatten().all(|f| !f.file_name().to_string_lossy().starts_with("handover-")));
}

#[test]
fn the_list_and_what_was_done_with_it_survive_closing() {
    let (mut a, dir) = app(Lang::Nl);
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), old_outputs: Vec::new(), videos: None, install: dir.clone() };
    let names = ["a.mp4", "b.mp4"].map(|n| dir.join(n));
    for n in &names {
        std::fs::write(n, "x").unwrap();
    }
    a.add_files(names.clone());
    a.sort(momentreel::app::Order::Newest);
    a.edits.insert(names[0].clone(), momentreel::convert::Edit { turns: 1, start: 2.0, end: Some(5.0), ..Default::default() });
    a.title = "Zomer".into();
    let order = a.files.clone();
    a.keep_list();
    drop(a);
    std::fs::remove_file(&names[1]).unwrap();
    let again = App::new(Lang::Nl, folders);
    assert_eq!(again.files, order);
    assert_eq!(again.edits[&names[0]].turns, 1);
    assert_eq!(again.edits[&names[0]].end, Some(5.0));
    assert_eq!(again.title, "Zomer");
    let mut h = harness(again);
    h.run();
    h.get_by_label("Je vorige lijst staat klaar (2 bestanden).");
}

#[test]
fn clearing_asks_first_and_skipped_files_are_named() {
    let (mut a, dir) = app(Lang::Nl);
    let names = ["a.mp4", "notitie.txt"].map(|n| dir.join(n));
    for n in &names {
        std::fs::write(n, "x").unwrap();
    }
    a.add_files(names);
    let mut h = harness(a);
    h.run();
    h.get_by_label("Welke bestanden?").click();
    h.run();
    h.get_by_label("notitie.txt");
    h.get_by_label("OK").click();
    h.run();
    h.get_by_label("Lijst leegmaken").click();
    h.run();
    h.get_by_label("Nee").click();
    h.run();
    assert_eq!(h.state().files.len(), 1);
    h.get_by_label("Lijst leegmaken").click();
    h.run();
    h.get_by_label("Ja").click();
    h.run();
    assert!(h.state().files.is_empty());
}

#[test]
fn a_long_list_has_months() {
    let (mut a, dir) = app(Lang::Nl);
    let names: Vec<_> = (0..9).map(|i| dir.join(format!("{i}.mp4"))).collect();
    for n in &names {
        std::fs::write(n, "x").unwrap();
    }
    a.add_files(names);
    let now: chrono::DateTime<chrono::Local> = std::time::SystemTime::now().into();
    let months = ["Januari", "Februari", "Maart", "April", "Mei", "Juni", "Juli", "Augustus", "September", "Oktober", "November", "December"];
    let mut h = harness(a);
    h.run();
    h.get_by_label(&format!("{} {}", months[chrono::Datelike::month0(&now) as usize], chrono::Datelike::year(&now)));
}

#[test]
fn a_newer_version_is_offered_without_interrupting() {
    use momentreel::update::{Installer, Release};
    let (mut a, dir) = app(Lang::En);
    let installer = Installer { url: "https://example.invalid/x.exe".into(), size: 2 << 20, sha256: Some("00".into()) };
    // Not newer, or without a checksum: nothing is shown.
    a.found_release(Release { version: "0.1.0".into(), installer: Some(installer.clone()) });
    a.found_release(Release { version: "99.0.0".into(), installer: Some(Installer { sha256: None, ..installer.clone() }) });
    assert_eq!(a.newer_version(), None);
    a.found_release(Release { version: "99.0.0".into(), installer: Some(installer) });
    let mut h = harness(a);
    h.run();
    assert!(h.state().dialog.is_none(), "no question before the user asks for it");
    h.get_by_label("Version 99.0.0 is available.");
    h.get_by_label("Update").click();
    h.run();
    h.get_by_label("No").click();
    h.run();
    assert_eq!(h.state().busy, Busy::Idle);
    // Turning the look at start off is kept.
    h.state_mut().settings.no_start_check = true;
    h.run();
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), old_outputs: Vec::new(), videos: None, install: dir.clone() };
    assert!(momentreel::app::load(&folders).0.no_start_check);
}

#[test]
fn a_size_is_advised_from_the_files_for_the_chosen_device() {
    use momentreel::convert::Output;
    // The build machine has FFmpeg only in the folder that FFMPEG_DIR names, laid out as installed.
    let bin = std::env::var_os("FFMPEG_DIR").map(std::path::PathBuf::from);
    let dir = std::env::temp_dir().join(format!("cbvc-ui-{}", uuid::Uuid::new_v4().simple()));
    let install = bin.as_deref().and_then(|b| b.parent()?.parent()).map_or_else(|| dir.clone(), Into::into);
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), old_outputs: Vec::new(), videos: None, install };
    let mut a = App::new(Lang::En, folders);
    std::fs::create_dir_all(&dir).unwrap();
    let photo = dir.join("big.jpg");
    let ffmpeg = bin.map_or_else(|| "ffmpeg".into(), |b| b.join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX)));
    let made = std::process::Command::new(ffmpeg)
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "color=red:size=4000x3000", "-frames:v", "1", "-update", "1"]).arg(&photo).status().unwrap();
    assert!(made.success());
    a.add_files([photo]);
    let mut h = harness(a);
    for _ in 0..200 {
        h.step();
        if h.state().advice().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    h.run();
    assert_eq!(h.state().format, Output::BALL, "adding files changes nothing for the ball");
    h.get_by_label("TV").click();
    h.run();
    h.get_by_label("Advised: Landscape 4K (3840 × 2160)");
    assert_eq!((h.state().format.width, h.state().format.height), (3840, 2160));
}

#[test]
fn another_order_is_shown_and_can_be_put_back() {
    let (mut a, dir) = app(Lang::En);
    std::fs::create_dir_all(&dir).unwrap();
    let files: Vec<_> = ["IMG_20260101_100000.jpg", "IMG_20260102_100000.jpg", "IMG_20260103_100000.jpg"].iter().map(|n| dir.join(n)).collect();
    for file in &files {
        std::fs::write(file, b"x").unwrap();
    }
    a.add_files([files[0].clone(), files[2].clone()]);
    a.move_to(1, 0);
    // A file added to an own order goes in at its date.
    a.add_files([files[1].clone()]);
    assert_eq!(a.files, [files[1].clone(), files[2].clone(), files[0].clone()]);
    assert_eq!(a.odd, [false, false, true]);
    let mut h = harness(a);
    h.get_by_label(&Msg::OddCount(1).text(Lang::En));
    h.get_by_label(&Msg::PutByDate.text(Lang::En)).click();
    h.run();
    assert_eq!(h.state().files, files);
    h.get_by_label(&Msg::AllByDate.text(Lang::En));
}

#[test]
fn a_size_above_the_originals_is_pointed_out() {
    // The build machine has FFmpeg only in the folder that FFMPEG_DIR names, laid out as installed.
    let bin = std::env::var_os("FFMPEG_DIR").map(std::path::PathBuf::from);
    let dir = std::env::temp_dir().join(format!("cbvc-ui-{}", uuid::Uuid::new_v4().simple()));
    let install = bin.as_deref().and_then(|b| b.parent()?.parent()).map_or_else(|| dir.clone(), Into::into);
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), old_outputs: Vec::new(), videos: None, install };
    let mut a = App::new(Lang::Nl, folders);
    std::fs::create_dir_all(&dir).unwrap();
    let small = dir.join("small.png");
    let ffmpeg = bin.map_or_else(|| "ffmpeg".into(), |b| b.join(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX)));
    assert!(std::process::Command::new(ffmpeg)
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=640x480", "-frames:v", "1", "-update", "1"]).arg(&small).status().unwrap().success());
    a.add_files(vec![small]);
    let mut h = harness(a);
    for _ in 0..200 {
        h.step();
        if h.state().advice().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert_eq!(h.state().enlarged_from(), None, "the memory ball is smaller than the photo");
    h.state_mut().format.width = 1920;
    h.state_mut().format.height = 1080;
    assert_eq!(h.state().enlarged_from(), Some((640, 480)));
    h.state_mut().format.quality = momentreel::convert::Quality::Best;
    assert!(h.state().quality_wasted());
}
