use momentreel::{convert, i18n::*, platform, update, usb};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cbvc-{name}-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn recording_date_in_the_file_wins_over_the_file_date() {
    use momentreel::convert::{recorded, sort_oldest_first};
    let movie = |unix: u64| {
        let bx = |kind: &[u8], body: &[u8]| [&(body.len() as u32 + 8).to_be_bytes()[..], kind, body].concat();
        let mvhd = [&[0u8; 4][..], &((unix + 2_082_844_800) as u32).to_be_bytes(), &[0; 4]].concat();
        [bx(b"ftyp", b"isom"), bx(b"moov", &bx(b"mvhd", &mvhd))].concat()
    };
    let dir = std::env::temp_dir().join(format!("cbvc-date-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    let (newer, older, plain) = (dir.join("newer.mp4"), dir.join("older.mov"), dir.join("plain.avi"));
    std::fs::write(&older, movie(1_600_000_000)).unwrap();
    std::fs::write(&newer, movie(1_700_000_000)).unwrap();
    std::fs::write(&plain, "x").unwrap();
    assert_eq!(recorded(&plain), None);
    // The file without a recording date counts with its file date, which is today.
    let mut files = vec![plain.clone(), newer.clone(), older.clone()];
    sort_oldest_first(&mut files);
    assert_eq!(files, vec![older, newer, plain]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn names_are_sanitised_like_before() {
    assert_eq!(convert::safe_base_name("Mijn video (1)!"), "Mijn_video_1");
    assert_eq!(convert::safe_base_name("één-twee_3"), "één-twee_3");
    assert_eq!(convert::safe_base_name("***"), "Video");
}

#[test]
fn video_extensions() {
    assert!(convert::is_video(Path::new("a.MP4")));
    assert!(convert::is_video(Path::new("a.3gp")));
    assert!(!convert::is_video(Path::new("a.jpg")));
}

#[test]
fn versions() {
    assert_eq!(update::is_newer("v2.0.0", "1.0.8"), Some(true));
    assert_eq!(update::is_newer("1.0.6", "2.0.0"), Some(false));
    assert_eq!(update::is_newer("2.0.0", "2.0.0"), Some(false));
    assert_eq!(update::is_newer("nightly", "2.0.0"), None);
}

#[test]
fn release_json() {
    let r = update::parse(r#"{"tag_name":"v2.1.0","assets":[{"name":"notes.txt","size":1,"browser_download_url":"https://x/n"},
        {"name":"CrystalBall-Video-Converter-Setup-2.1.0.exe","size":5,"browser_download_url":"https://x/s.exe","digest":"sha256:ABCD"}]}"#).unwrap();
    assert_eq!(r.version, "2.1.0");
    assert_eq!(r.installer, Some(update::Installer { url: "https://x/s.exe".into(), size: 5, sha256: Some("abcd".into()) }));
}

#[test]
#[ignore = "uses the network"]
fn live_release_and_download() {
    let release = update::latest().unwrap();
    let update::Installer { url, size, sha256 } = release.installer.expect("installer asset");
    let file = temp("dl").join("setup.exe");
    assert_eq!(update::download(&url, size, &sha256.expect("digest"), &file).unwrap(), None);
    assert_eq!(std::fs::metadata(&file).unwrap().len(), size);
}

#[test]
fn moving_never_overwrites() {
    let dir = temp("move");
    std::fs::write(dir.join("a"), "new").unwrap();
    std::fs::write(dir.join("b"), "old").unwrap();
    assert!(platform::move_no_replace(&dir.join("a"), &dir.join("b")).is_err());
    assert_eq!(std::fs::read_to_string(dir.join("b")).unwrap(), "old");
    assert!(dir.join("a").exists());
}

#[test]
fn usb_copy_keeps_existing_files() {
    let (source, device) = (temp("src"), temp("dev"));
    let video = device.join("VIDEO");
    std::fs::create_dir(&video).unwrap();
    std::fs::write(source.join("one.mp4"), "1111").unwrap();
    std::fs::write(source.join("Two.mp4"), "22").unwrap();
    std::fs::write(source.join("skip.txt"), "x").unwrap();
    std::fs::write(video.join("two.MP4"), "original").unwrap();
    let drives = vec![platform::Drive { root: device.clone(), label: "T".into() }, platform::Drive { root: source.clone(), label: "S".into() }];
    assert_eq!(usb::targets(drives).len(), 1);
    let all = usb::mp4_files(&source);
    assert_eq!(all.len(), 2);
    let new = usb::new_files(&all, &video);
    assert_eq!(new, vec![source.join("one.mp4")]);
    let events = Mutex::new(Vec::new());
    // Also offer a file whose name is taken, as if it appeared after the check.
    std::fs::write(source.join("taken.mp4"), "new").unwrap();
    std::fs::write(video.join("taken.mp4"), "original").unwrap();
    usb::copy(&[source.join("taken.mp4"), source.join("one.mp4")], &video, &AtomicBool::new(false), &|e| events.lock().unwrap().push(e));
    assert!(matches!(events.lock().unwrap().last(), Some(usb::Event::Finished { ok: 1, failed: 1 })));
    assert_eq!(std::fs::read_to_string(video.join("one.mp4")).unwrap(), "1111");
    assert_eq!(std::fs::read_to_string(video.join("two.MP4")).unwrap(), "original");
    assert_eq!(std::fs::read_to_string(video.join("taken.mp4")).unwrap(), "original");
    assert!(!std::fs::read_dir(&video).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().ends_with(".copying")));
}

#[test]
fn nested_errors_follow_the_chosen_language() {
    let copy = Msg::CopyError { name: "a.mp4".into(), error: Box::new(Msg::AlreadyExists) }.text(Lang::En);
    assert!(copy.contains("was not overwritten"), "{copy}");
    let combine = Msg::CombineError(Box::new(Msg::ConvertFailed("a.mp4".into()))).text(Lang::En);
    assert!(combine.contains("could not be converted"), "{combine}");
}

#[test]
fn placeholders_are_filled_in_both_languages() {
    for lang in [Lang::Nl, Lang::En] {
        let text = Msg::Copying { i: 2, n: 3, name: "x.mp4".into() }.text(lang);
        assert!(text.contains('2') && text.contains('3') && text.contains("x.mp4"), "{text}");
        let space = Msg::NoSpace { need: 3 << 20, free: 1 << 19 }.text(lang);
        assert!(space.contains("3.0") && space.contains("0.5"), "{space}");
    }
}

#[test]
fn a_download_with_the_wrong_size_or_checksum_is_removed() {
    let file = std::env::temp_dir().join(format!("cbvc-sum-{}", uuid::Uuid::new_v4().simple()));
    let size = 1 << 20;
    let write = || std::fs::write(&file, vec![0u8; size]).unwrap();
    write();
    // SHA-256 of one MiB of zeros.
    let good = "30e14955ebf1352266dc2ff8067e68104607e750abb9d3b36582b8af909fcb58";
    assert_eq!(update::verify(&file, size as u64, &good.to_uppercase()).unwrap(), None);
    assert!(file.is_file());
    assert_eq!(update::verify(&file, size as u64, &"0".repeat(64)).unwrap(), Some(update::Rejected::Checksum));
    assert!(!file.exists());
    write();
    assert_eq!(update::verify(&file, size as u64 + 1, good).unwrap(), Some(update::Rejected::Incomplete));
    assert!(!file.exists());
}

#[test]
fn the_new_installer_name_wins_over_the_copy_with_the_old_name() {
    let r = update::parse(r#"{"tag_name":"v9.0.0","assets":[
        {"name":"CrystalBall-Video-Converter-Setup-9.0.0.exe","size":5,"browser_download_url":"https://x/old.exe"},
        {"name":"MemoryBall-VideoMaker-Setup-9.0.0.exe","size":5,"browser_download_url":"https://x/new.exe"}]}"#).unwrap();
    assert_eq!(r.installer.unwrap().url, "https://x/new.exe");
}

#[test]
fn settings_move_from_the_old_app_folder_without_replacing_anything() {
    let local = std::env::temp_dir().join(format!("mr-migrate-{}", uuid::Uuid::new_v4().simple()));
    let (old, new) = (local.join("CrystalBallVideoConverter"), local.join("MomentReel"));
    std::fs::create_dir_all(old.join("Temp")).unwrap();
    std::fs::write(old.join("settings.json"), "old").unwrap();
    momentreel::app::migrate(&local);
    assert_eq!(std::fs::read_to_string(new.join("settings.json")).unwrap(), "old");
    assert!(!old.exists());
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("settings.json"), "older").unwrap();
    momentreel::app::migrate(&local);
    assert_eq!(std::fs::read_to_string(new.join("settings.json")).unwrap(), "old");
    assert!(old.join("settings.json").exists());
    std::fs::remove_dir_all(local).unwrap();
}

#[test]
fn dates_are_read_from_the_names_phones_and_chat_apps_use() {
    use momentreel::convert::date_from_name;
    let read = |name: &str| date_from_name(name).map(|(date, time)| (date.format("%Y-%m-%d %H:%M:%S").to_string(), time));
    let exact = Some(("2026-12-28 19:08:05".to_string(), true));
    for name in ["IMG_20261228_190805", "PXL_20261228_190805123", "VID20261228190805", "2026-12-28 19.08.05", "Screenshot_2026-12-28-19-08-05-12",
        "signal-2026-12-28-190805", "WhatsApp Video 2026-12-28 at 19.08.05"] {
        assert_eq!(read(name), exact, "{name}");
    }
    assert_eq!(read("IMG-20261228-WA0001"), Some(("2026-12-28 12:00:00".to_string(), false)));
    for name in ["DSC01234", "vakantie 2026", "12345678", "clip-20261340"] {
        assert_eq!(read(name), None, "{name}");
    }
}

#[test]
fn only_the_file_that_was_moved_is_marked_as_out_of_order() {
    use momentreel::convert::out_of_order;
    let day = |d: u64| Some(std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(d * 86_400));
    assert_eq!(out_of_order(&[day(1), day(2), day(2), day(3)]), [false; 4]);
    assert_eq!(out_of_order(&[day(9), day(1), day(2), day(3)]), [true, false, false, false]);
    assert_eq!(out_of_order(&[day(1), day(3), day(4), day(2)]), [false, false, false, true]);
    assert!(out_of_order(&[]).is_empty());
}

#[test]
fn a_file_without_a_camera_date_is_sorted_by_its_name() {
    use momentreel::convert::{moment, sort_oldest_first, DateSource};
    let dir = temp("names");
    let late = dir.join("IMG-20260301-WA0001.jpg");
    let early = dir.join("IMG_20250301_101500.jpg");
    let unknown = dir.join("foto.jpg");
    for file in [&late, &early, &unknown] {
        std::fs::write(file, b"not really a photo").unwrap();
    }
    assert_eq!(moment(&late).unwrap().1, DateSource::NameDay);
    assert_eq!(moment(&early).unwrap().1, DateSource::Name);
    assert_eq!(moment(&unknown).unwrap().1, DateSource::File);
    let mut files = vec![unknown.clone(), late.clone(), early.clone()];
    sort_oldest_first(&mut files);
    assert_eq!(files[..2], [early, late]);
}

#[test]
fn without_any_date_the_camera_number_gives_the_place() {
    use momentreel::convert::{moments, sort_oldest_first, DateSource};
    let dir = temp("numbers");
    // Only one of the files of this camera has a date, the middle one.
    let first = dir.join("DSC_0041.jpg");
    let dated = dir.join("DSC_0042.jpg");
    let last = dir.join("DSC_0043.jpg");
    for file in [&first, &last] {
        std::fs::write(file, b"x").unwrap();
    }
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1];
    let mut tiff = b"MM\0\x2a\0\0\0\x08\0\x01\x01\x32\0\x02\0\0\0\x14\0\0\0\x1a\0\0\0\0".to_vec();
    tiff.extend_from_slice(b"2024:05:01 12:00:00\0");
    jpeg.extend_from_slice(&((tiff.len() + 8) as u16).to_be_bytes());
    jpeg.extend_from_slice(b"Exif\0\0");
    jpeg.extend(tiff);
    std::fs::write(&dated, jpeg).unwrap();
    let found = moments(&[first.clone(), dated.clone(), last.clone()]);
    assert_eq!(found[1].unwrap().1, DateSource::Camera);
    assert_eq!(found[0].unwrap().1, DateSource::Number);
    assert!(found[0].unwrap().0 < found[1].unwrap().0 && found[1].unwrap().0 < found[2].unwrap().0);
    let mut files = vec![last.clone(), first.clone(), dated.clone()];
    sort_oldest_first(&mut files);
    assert_eq!(files, [first, dated, last]);
}
