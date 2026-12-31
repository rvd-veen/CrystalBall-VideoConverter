//! Real conversions. Needs ffmpeg and ffprobe (on PATH or via FFMPEG_DIR).
use momentreel::convert::{self, Event, Job, Music, Output, Quality, Tools};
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
    Job { sources, destination, temp: dir.join("temp"), fill, combine, seconds: Vec::new(), music: None, output: Output::BALL, control: Default::default(), gpu: true, encoders: Vec::new(), card_fails_at: None, edits: Vec::new(), fade: false, blend: Vec::new(), style: Default::default(), level: false,
        motion: false, title: None, limit: None }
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
    assert_eq!(momentreel::photo::exif(&source).taken.as_deref(), Some("2001:02:03 04:05:06"));
    let mut job = job(&dir, vec![source], false, false);
    job.seconds = vec![3];
    let events = run(&job, &AtomicBool::new(false));
    assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, .. })), "{events:?}");
    let out = &files(&job.destination)[0];
    assert_device_format(out, "r_frame_rate=30/1");
    assert!((2.8..3.2).contains(&duration(out)), "{}", duration(out));
    // No rotation left in the file for a player to apply.
    let side = Command::new(exe("ffprobe"))
        .args(["-v", "error", "-show_entries", "stream_side_data=rotation", "-of", "csv=p=0"])
        .arg(out).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&side.stdout).trim(), "");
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

/// Loudness of the loudest sample in dB; silence is about -91.
fn loudness(path: &Path) -> f64 {
    let out = Command::new(exe("ffmpeg")).args(["-hide_banner", "-i"]).arg(path)
        .args(["-vn", "-af", "volumedetect", "-f", "null", "-"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    text.split("max_volume: ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap()
}

fn song(path: &Path) {
    assert!(Command::new(exe("ffmpeg"))
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "sine=frequency=330:duration=1"])
        .arg(path).status().unwrap().success(), "{}", path.display());
}

#[test]
fn every_music_format_can_be_laid_under_a_silent_video() {
    for extension in convert::MUSIC_EXTENSIONS {
        let dir = temp();
        let (clip, music) = (dir.join("silent.mp4"), dir.join(format!("mijn lied.{extension}")));
        sample(&clip, "320x240", 3, false);
        song(&music);
        let mut job = job(&dir, vec![clip], false, true);
        job.music = Some(Music { path: music, volume: 100, video_volume: 100, fade_in: true, fade_out: true, repeat: true, duck: false });
        let events = run(&job, &AtomicBool::new(false));
        assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, .. })), "{extension}: {events:?}");
        let out = &files(&job.destination)[0];
        // The one second song is repeated for the whole video.
        assert!((2.8..3.3).contains(&duration(out)), "{extension}: {}", duration(out));
        assert!(loudness(out) > -30.0, "{extension}: {}", loudness(out));
        assert!(files(&job.temp).is_empty());
    }
}

#[test]
fn music_and_video_sound_have_their_own_volume() {
    let dir = temp();
    let (clip, music) = (dir.join("clip.mp4"), dir.join("song.wav"));
    sample(&clip, "320x240", 2, true);
    song(&music);
    let level = |volume, video_volume, combine| {
        let mut job = job(&dir, vec![clip.clone()], false, combine);
        job.destination = dir.join(uuid::Uuid::new_v4().simple().to_string());
        std::fs::create_dir_all(&job.destination).unwrap();
        job.music = Some(Music { path: music.clone(), volume, video_volume, fade_in: false, fade_out: false, repeat: true, duck: false });
        run(&job, &AtomicBool::new(false));
        loudness(&files(&job.destination)[0])
    };
    for combine in [false, true] {
        assert!(level(0, 0, combine) < -60.0);
        let both = level(100, 100, combine);
        assert!(level(10, 0, combine) < both - 12.0, "{both}");
        assert!(level(0, 10, combine) < both - 12.0, "{both}");
    }
}

#[test]
fn unusable_music_is_reported_and_leaves_nothing_behind() {
    let dir = temp();
    let (clip, music) = (dir.join("clip.mp4"), dir.join("broken.mp3"));
    sample(&clip, "320x240", 1, true);
    std::fs::write(&music, "not music").unwrap();
    let mut job = job(&dir, vec![clip], false, true);
    job.music = Some(Music { path: music, volume: 30, video_volume: 100, fade_in: true, fade_out: true, repeat: true, duck: false });
    let events = run(&job, &AtomicBool::new(false));
    assert!(matches!(events.last(), Some(Event::Finished { ok: 0, failed: 1, .. })), "{events:?}");
    assert!(files(&job.destination).is_empty());
    assert!(files(&job.temp).is_empty());
}

#[test]
fn another_size_and_quality_is_used_for_videos_and_photos() {
    let dir = temp();
    let (clip, still) = (dir.join("clip.mp4"), dir.join("still.jpg"));
    sample(&clip, "320x240", 1, true);
    photo(&still, 1);
    for (output, combine) in [(Output { width: 1280, height: 720, quality: Quality::Best }, true),
        (Output { width: 1080, height: 1920, quality: Quality::High }, false)] {
        let mut job = job(&dir, vec![clip.clone(), still.clone()], false, combine);
        job.destination = dir.join(format!("out-{}", output.width));
        std::fs::create_dir_all(&job.destination).unwrap();
        job.output = output;
        let events = run(&job, &AtomicBool::new(false));
        assert!(matches!(events.last(), Some(Event::Finished { failed: 0, .. })), "{events:?}");
        for out in files(&job.destination) {
            let info = probe(&out);
            assert!(info.contains(&format!("width={}|height={}|pix_fmt=yuv420p", output.width, output.height)), "{info}");
            assert!(convert::other_size(&out), "{}", out.display());
        }
    }
    assert_eq!(Output::BALL.bitrate(), 1200);
    assert!(!convert::other_size(Path::new("Video_20261228_193900_1A2B3C4D.mp4")));
    assert!(!convert::other_size(Path::new("foto_1920x1080_20261228_193900_1A2B3C4D.mp4")));
}

#[test]
fn previews_are_made_for_videos_and_photos_only_when_readable() {
    use momentreel::thumbs;
    let dir = temp();
    let (long, short, still, broken) = (dir.join("long.mp4"), dir.join("short.mp4"), dir.join("still.jpg"), dir.join("broken.mp4"));
    sample(&long, "320x240", 3, false);
    sample(&short, "240x320", 1, false);
    photo(&still, 6);
    std::fs::write(&broken, "x").unwrap();
    for file in [long, short, still] {
        let pixels = thumbs::make(&exe("ffmpeg"), &file).unwrap_or_else(|| panic!("{}", file.display()));
        assert_eq!(pixels.len(), thumbs::SIZE * thumbs::SIZE * 4);
    }
    assert!(thumbs::make(&exe("ffmpeg"), &broken).is_none());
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

#[test]
fn a_broken_file_can_be_skipped_or_stops_the_combined_video() {
    let dir = temp();
    let good = dir.join("good.mp4");
    sample(&good, "640x360", 1, true);
    let broken = dir.join("MOV_broken.mp4");
    std::fs::write(&broken, "not a video").unwrap();
    for (answer, videos) in [(convert::Answer::Skip, 1), (convert::Answer::Stop, 0)] {
        let out = dir.join(format!("out_{videos}"));
        std::fs::create_dir_all(&out).unwrap();
        let job = convert::Job {
            sources: vec![broken.clone(), good.clone()],
            destination: out.clone(),
            temp: dir.join("temp"),
            fill: false,
            combine: true,
            seconds: vec![4, 4],
            music: None,
            output: convert::Output::BALL,
            control: Default::default(),
            gpu: true, encoders: Vec::new(), card_fails_at: None, edits: Vec::new(), fade: false, blend: Vec::new(), style: Default::default(), level: false, motion: false, title: None, limit: None,
        };
        let mut asked = Vec::new();
        let events = Mutex::new(Vec::new());
        convert::process(&job, &tools(), &AtomicBool::new(false), &|e| {
            if let convert::Event::Ask { name, reply, .. } = &e {
                reply.send(answer).unwrap();
                events.lock().unwrap().push(name.clone());
            }
        });
        asked.append(&mut events.lock().unwrap());
        assert_eq!(asked, ["MOV_broken.mp4"]);
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), videos);
    }
    assert!(broken.is_file() && good.is_file());
}

#[test]
fn stop_and_keep_makes_a_video_of_what_is_done_and_pause_waits() {
    let dir = temp();
    let sources: Vec<PathBuf> = (1..=3).map(|i| dir.join(format!("clip{i}.mp4"))).collect();
    for source in &sources {
        sample(source, "320x240", 2, true);
    }
    for combine in [true, false] {
        let mut work = job(&dir.join(combine.to_string()), sources.clone(), false, combine);
        work.control = Default::default();
        let control = work.control.clone();
        let events = Mutex::new(Vec::new());
        let started = Instant::now();
        convert::process(&work, &tools(), &AtomicBool::new(false), &|e| {
            // Asked while the first file is being converted; paused for a moment after it.
            if matches!(e, Event::Progress(1)) {
                control.pause.store(true, Ordering::SeqCst);
                let control = control.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(600));
                    control.pause.store(false, Ordering::SeqCst);
                });
            }
            if matches!(e, Event::Status(_)) {
                control.finish.store(true, Ordering::SeqCst);
            }
            events.lock().unwrap().push(e);
        });
        assert!(started.elapsed() >= Duration::from_millis(600) || !combine);
        let made = files(&work.destination);
        assert_eq!(made.len(), 1, "{combine}");
        assert!((duration(&made[0]) - 2.0).abs() < 0.5);
        let events = events.into_inner().unwrap();
        assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, cancelled: false })), "{events:?}");
    }
    assert!(sources.iter().all(|s| s.is_file()));
}

#[test]
fn the_graphics_card_option_goes_before_the_input() {
    let args = convert::segment_args(Path::new("a.mp4"), Path::new("b.mp4"), false, true, &Output::BALL);
    let gpu = convert::gpu_decode(&args);
    let at = gpu.iter().position(|a| a == "-hwaccel").unwrap();
    assert_eq!(gpu[at + 2], "-i");
    assert_eq!(gpu.len(), args.len() + 2);
}

#[test]
fn a_running_ffmpeg_can_be_suspended_and_resumed() {
    let mut child = Command::new(exe("ffmpeg"))
        .args(["-loglevel", "quiet", "-re", "-f", "lavfi", "-i", "testsrc=duration=1", "-f", "null", "-"]).spawn().unwrap();
    assert!(momentreel::platform::set_paused(&child, true));
    std::thread::sleep(Duration::from_millis(1800));
    assert!(child.try_wait().unwrap().is_none(), "a suspended process does not finish");
    assert!(momentreel::platform::set_paused(&child, false));
    assert!(child.wait().unwrap().success());
}

#[test]
fn a_video_that_came_out_too_short_is_noticed() {
    assert!(convert::complete(Some(100.0), Some(99.0)));
    assert!(!convert::complete(Some(100.0), Some(90.0)));
    assert!(!convert::complete(Some(3.0), Some(1.0)));
    assert!(!convert::complete(Some(3.0), None));
    assert!(convert::complete(None, Some(1.0)));
}

#[test]
fn ffmpeg_without_progress_is_stopped() {
    let os = |a: &[&str]| a.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
    // One frame every twenty seconds: nothing happens for longer than the limit.
    let slow = os(&["-loglevel", "error", "-re", "-f", "lavfi", "-i", "testsrc=rate=1/20:duration=60", "-f", "null", "-"]);
    let started = Instant::now();
    assert!(convert::run_with_limit(&exe("ffmpeg"), &slow, Duration::from_secs(3)).is_err());
    assert!(started.elapsed() < Duration::from_secs(15));
    let normal = os(&["-loglevel", "error", "-re", "-f", "lavfi", "-i", "testsrc=rate=10:duration=5", "-f", "null", "-"]);
    assert!(convert::run_with_limit(&exe("ffmpeg"), &normal, Duration::from_secs(3)).is_ok());
}

fn seconds(path: &Path) -> f64 {
    convert::length(&tools(), path).unwrap()
}

#[test]
fn turning_cutting_and_fading_change_only_the_result() {
    for combine in [false, true] {
        let dir = temp();
        let source = dir.join("long.mp4");
        sample(&source, "640x360", 6, true);
        let before = std::fs::read(&source).unwrap();
        let mut job = job(&dir, vec![source.clone()], false, combine);
        job.edits = vec![convert::Edit { turns: 1, start: 1.0, end: Some(3.0), ..Default::default() }];
        job.fade = true;
        let events = run(&job, &AtomicBool::new(false));
        assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, .. })), "{events:?}");
        let made = &files(&job.destination)[0];
        assert_device_format(made, "");
        assert!((seconds(made) - 2.0).abs() < 0.3, "{}", seconds(made));
        assert_eq!(std::fs::read(&source).unwrap(), before);
    }
}

#[test]
fn every_change_together_keeps_the_format_and_follows_the_speed() {
    for (speed, expected) in [(convert::Speed::Fast, 2.0), (convert::Speed::Slow, 8.0)] {
        for (combine, audio) in [(false, true), (true, false)] {
            let dir = temp();
            let source = dir.join("long.mp4");
            sample(&source, "640x360", 6, audio);
            let photo = dir.join("photo.jpg");
            let made = std::process::Command::new(exe("ffmpeg")).args(["-loglevel", "error", "-f", "lavfi", "-i", "testsrc=size=300x500", "-frames:v", "1"]).arg(&photo).status().unwrap();
            assert!(made.success());
            let mut sources = vec![source.clone()];
            if combine {
                sources.push(photo.clone());
            }
            let edit = convert::Edit { turns: 1, start: 1.0, end: Some(5.0), mirror: true, tilt: -15, speed, light: 1, mute: true };
            let mut job = job(&dir, sources, false, combine);
            job.edits = vec![edit; job.sources.len()];
            job.seconds = vec![2; job.sources.len()];
            job.fade = true;
            let events = run(&job, &AtomicBool::new(false));
            assert!(matches!(events.last(), Some(Event::Finished { ok: 1, failed: 0, .. })), "{events:?}");
            let made = &files(&job.destination)[0];
            assert_device_format(made, "");
            let expected = expected + if combine { 2.0 } else { 0.0 };
            assert!((seconds(made) - expected).abs() < 0.4, "{speed:?} {combine}: {}", seconds(made));
        }
    }
}

#[test]
fn a_title_comes_first_and_keeps_the_format() {
    for on_picture in [false, true] {
        let dir = temp();
        let source = dir.join("clip.mp4");
        sample(&source, "640x360", 2, false);
        let mut job = job(&dir, vec![source], false, true);
        job.title = Some(convert::Title { text: "Zomer: 100% 'leuk' \u{e9}".into(), on_picture, picture: None });
        job.fade = true;
        let events = run(&job, &AtomicBool::new(false));
        assert!(!events.iter().any(|e| matches!(e, Event::Log(momentreel::i18n::Msg::TitleFailed(_)))), "{events:?}");
        let made = &files(&job.destination)[0];
        assert_device_format(made, "");
        assert!((seconds(made) - 5.0).abs() < 0.4, "{}", seconds(made));
        assert!(files(&job.temp).is_empty());
    }
}

#[test]
fn the_sample_is_short_and_stays_in_the_temp_folder() {
    let dir = temp();
    let sources: Vec<PathBuf> = ["a.mp4", "b.mp4", "c.mp4"].map(|n| dir.join(n)).to_vec();
    for s in &sources {
        sample(s, "320x240", 6, true);
    }
    let job = job(&dir, sources, false, false);
    let made = convert::sample(&job, &tools(), &AtomicBool::new(false)).unwrap();
    assert!(made.starts_with(&job.temp));
    assert!((seconds(&made) - 8.0).abs() < 0.4, "{}", seconds(&made));
    assert!(files(&job.destination).is_empty());
}

#[test]
fn long_titles_are_broken_into_short_lines() {
    let lines = convert::title_lines("Onze zomervakantie in Zuid-Frankrijk met opa en oma");
    assert!(lines.iter().all(|l| l.chars().count() <= 18), "{lines:?}");
    assert!(lines.len() <= 4);
}

#[test]
fn the_player_gives_pictures_of_the_chosen_part() {
    use momentreel::player::{Player, Request};
    let dir = temp();
    let source = dir.join("clip.mp4");
    sample(&source, "640x360", 3, true);
    let request = Request { ffmpeg: exe("ffmpeg"), source, edit: convert::Edit { turns: 1, ..Default::default() }, fill: false, shape: (480, 480), from: 1.0, until: Some(1.5), playing: true };
    assert_eq!(request.size(), (640, 640));
    let mut player = Player::open(request, || {}).unwrap();
    let (started, mut pictures) = (Instant::now(), 0);
    while !player.ended() && started.elapsed() < Duration::from_secs(20) {
        if let Some(frame) = player.frame() {
            assert_eq!(frame.len(), 640 * 640 * 4);
            pictures += 1;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(player.ended() && pictures > 5, "{pictures}");
    assert!(player.position() < 2.5);
}

/// libx264 stands in for the encoder of a graphics card, so that the fallback can be tested.
#[test]
fn when_the_card_fails_halfway_all_parts_come_from_the_processor() {
    let dir = temp();
    let out = dir.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let sources: Vec<_> = ["a.mp4", "b.mp4", "c.mp4"].iter().map(|n| {
        let path = dir.join(n);
        sample(&path, "640x360", 2, true);
        path
    }).collect();
    for (fails_at, encoders) in [(None, vec!["libx264"]), (Some(1), vec!["libx264"]), (None, vec!["no_such_encoder"])] {
        let mut work = job(&dir, sources.clone(), false, true);
        work.encoders = encoders.clone();
        work.card_fails_at = fails_at;
        let events = Mutex::new(Vec::new());
        convert::process(&work, &tools(), &AtomicBool::new(false), &|e| events.lock().unwrap().push(format!("{e:?}")));
        let events = events.into_inner().unwrap().join("\n");
        assert!(events.contains("ok: 1, failed: 0"), "{events}");
        assert_eq!(events.contains("MadeByCard"), encoders[0] == "libx264", "{events}");
        assert_eq!(events.contains("CardEncodeFailed(\"b.mp4\")"), fails_at.is_some(), "{events}");
        assert_eq!(events.contains("Remaking { i: 1, n: 1 }"), fails_at.is_some(), "{events}");
        assert_eq!(events.contains("NoCardEncoder"), encoders[0] != "libx264", "{events}");
    }
}

#[test]
fn files_are_measured_and_a_4k_video_can_be_made() {
    let tools = tools();
    let dir = std::env::temp_dir().join(format!("cbvc-size-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    let clip = dir.join("clip.mp4");
    let made = std::process::Command::new(&tools.ffmpeg)
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=640x360:duration=1", "-pix_fmt", "yuv420p"]).arg(&clip).status().unwrap();
    assert!(made.success());
    assert_eq!(convert::dimensions(&tools, &clip), Some((640, 360)));
    let turned = dir.join("turned.mp4");
    let made = std::process::Command::new(&tools.ffmpeg)
        .args(["-loglevel", "error", "-y", "-display_rotation", "90", "-i"]).arg(&clip).args(["-c", "copy"]).arg(&turned).status().unwrap();
    assert!(made.success());
    assert_eq!(convert::dimensions(&tools, &turned), Some((360, 640)));
    // The largest size comes out as asked.
    let still = dir.join("still.jpg");
    let made = std::process::Command::new(&tools.ffmpeg)
        .args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=800x600", "-frames:v", "1", "-update", "1"]).arg(&still).status().unwrap();
    assert!(made.success());
    let large = dir.join("large.mp4");
    let output = Output { width: 3840, height: 2160, quality: Quality::Normal };
    let made = std::process::Command::new(&tools.ffmpeg).args(convert::photo_args(&still, &large, false, 1, &output)).status().unwrap();
    assert!(made.success());
    assert_eq!(convert::dimensions(&tools, &large), Some((3840, 2160)));
}

/// How loud it is from a moment on, for a short stretch.
fn loudness_at(path: &Path, from: &str) -> f64 {
    let out = Command::new(exe("ffmpeg")).args(["-hide_banner", "-ss", from, "-t", "0.3", "-i"]).arg(path)
        .args(["-vn", "-af", "volumedetect", "-f", "null", "-"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    text.split("mean_volume: ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap()
}

#[test]
fn music_starts_softly_and_may_end_before_the_video() {
    let dir = temp();
    let (clip, music) = (dir.join("silent.mp4"), dir.join("short.wav"));
    sample(&clip, "320x240", 6, false);
    song(&music);
    let made = |fade_in, repeat| {
        let mut job = job(&dir, vec![clip.clone()], false, true);
        job.destination = dir.join(uuid::Uuid::new_v4().simple().to_string());
        std::fs::create_dir_all(&job.destination).unwrap();
        job.music = Some(Music { path: music.clone(), volume: 100, video_volume: 100, fade_in, fade_out: false, repeat, duck: false });
        run(&job, &AtomicBool::new(false));
        files(&job.destination)[0].clone()
    };
    let soft = made(true, true);
    assert!(loudness_at(&soft, "0") < loudness_at(&soft, "3") - 6.0);
    // The one second song is not repeated, and the video keeps its full length.
    let once = made(false, false);
    assert!((5.8..6.3).contains(&duration(&once)), "{}", duration(&once));
    assert!(loudness_at(&once, "0.3") > -30.0);
    assert!(loudness_at(&once, "3") < -60.0);
}

/// One frame as grey bytes.
fn frame(path: &Path, at: &str) -> Vec<u8> {
    Command::new(exe("ffmpeg")).args(["-loglevel", "error", "-ss", at, "-i"]).arg(path)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "gray", "-"]).output().unwrap().stdout
}

#[test]
fn a_lively_photo_moves_and_keeps_its_time() {
    let dir = temp();
    let source = dir.join("bars.png");
    assert!(Command::new(exe("ffmpeg")).args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=640x480", "-frames:v", "1"])
        .arg(&source).status().unwrap().success());
    let moved = |motion| {
        let mut job = job(&dir, vec![source.clone()], false, false);
        job.destination = dir.join(uuid::Uuid::new_v4().simple().to_string());
        std::fs::create_dir_all(&job.destination).unwrap();
        job.seconds = vec![3];
        job.motion = motion;
        run(&job, &AtomicBool::new(false));
        let out = files(&job.destination)[0].clone();
        assert!((2.8..3.3).contains(&duration(&out)), "{}", duration(&out));
        let (first, last) = (frame(&out, "0"), frame(&out, "2.8"));
        first.iter().zip(&last).map(|(a, b)| u64::from(a.abs_diff(*b))).sum::<u64>() / first.len() as u64
    };
    let (still, lively) = (moved(false), moved(true));
    assert!(lively > still + 3, "{lively} {still}");
}

/// The colour in the middle of the frame at this moment, as red, green, blue.
fn middle(video: &Path, at: f64) -> [u8; 3] {
    let out = Command::new(exe("ffmpeg"))
        .args(["-v", "error", "-ss", &format!("{at:.3}"), "-i"]).arg(video)
        .args(["-frames:v", "1", "-vf", "crop=2:2:iw/2:ih/2", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .output().unwrap();
    [out.stdout[0], out.stdout[1], out.stdout[2]]
}

fn colour(path: &Path, name: &str) {
    assert!(Command::new(exe("ffmpeg"))
        .args(["-v", "error", "-y", "-f", "lavfi", "-i", &format!("color=c={name}:s=320x320"), "-frames:v", "1"])
        .arg(path).status().unwrap().success());
}

#[test]
fn a_director_dissolves_within_a_moment_and_goes_through_black_between_moments() {
    let dir = temp();
    let sources: Vec<PathBuf> = ["a.png", "b.png", "c.png"].map(|n| dir.join(n)).to_vec();
    for (path, name) in sources.iter().zip(["red", "blue", "green"]) {
        colour(path, name);
    }
    // a and b are one moment, c is another. libx264 also stands in for a graphics card.
    for encoders in [vec![], vec!["libx264"]] {
        let mut job = job(&dir, sources.clone(), false, true);
        job.destination = dir.join(format!("out{}", encoders.len()));
        std::fs::create_dir_all(&job.destination).unwrap();
        job.seconds = vec![3, 3, 3];
        job.fade = true;
        job.blend = vec![false, true, false];
        job.encoders = encoders;
        let events = run(&job, &AtomicBool::new(false));
        let made = &files(&job.destination)[0];
        assert_device_format(made, "");
        assert!((seconds(made) - 8.5).abs() < 0.25, "{} {events:?}", seconds(made));
        // Halfway the dissolve both colours are there; between the moments it is dark.
        let [red, _, blue] = middle(made, 2.75);
        assert!(red > 60 && blue > 60, "no dissolve: {:?}", middle(made, 2.75));
        let dark = middle(made, 5.5);
        assert!(dark.iter().all(|v| *v < 70), "no black between moments: {dark:?}");
        assert!(middle(made, 4.0)[2] > 180 && middle(made, 7.0)[1] > 80);
        assert!(files(&job.temp).is_empty());
    }
}

#[test]
fn a_title_can_have_a_picture_of_its_own() {
    let dir = temp();
    let (source, own) = (dir.join("clip.mp4"), dir.join("own.png"));
    sample(&source, "640x360", 2, false);
    colour(&own, "white");
    let mut job = job(&dir, vec![source], false, true);
    job.title = Some(convert::Title { text: "Hoi".into(), on_picture: false, picture: Some(own) });
    job.blend = vec![false];
    job.fade = true;
    let events = run(&job, &AtomicBool::new(false));
    let made = &files(&job.destination)[0];
    assert!((seconds(made) - 4.5).abs() < 0.3, "{} {events:?}", seconds(made));
    // The white picture, dimmed, in a corner away from the words.
    let out = Command::new(exe("ffmpeg")).args(["-v", "error", "-ss", "1.5", "-i"]).arg(made)
        .args(["-frames:v", "1", "-vf", "crop=2:2:20:20", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"]).output().unwrap();
    assert!((100..180).contains(&out.stdout[0]), "{}", out.stdout[0]);
}

#[test]
fn a_style_colours_the_video_the_way_the_preview_shows_it() {
    use momentreel::convert::Style;
    let dir = temp();
    let source = dir.join("blue.png");
    colour(&source, "0x5a96d2");
    for style in Style::ALL {
        let mut job = job(&dir, vec![source.clone()], false, true);
        job.destination = dir.join(style.key());
        std::fs::create_dir_all(&job.destination).unwrap();
        job.seconds = vec![1];
        job.style = style;
        let events = run(&job, &AtomicBool::new(false));
        let made = middle(&files(&job.destination).pop().unwrap_or_else(|| panic!("{style:?} {events:?}")), 0.5);
        let mut expected = [0x5a, 0x96, 0xd2, 255];
        style.apply(&mut expected);
        for (a, b) in made.iter().zip(expected) {
            assert!(a.abs_diff(b) <= 10, "{style:?}: {made:?} against {expected:?}");
        }
    }
}

/// A video with a tone of `hertz` that is heard for the first `heard` seconds.
fn toned(path: &Path, hertz: u32, amplitude: f64, seconds: u32, heard: u32) {
    let sound = format!("aevalsrc=if(lt(t\\,{heard})\\,{amplitude}*sin(2*PI*{hertz}*t)\\,0):s=44100:d={seconds}");
    let picture = format!("testsrc=size=320x240:rate=30:duration={seconds}");
    assert!(Command::new(exe("ffmpeg")).args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", &picture, "-f", "lavfi", "-i", &sound,
        "-c:v", "libx264", "-pix_fmt", "yuv420p", "-c:a", "aac"]).arg(path).status().unwrap().success());
}

/// The mean level of one second, after a filter.
fn level_of(path: &Path, at: &str, filter: &str) -> f64 {
    let out = Command::new(exe("ffmpeg")).args(["-hide_banner", "-ss", at, "-t", "1", "-i"]).arg(path)
        .args(["-vn", "-af", &format!("{filter},volumedetect"), "-f", "null", "-"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    text.split("mean_volume:").nth(1).unwrap().split("dB").next().unwrap().trim().parse().unwrap()
}

#[test]
fn soft_and_loud_videos_end_up_equally_loud() {
    let dir = temp();
    let (soft, loud, hiss) = (dir.join("soft.mp4"), dir.join("loud.mp4"), dir.join("hiss.mp4"));
    toned(&soft, 600, 0.04, 4, 4);
    toned(&loud, 600, 0.6, 4, 4);
    toned(&hiss, 600, 0.001, 4, 4);
    let made = |level| {
        let mut job = job(&dir, vec![soft.clone(), loud.clone(), hiss.clone()], false, true);
        job.destination = dir.join(uuid::Uuid::new_v4().simple().to_string());
        std::fs::create_dir_all(&job.destination).unwrap();
        job.level = level;
        run(&job, &AtomicBool::new(false));
        let out = files(&job.destination)[0].clone();
        ["1.5", "5.5", "9.5"].map(|at| level_of(&out, at, "anull"))
    };
    let before = made(false);
    assert!(before[1] - before[0] > 18.0, "{before:?}");
    let after = made(true);
    assert!((after[1] - after[0]).abs() < 2.0, "{after:?}");
    // Almost silent material is left alone.
    assert!((after[2] - before[2]).abs() < 2.0, "{before:?} {after:?}");
}

#[test]
fn music_makes_room_while_something_is_heard() {
    let dir = temp();
    let (clip, music) = (dir.join("talk.mp4"), dir.join("low.wav"));
    // Two seconds of sound in the range of voices, then silence; the music is a low tone.
    toned(&clip, 1000, 0.3, 6, 2);
    assert!(Command::new(exe("ffmpeg")).args(["-loglevel", "error", "-y", "-f", "lavfi", "-i", "sine=frequency=80:duration=8"])
        .arg(&music).status().unwrap().success());
    let made = |duck| {
        let mut job = job(&dir, vec![clip.clone()], false, true);
        job.destination = dir.join(uuid::Uuid::new_v4().simple().to_string());
        std::fs::create_dir_all(&job.destination).unwrap();
        job.music = Some(Music { path: music.clone(), volume: 100, video_volume: 100, fade_in: false, fade_out: false, repeat: true, duck });
        run(&job, &AtomicBool::new(false));
        let out = files(&job.destination)[0].clone();
        ["0.8", "4.5"].map(|at| level_of(&out, at, "lowpass=f=150,lowpass=f=150,lowpass=f=150"))
    };
    let (plain, ducked) = (made(false), made(true));
    assert!(plain[0] - ducked[0] > 6.0, "{plain:?} {ducked:?}");
    // Back to normal when it is quiet again.
    assert!((plain[1] - ducked[1]).abs() < 1.5, "{plain:?} {ducked:?}");
}
