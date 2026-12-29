//! Temporary: finds out why the title sometimes fails on Windows.
use std::process::Command;

#[test]
fn title_diagnosis() {
    let ffmpeg = std::path::PathBuf::from(std::env::var("FFMPEG_DIR").unwrap_or_default()).join("ffmpeg");
    let ffmpeg = if std::env::var_os("FFMPEG_DIR").is_some() { ffmpeg } else { "ffmpeg".into() };
    let dir = std::env::temp_dir().join("cbvc-diag");
    std::fs::create_dir_all(&dir).unwrap();
    let font = ["C:\\Windows\\Fonts\\segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
        .iter().find(|p| std::path::Path::new(p).is_file()).unwrap();
    std::fs::copy(font, dir.join("font.ttf")).unwrap();
    std::fs::write(dir.join("line0.txt"), "Zomer: 100% 'leuk'").unwrap();
    std::fs::write(dir.join("line1.txt"), "\u{e9}").unwrap();
    let draw = |i: u32| format!("drawtext=fontfile=font.ttf:textfile=line{i}.txt:expansion=none:fontcolor=white:fontsize=34:x=(w-text_w)/2:y={}", 200 + i * 46);
    let one = draw(0);
    let two = format!("{},{}", draw(0), draw(1));
    let full = format!("{two},setsar=1,fps=30,format=yuv420p,fade=t=in:st=0:d=0.400,fade=t=out:st=2.600:d=0.400");
    let mut report = String::new();
    for (name, filter) in [("no text", "format=yuv420p".to_string()), ("one line", one), ("two lines", two), ("as in app", full)] {
        let mut failed = Vec::new();
        for _ in 0..25 {
            let out = Command::new(&ffmpeg).current_dir(&dir)
                .args(["-hide_banner", "-loglevel", "warning", "-y", "-f", "lavfi", "-i", "color=c=black:s=480x480:r=30", "-vf", &filter,
                    "-t", "3", "-c:v", "libx264", "-preset", "medium", "out.mp4"])
                .output().unwrap();
            if !out.status.success() {
                failed.push(format!("{} {:?}", out.status, String::from_utf8_lossy(&out.stderr).lines().rev().take(3).collect::<Vec<_>>()));
            }
        }
        report += &format!("\nDIAG {name}: {} of 25 failed {:?}", failed.len(), failed.first());
    }
    panic!("{report}");
}
