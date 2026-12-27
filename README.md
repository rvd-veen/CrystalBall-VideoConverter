# Crystal Ball Video Converter

A Windows desktop utility that converts videos into a format compatible with the 4GB Crystal Ball device.

## Features
- Convert videos to square 480 × 480 MP4 (H.264, yuv420p, 30 fps, AAC).
- Keep the full image with black bars or crop to fill the square.
- Add multiple videos, arrange playback order, and combine them.
- Choose an output folder and copy completed videos to a USB drive.
- Original source videos are never deleted.
- Temporary segments are stored privately under `%LOCALAPPDATA%\CrystalBallVideoConverter\Temp` and removed after processing.
- Stop an active conversion safely; completed output files are kept and incomplete temporary files are removed.
- FFmpeg is bundled with the Windows installer.

## Install
Download the setup file from [GitHub Releases](https://github.com/rvd-veen/CrystalBall-VideoConverter/releases) and run it. The installer creates Start Menu and optional desktop shortcuts.

The application uses Windows PowerShell 5.1 and Windows Forms. The setup installs the application; it is not a native standalone EXE.

## Build
A Git tag such as `v1.0.1` triggers the Windows GitHub Actions workflow. It downloads FFmpeg, compiles the Inno Setup installer, and attaches it to a GitHub Release. You can also run the workflow manually from the Actions tab.

## FFmpeg licensing
The workflow downloads the FFmpeg Essentials build from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/). The exact license obligations depend on the downloaded build configuration. The installer includes the GPL-3.0 license text and a build notice; review the provider's current build configuration and corresponding-source availability before public distribution.

## Data locations
- Application: `%ProgramFiles%\CrystalBallVideoConverter`
- Temporary work files: `%LOCALAPPDATA%\CrystalBallVideoConverter\Temp`
- Converted videos: `%USERPROFILE%\Videos\CrystalBallVideoConverter`

## Current limitations
- The application interface is currently Dutch.
- The app can check GitHub Releases for updates and launch the new installer. Running the installer over an existing installation updates the application in the same Program Files folder; user videos and settings are kept.
