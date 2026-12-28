//! Real conversions. Needs ffmpeg and ffprobe (on PATH or via FFMPEG_DIR).
use crystalball_videoconverter::convert::{self, Event, Job, Tools};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

fn exe(name: &str) -> PathBuf {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::var_os("FFMPEG_DIR").map(|d| PathBuf::from(d).join(&file)).unwrap_or_else(|| file.into())
}

fn tools() -> Tools {
    Tools { ffmpeg: exe("ffmpeg"), ffprobe: Some(exe("ffprobe")) }
}

fn temp() -> PathBuf {
    // Accents, a space and an apostrophe: all occur in real Windows user names.
    let dir = std::env::temp_dir().join(format!("cbvc Jos\u{e9}'s {}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sample(path: &Path, size: &str, seconds: u32, audio: bool) {
    let mut c = Command::new(exe("ffmpeg"));
    c.args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", &format!("testsrc=size={size}:rate=25:duration={seconds}")]);
    if audio {
        c.args(["-f", "lavfi", "-i", &format!("sine=duration={seconds}"), "-c:a", "aac", "-shortest"]);
    }
    assert!(c.args(["-c:v", "libx264", "-preset", "ultrafast"]).arg(path).status().unwrap().success());
}

fn probe(path: &Path) -> String {
    let out = Command::new(exe("ffprobe"))
        .args(["-v", "error", "-show_entries", "stream=codec_name,width,height,pix_fmt,r_frame_rate:format=duration", "-of", "compact"])
        .arg(path).output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn run(job: &Job, cancel: &AtomicBool) -> Vec<Event> {
    let events = Mutex::new(Vec::new());
    convert::process(job, &tools(), cancel, &|e| events.lock().unwrap().push(e));
    events.into_inner().unwrap()
}

fn files(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).map(|r| r.map(|e| e.unwrap().path()).collect()).unwrap_or_default()
}

fn job(dir: &Path, sources: Vec<PathBuf>, fill: bool, combine: bool) -> Job {
    let destination = dir.join("out");
    std::fs::create_dir_all(&destination).unwrap();
    Job { sources, destination, temp: dir.join("temp"), fill, combine, seconds: Vec::new() }
}

/// `rate` is empty for combined files: at each joint one frame lasts a few milliseconds longer
/// (the AAC audio of a segment is slightly longer than its video), so ffprobe guesses a higher rate.
fn assert_device_format(path: &Path, rate: &str) {
    let info = probe(path);
    for needle in ["codec_name=h264|width=480|height=480|pix_fmt=yuv420p", rate, "codec_name=aac"] {
        assert!(info.contains(needle), "{needle} missing in {info}");
    }
}

#[test]
fn fit_and_fill_keep_the_original() {
    for fill in [false, true] {
        let dir = temp();
        let source = dir.join("wide clip \u{e9}.mp4");
        sample(&source, "640x360", 1, true);
        let before = std::fs::read(&source).unwrap();
        let job = job(&dir, vec![source.clone()], fill, false);
        let events = run(&job, &AtomicBool::new(false));
        assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, cancelled: false })), "{events:?}");
        assert_device_format(&files(&job.destination)[0], "r_frame_rate=30/1");
        assert_eq!(std::fs::read(&source).unwrap(), before);
        assert!(files(&job.temp).is_empty());
    }
}

#[test]
fn combines_videos_with_and_without_sound() {
    let dir = temp();
    let (a, b) = (dir.join("first.mp4"), dir.join("second silent.mp4"));
    sample(&a, "320x240", 2, true);
    sample(&b, "240x320", 3, false);
    let job = job(&dir, vec![a, b], false, true);
    let events = run(&job, &AtomicBool::new(false));
    assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, .. })), "{events:?}");
    let out = files(&job.destination);
    assert_eq!(out.len(), 1);
    assert_device_format(&out[0], "");
    let info = probe(&out[0]);
    let duration: f64 = info.split("duration=").nth(1).unwrap().trim().parse().unwrap();
    assert!((4.7..5.4).contains(&duration), "{duration}");
    assert!(files(&job.temp).is_empty());
}

/// A 640x320 photo: left half red, right half blue, with the given EXIF orientation and date.
fn photo(path: &Path, orientation: u8) {
    let ok = Command::new(exe("ffmpeg"))
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "color=red:size=320x320", "-f", "lavfi", "-i",
            "color=blue:size=320x320", "-filter_complex", "hstack", "-frames:v", "1", "-f", "image2", "-update", "1"])
        .arg(path.with_file_name("plain.jpg")).status().unwrap().success();
    assert!(ok);
    let jpeg = std::fs::read(path.with_file_name("plain.jpg")).unwrap();
    // Big-endian TIFF: IFD0 with orientation and a date.
    let mut tiff = b"MM\x00\x2a\x00\x00\x00\x08\x00\x02".to_vec();
    tiff.extend([0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, orientation, 0, 0]);
    tiff.extend([0x01, 0x32, 0, 2, 0, 0, 0, 20, 0, 0, 0, 38]);
    tiff.extend([0, 0, 0, 0]);
    tiff.extend(b"2001:02:03 04:05:06\0");
    let mut out = vec![0xFF, 0xD8, 0xFF, 0xE1];
    out.extend(((tiff.len() + 8) as u16).to_be_bytes());
    out.extend(b"Exif\0\0");
    out.extend(tiff);
    out.extend(&jpeg[2..]);
    std::fs::write(path, out).unwrap();
}

/// Red and blue of one pixel of the first frame.
fn pixel(video: &Path, x: u32, y: u32) -> (u8, u8) {
    let out = Command::new(exe("ffmpeg")).args(["-loglevel", "error", "-i"]).arg(video)
        .args(["-vf", &format!("format=rgb24,crop=1:1:{x}:{y}"), "-frames:v", "1", "-f", "rawvideo", "-"])
        .output().unwrap().stdout;
    (out[0], out[2])
}

fn duration(path: &Path) -> f64 {
    probe(path).split("duration=").nth(1).unwrap().trim().parse().unwrap()
}

#[test]
fn a_photo_is_turned_upright_and_shown_for_the_chosen_time() {
    let dir = temp();
    // "%" must not be read as a file name pattern.
    let source = dir.join("100%d zomer.jpg");
    photo(&source, 6);
    assert_eq!(crystalball_videoconverter::photo::exif(&source).taken.as_deref(), Some("2001:02:03 04:05:06"));
    let mut job = job(&dir, vec![source], false, false);
    job.seconds = vec![3];
    let events = run(&job, &AtomicBool::new(false));
    assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, .. })), "{events:?}");
    let out = &files(&job.destination)[0];
    assert_device_format(out, "r_frame_rate=30/1");
    assert!((2.8..3.2).contains(&duration(out)), "{}", duration(out));
    // Turned a quarter clockwise: red on top, blue below.
    let (top, bottom) = (pixel(out, 240, 60), pixel(out, 240, 420));
    assert!(top.0 > 180 && top.1 < 80, "{top:?}");
    assert!(bottom.1 > 180 && bottom.0 < 80, "{bottom:?}");
}

#[test]
fn photos_and_videos_become_one_video() {
    let dir = temp();
    let (clip, still, png) = (dir.join("clip.mp4"), dir.join("still.jpg"), dir.join("drawing.png"));
    sample(&clip, "320x240", 2, true);
    photo(&still, 1);
    assert!(Command::new(exe("ffmpeg"))
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "color=green:size=301x201", "-frames:v", "1"])
        .arg(&png).status().unwrap().success());
    let mut job = job(&dir, vec![still, clip, png], true, true);
    job.seconds = vec![4, 0, 2];
    let events = run(&job, &AtomicBool::new(false));
    assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, .. })), "{events:?}");
    let out = &files(&job.destination)[0];
    assert_device_format(out, "");
    assert!((7.6..8.6).contains(&duration(out)), "{}", duration(out));
    assert!(files(&job.temp).is_empty());
}

#[test]
fn a_broken_file_fails_without_stopping_the_rest() {
    let dir = temp();
    let (bad, good) = (dir.join("bad.mp4"), dir.join("good.mp4"));
    std::fs::write(&bad, "not a video").unwrap();
    sample(&good, "320x240", 1, true);
    let job = job(&dir, vec![bad, good], false, false);
    let events = run(&job, &AtomicBool::new(false));
    assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 1, .. })), "{events:?}");
    assert_eq!(files(&job.destination).len(), 1);
    assert!(files(&job.temp).is_empty());
}

#[test]
fn cancelling_leaves_nothing_behind() {
    for combine in [false, true] {
        let dir = temp();
        let source = dir.join("long.mp4");
        sample(&source, "1280x720", 60, true);
        let job = job(&dir, vec![source], false, combine);
        let cancel = AtomicBool::new(false);
        let events = std::thread::scope(|scope| {
            let worker = scope.spawn(|| run(&job, &cancel));
            std::thread::sleep(Duration::from_millis(700));
            let started = Instant::now();
            cancel.store(true, Ordering::SeqCst);
            let events = worker.join().unwrap();
            assert!(started.elapsed() < Duration::from_secs(3));
            events
        });
        assert!(matches!(events.last(), Some(Event::Finished { ok: 0, failed: 0, cancelled: true })), "{events:?}");
        assert!(files(&job.destination).is_empty());
        assert!(files(&job.temp).is_empty());
    }
}
