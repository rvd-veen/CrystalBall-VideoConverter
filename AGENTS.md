# AI agent and developer guide

This file is the project handoff for maintainers, coding assistants, and other AI agents. Read it together with `README.md`, `CONTRIBUTING.md`, and `CODE_SIGNING_POLICY.md` before making changes.

## 1. Project at a glance

- Repository: https://github.com/rvd-veen/MemoryBall-VideoMaker
- Product: Windows desktop utility for making one movie from videos, photos and music, for a TV, phone or 4GB memory ball (Crystal Ball).
- Implementation (2.x): Rust with an egui/eframe window, in `src/`. A native `MomentReel.exe`.
- Installer: `installer/MomentReel.iss` (Inno Setup).
- CI/release workflow: `.github/workflows/windows-release.yml`.
- Version: `Cargo.toml` is the single source.
- The 1.x PowerShell version was removed after 2.2.2; it remains in the git history. The installer still removes its files when upgrading.

## 2. Read before editing

1. Read the relevant parts of `README.md`, this file, `CONTRIBUTING.md`, and `CODE_SIGNING_POLICY.md`.
2. Inspect the current source, installer and workflow on the active default branch. Do not rely on old chat history, stale release notes, or assumptions about file paths.
3. Identify the user's requested scope. Make the smallest complete change; avoid unrelated refactors.
4. Check the latest GitHub Actions run and release state before claiming that a build or release succeeded.

## 3. Core product behavior

The application:
- Converts videos and photos to MP4, H.264, yuv420p, 30 fps, AAC. The Crystal Ball format (480 × 480, normal quality) is the default at every start; other sizes and qualities are an explicit choice of the user.
- Supports Fit (preserve the complete image with bars where needed) and Fill (crop to fill).
- Supports adding multiple videos, arranging their order, and optionally combining them.
- Lets the user choose an output folder.
- "What is it for?" (`Purpose` in `src/app/state.rs`: ball, TV, mobile, other, social) fills in size, quality, transition and photo time. Every start and "New video" begin at the ball. Making asks for confirmation first.
- Look (3.1): rounded cards over a soft gradient, a see-through action bar (no real blur in egui), own switch widget, corners 26, text 16 and never below 13. It follows the web version.
- Shows and edits files in the window (turn, mirror, straighten, start and end, brightness, speed, sound, fade, title, sample). `convert::Edit` holds the changes per file. `src/player.rs` decodes with the bundled FFmpeg and plays sound through Windows waveOut; no media library is added. Screen code is in `src/app/screen.rs`, player and settings state in `src/app/state.rs`. Settings are kept in `%LOCALAPPDATA%\CrystalBallVideoConverter\settings.json`; the output format is not kept.
- Copies MP4 files to a connected device's root-level `VIDEO` folder after detecting/selecting the target drive.
- Checks copy results and does not overwrite existing files.
- Offers a GitHub Releases update check (by hand, and quietly at start unless turned off) and, after explicit user confirmation, downloads the newer installer and starts it only when its size and SHA-256 match the GitHub release asset.
- Provides Dutch and English UI text through an in-app language selector.

## 4. Non-negotiable behavior and safety invariants

Preserve these unless the project owner explicitly asks to change them:

- **Never delete or modify source videos.** The user expects originals to remain intact.
- **Never overwrite an existing destination video**, especially during USB copying. Check for collisions before writing and handle races safely.
- **Keep partial/intermediate conversion output out of the user's chosen export folder.** Use the app's private temporary directory and clean up incomplete files.
- **Cancellation must be safe.** Keep completed results; stop active work; remove incomplete temporary output.
- **Do not silently copy to an ambiguous drive.** If multiple drives have a root-level `VIDEO` folder, ask the user to select one and confirm the target.
- **Verify copied output** (at minimum size verification as implemented) and clean up failed temporary copies.
- **Do not put credentials, API tokens, private keys, or signing secrets in source or workflow files.**
- **Do not claim code signing is enabled.** The SignPath Foundation application was not accepted; no trusted signing certificate is configured. Windows SmartScreen may show an unknown-publisher warning. See `CODE_SIGNING_POLICY.md`.
- **Do not publish a release or create a version tag unless explicitly requested by the project owner.** A push to `main` builds an artifact; a version tag triggers publication.
- Do not claim Windows runtime testing from a syntax check or CI build. State precisely what was validated.

## 5. Important paths and data locations

- Installed application: `%ProgramFiles%\\MomentReel`; an upgrade moves here and the installer removes its own files from the old folder
- User temporary files: `%LOCALAPPDATA%\\MomentReel\\Temp` (settings.json next to it is taken over from the old `CrystalBallVideoConverter` folder)
- Converted videos default folder: the user's Videos folder, `MomentReel` subfolder (the old `Memory Ball Video Maker` and `CrystalBallVideoConverter` subfolders are still listed and copied from, never moved)
- USB destination: `VIDEO` directly under the selected drive root.

The app must write user data only to user-writable locations, not into Program Files.

## 6. Localization

- All user-facing text is in `src/i18n.rs`. Each `Msg` variant has a Dutch and an English form; the compiler rejects a missing one.
- Put messages inside other messages as `Msg`, not as already translated text.
- A Dutch system starts in Dutch (as spoken in the Netherlands, not Flemish), every other in English; the choice in the app is remembered and `--lang` wins.
- Installer text is configured separately in the `.iss` file; update both languages.

## 7. Code map and process notes

- `convert.rs`: FFmpeg arguments, temporary files, cancellation. Keep the output settings unless the owner asks for a change.
- `thumbs.rs`: preview pictures, made with FFmpeg on a background thread. `photo.rs`: EXIF orientation and date of JPEGs.
- `usb.rs`: device detection and copying. `platform.rs`: all Windows API calls. `update.rs`: GitHub Releases.
- `app.rs`: the window. Long work runs on threads and reports through a channel; never block the UI thread.
- FFmpeg runs inside a job object, so Windows ends it when the application ends.
- Moves use `MoveFileExW` without the replace flag. Do not use `std::fs::rename`, which overwrites.
- Videos given as command-line arguments are added to the list.
- The list, its order, edits, title and music are kept in `list.json` next to `settings.json` and restored at the next start. The format stays the memory ball at every start.
- On by default (owner, 3.3.0): making the video with the graphics card (`h264_qsv`, `h264_nvenc`, `h264_amf`). Each encoder is tried first and, for small sizes, must give a Baseline profile up to level 3.0. All parts of a combined video come from one encoder; when the card fails, the finished parts are made again with libx264. The owner reports it works on his PC.
- Styles: `convert::Style` is one colour matrix each, so preview and FFmpeg give the same colours. Keep it that way.
- Transitions: with `Job::blend` set, parts get a full picture every 0.5 s, are cut there without re-encoding, and only the half-second dissolve is encoded again.
- Sound: `Job::level` brings each video (not photos, muted or near-silent ones) to -16 LUFS with a fixed gain of at most 15 dB, measured before encoding. `Music::duck` lets the video sound between 200 and 3500 Hz push the music down (sidechaincompress); it does not recognise speech as such.
- Only one instance runs (named mutex). A second start hands its files over through the temp folder and brings the first window forward.
- The taskbar button shows progress (`ITaskbarList3`) and lights up when a question or the end of the work waits in a window that is not in front.
- FFmpeg is pinned by version and SHA-256 in the workflow; update both together, and the build notice with them.
- The installer must keep its `AppId`; see section 9 for its file names.

## 8. Build and validation

Local: `cargo test` (needs ffmpeg and ffprobe) and `cargo clippy --all-targets`.

The workflow runs on pushes to `main` and `rust`: tests on Windows, release build, license collection, installer, then `scripts/e2e.ps1` (upgrade from 1.0.6, convert, combine, copy to a `subst` drive, update check, close and kill during conversion, uninstall). The installer and screenshots are workflow artifacts. A `v*` tag matching the `Cargo.toml` version also publishes a release.

Before reporting completion, inspect the run for the exact commit and say what was and was not tested.

Not covered by automation, so test by hand: playback on the Crystal Ball device, a real USB device, drag and drop, the in-app download-and-install of a newer release, and the look on a high-DPI screen.

## 9. Versioning and releases

- Change the version in `Cargo.toml` (and commit the updated `Cargo.lock`).
- Use semantic versioning; the tag is `vX.Y.Z`.
- Keep the `v1.0.6` tag: the workflow builds the old installer from it for the upgrade test.
- Do not create or push a release tag unless explicitly authorized by the owner.
- The installer is `MomentReel-Setup-X.Y.Z.exe`. The release job also attaches copies named `MemoryBall-VideoMaker-Setup-` (2.2.x) and `CrystalBall-Video-Converter-Setup-` (2.2.2 and older), because installed versions only update from a name they know. Removing a copy needs the owner's decision.

## 10. AI-agent working protocol

When acting on this repository:
- Be a careful implementation partner, not an autonomous product decision-maker. Ask the owner if a product behavior, compatibility tradeoff, destructive operation, or release decision is unclear.
- Use the GitHub repository as the source of truth. Fetch current files and inspect diffs before writing.
- Make changes directly in the correct existing files; do not invent paths or claim a change was committed unless GitHub confirms it.
- Keep commits focused and use descriptive commit messages.
- After changing code, run the available validation/build workflow and inspect its result. If local Windows runtime testing is unavailable, say so plainly.
- Do not change licensing, privacy claims, security policy, supported formats, device assumptions, or release policy without explicit review.
- Report exactly: files changed, behavior changed, commit(s), validation performed and result, remaining risks or manual tests needed.
- If a requested action cannot be performed with available permissions/tools, explain the limitation and provide the smallest useful next step.

## 11. Related documentation

- [README.md](README.md) — user-facing overview, install and build basics.
- [CONTRIBUTING.md](CONTRIBUTING.md) — contribution and review expectations.
- [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md) — signing status and release trust.
- [MIT License](LICENSE).

## Name

MomentReel (earlier Memory Ball Video Maker, before that Crystal Ball Video Converter). The AppId stays, so that upgrades work. The repository keeps its old name until the owner renames it. The icon source is `assets/icon.svg`; sizes up to 32 px in `assets/MomentReel.ico` leave out the sun and mountains.
- Order: `convert::moments` decides (camera date, file name, camera number, file date; estimates are marked). Never rearrange an order the user made.
- Background music that ships with the app is synthesised in `src/tunes.rs`; never add recorded music without clear rights.
