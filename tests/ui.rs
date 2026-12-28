//! Drives the real window logic through its accessibility tree.
use crystalball_videoconverter::app::{App, Busy, Folders};
use crystalball_videoconverter::i18n::{Lang, Msg};
use crystalball_videoconverter::usb::Target;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;

fn app(lang: Lang) -> (App, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("cbvc-ui-{}", uuid::Uuid::new_v4().simple()));
    let folders = Folders { temp: dir.join("temp"), output: dir.join("out"), videos: None, install: dir.clone() };
    (App::new(lang, folders), dir)
}

fn harness(app: App) -> Harness<'static, App> {
    Harness::builder().with_size(egui::vec2(880.0, 700.0)).build_ui_state(
        |ui, app: &mut App| {
            let ctx = ui.ctx().clone();
            app.poll(&ctx);
            app.view(ui);
        },
        app,
    )
}

#[test]
fn every_control_is_shown_in_both_languages() {
    for lang in [Lang::Nl, Lang::En] {
        let h = harness(app(lang).0);
        for msg in [Msg::Title, Msg::Step1, Msg::Step2, Msg::Step3, Msg::AddVideos, Msg::Change,
            Msg::Fit, Msg::Fill, Msg::Combine, Msg::Start, Msg::Copy, Msg::CheckUpdates, Msg::Details, Msg::Ready] {
            h.get_by_label(&msg.text(lang));
        }
    }
}

#[test]
fn start_without_videos_explains_why() {
    let mut h = harness(app(Lang::En).0);
    h.get_by_label("Make video").click();
    h.run();
    h.get_by_label("First add a video in step 1.");
    h.get_by_label("OK").click();
    h.run();
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().busy, Busy::Idle);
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
    // The second row's "earlier" button.
    h.get_all_by_label("Eerder afspelen").nth(1).unwrap().click();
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
    let h = harness(a);
    h.get_by_label("Made earlier");
    h.get_by_label("Play");
    drop(h);
    let (mut b, dir) = app(Lang::En);
    assert!(b.history.is_empty());
    b.output = dir.join("nowhere").display().to_string();
    b.refresh_history();
    assert!(b.history.is_empty());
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
