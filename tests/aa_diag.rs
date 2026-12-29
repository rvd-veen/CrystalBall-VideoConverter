#![allow(dead_code, unused_imports)]
//! Real conversions. Needs ffmpeg and ffprobe (on PATH or via FFMPEG_DIR).
use crystalball_videoconverter::convert::{self, Event, Job, Music, Output, Quality, Tools};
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
    Job { sources, destination, temp: dir.join("temp"), fill, combine, seconds: Vec::new(), music: None, output: Output::BALL, control: Default::default(), gpu: true, edits: Vec::new(), fade: false, title: None, limit: None }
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
fn title_diagnosis() {
    let mut report = String::new();
    let dir = temp();
    let font = ["C:\\Windows\\Fonts\\segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
        .iter().find(|p| Path::new(p).is_file()).unwrap();
    std::fs::copy(font, dir.join("font.ttf")).unwrap();
    sample(&dir.join("clip.mp4"), "480x480", 2, false);
    let text = "drawtext=fontfile=font.ttf:text=Zomer:fontcolor=white:fontsize=34:x=(w-text_w)/2:y=200";
    let ffmpeg = |args: &[&str]| Command::new(exe("ffmpeg")).current_dir(&dir).args(["-loglevel", "error", "-y"]).args(args).output().unwrap().status;
    report += &format!("\nDIAG cpu {:?}", std::env::var("PROCESSOR_IDENTIFIER"));
    report += &format!("\nDIAG extract frame: {}", ffmpeg(&["-ss", "0.5", "-i", "clip.mp4", "-frames:v", "1", "background.png"]));
    for (name, filter) in [
        ("colorlevels only", "colorlevels=romax=0.55:gomax=0.55:bomax=0.55".to_string()),
        ("text only", format!("{text},format=yuv420p")),
        ("drawbox and text", format!("format=yuv420p,drawbox=color=black@0.45:t=fill,{text}")),
    ] {
        let status = ffmpeg(&["-loop", "1", "-framerate", "30", "-i", "background.png", "-vf", &filter, "-t", "3", "-pix_fmt", "yuv420p", "-c:v", "libx264", "out.mp4"]);
        report += &format!("\nDIAG {name}: {status}");
    }
    for (name, on_picture, fade) in [("black fade", false, true), ("picture fade", true, true), ("black plain", false, false)] {
        let (mut bad, mut first) = (0, None);
        for _ in 0..15 {
            let dir = temp();
            let source = dir.join("clip.mp4");
            sample(&source, "640x360", 2, false);
            let mut job = job(&dir, vec![source], false, true);
            job.title = Some(convert::Title { text: "Zomer: 100% 'leuk' \u{e9}".into(), on_picture });
            job.fade = fade;
            if let Some(e) = run(&job, &AtomicBool::new(false)).into_iter().find(|e| matches!(e, Event::Log(crystalball_videoconverter::i18n::Msg::TitleFailed(_)))) {
                bad += 1;
                first.get_or_insert(format!("{e:?}"));
            }
        }
        report += &format!("\nDIAG {name}: {bad} of 15 failed {first:?}");
    }
    panic!("{report}");
}
