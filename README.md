# Crystal Ball Video Converter

A Windows desktop utility that converts videos into a format compatible with the 4GB Crystal Ball device.

## Features
- Convert videos to square 480 × 480 MP4 (H.264, yuv420p, 30 fps, AAC).
- Keep the full image with black bars or crop to fill the square.
- Add multiple videos, arrange playback order, and combine them.
- Choose an output folder and copy completed videos to a USB drive.
- Original source videos are never deleted.
- Temporary segments are stored privately under `%LOCALAPPDATA%\\CrystalBallVideoConverter\\Temp` and removed after processing.
- Stop an active conversion safely; completed output files are kept and incomplete temporary files are removed.
- FFmpeg is bundled with the Windows installer.

## Install
Download the setup file from [GitHub Releases](https://github.com/rvd-veen/CrystalBall-VideoConverter/releases) and run it. The installer creates Start Menu and optional desktop shortcuts.

The application is a native Windows program written in Rust. Installing 2.x over 1.x upgrades the existing installation.

## Build
Run `cargo build --release` for the application (FFmpeg must be on `PATH` when running it outside the installer). The GitHub Actions workflow tests on Windows, builds the installer and runs an end-to-end test. A Git tag `vX.Y.Z` that matches `Cargo.toml` also publishes a GitHub Release.

## Open source license
The original Crystal Ball Video Converter source code is licensed under the [MIT License](LICENSE). Contributions to the original project source are covered by the same license unless explicitly stated otherwise.

Third-party components are not relicensed by this project. In particular, FFmpeg is downloaded separately during the build from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/); its own license terms and notices continue to apply. See the installer\'s `LICENSES` folder and the upstream build information.

## Code signing policy
See [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md). The project applied to the SignPath Foundation open-source signing program but was not accepted. No trusted signing certificate is currently configured, so Windows SmartScreen may show an unknown-publisher warning. Only download installers from the official GitHub Releases page.

## Development and AI-agent instructions
See [AGENTS.md](AGENTS.md) before changing the code. It contains the project architecture, important behavior and safety invariants, build/release process, validation steps, and practical instructions for AI coding agents.

## Contributions and security
See [CONTRIBUTING.md](CONTRIBUTING.md) for contribution, review, and release-security guidelines.

## Data locations
- Application: `%ProgramFiles%\\CrystalBallVideoConverter`
- Temporary work files: `%LOCALAPPDATA%\\CrystalBallVideoConverter\\Temp`
- Converted videos: `%USERPROFILE%\\Videos\\CrystalBallVideoConverter`

## Current limitations
- The installer and application interface support Dutch and English.
- The application includes a Dutch/English language selector. The main interface, conversion messages, USB copy workflow, dialogs, and update messages are available in both languages.
- The app can check GitHub Releases for updates and launch the new installer. Running the installer over an existing installation updates the application in the same Program Files folder; user videos and settings are kept.
