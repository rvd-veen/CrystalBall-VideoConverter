# AI agent and developer guide

This file is the project handoff for maintainers, coding assistants, and other AI agents. Read it together with `README.md`, `CONTRIBUTING.md`, and `CODE_SIGNING_POLICY.md` before making changes.

## 1. Project at a glance

- Repository: https://github.com/rvd-veen/CrystalBall-VideoConverter
- Product: Windows desktop utility for preparing videos for the 4GB Crystal Ball device.
- Main implementation: `CrystalBall-VideoConverter.ps1` (Windows PowerShell 5.1 + Windows Forms).
- Launcher: `installer/CrystalBall-Launcher.vbs` (starts PowerShell without leaving a console window visible).
- Installer: `installer/CrystalBall-VideoConverter.iss` (Inno Setup).
- CI/release workflow: `.github/workflows/windows-release.yml`.
- Assets: `assets/CrystalBall.ico`.
- Current source/installer version at the time this guide was written: **1.0.8**. Always verify the current version from the source and workflow before editing; do not assume this document stays current.

This is a PowerShell application packaged by an installer. It is not a native standalone executable.

## 2. Read before editing

1. Read the relevant parts of `README.md`, this file, `CONTRIBUTING.md`, and `CODE_SIGNING_POLICY.md`.
2. Inspect the current source, installer and workflow on the active default branch. Do not rely on old chat history, stale release notes, or assumptions about file paths.
3. Identify the user's requested scope. Make the smallest complete change; avoid unrelated refactors.
4. Check the latest GitHub Actions run and release state before claiming that a build or release succeeded.

## 3. Core product behavior

The application:
- Converts one or more videos to MP4, 480 × 480, H.264, yuv420p, 30 fps, AAC.
- Supports Fit (preserve the complete image with bars where needed) and Fill (crop to fill).
- Supports adding multiple videos, arranging their order, and optionally combining them.
- Lets the user choose an output folder.
- Copies MP4 files to a connected device's root-level `VIDEO` folder after detecting/selecting the target drive.
- Checks copy results and does not overwrite existing files.
- Offers a manual GitHub Releases update check and, after explicit user confirmation, downloads and starts the newer installer.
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

- Installed application: `%ProgramFiles%\\CrystalBallVideoConverter`
- User temporary files: `%LOCALAPPDATA%\\CrystalBallVideoConverter\\Temp`
- Converted videos default folder: `%USERPROFILE%\\Videos\\CrystalBallVideoConverter`
- USB destination: `VIDEO` directly under the selected drive root.

The app must write user data only to user-writable locations, not into Program Files.

## 6. Localization

- Default language is currently Dutch; English is selected through the language dropdown.
- Translation dictionary and helper `T` are near the top of `CrystalBall-VideoConverter.ps1`.
- Keep the Dutch source phrase as the translation key and add/update its English equivalent in `$script:Translations.en`.
- Dynamic PowerShell expressions in translation strings are intentionally expanded when `T` renders them. Preserve variable names, subexpressions, escape sequences such as ` `r`n`, and formatting placeholders exactly between the Dutch key and English value.
- When adding a user-facing string, check every relevant UI path: initial controls, status text, log output, error dialogs, confirmation dialogs, update flow, and any secondary forms.
- Static controls are refreshed by the language-switching function. If you add a new control, wire it into that function so changing language updates it immediately.
- Installer language is configured separately in `installer/CrystalBall-VideoConverter.iss`; update both Dutch and English custom messages when changing installer-visible text.
- Do not state that localization is complete without checking for newly introduced untranslated strings and verifying the UI on Windows.

## 7. Conversion and process implementation notes

- FFmpeg and ffprobe are bundled into the installer by CI under `ffmpeg/bin`.
- The build copies the root PowerShell script into `publish/`; do not assume the script lives under `publish/` in the repository.
- Preserve the existing FFmpeg output compatibility settings unless the owner explicitly requests a format change.
- Conversion writes to a unique temporary `.partial.mp4` under the app Temp directory, then moves a successful result to the final output path.
- Be careful with PowerShell 5.1 syntax and Windows Forms event handlers. Avoid PowerShell 7-only syntax/APIs.
- The app hides and detaches from its launching console. Hidden-console behavior matters: progress output and process launch methods can behave differently without an interactive console.
- The updater currently suppresses PowerShell progress output around `Invoke-WebRequest` and starts the downloaded installer through `System.Diagnostics.ProcessStartInfo` with `UseShellExecute = $true`. Do not casually revert this; it was added to avoid a hidden-console Win32 error.

## 8. Build and validation

The GitHub Actions workflow is `.github/workflows/windows-release.yml`.

On pushes to `main`, the workflow:
1. Determines the version (tag version for tag builds; fallback version for branch builds).
2. Copies the root PowerShell source and launcher into `publish/`.
3. Downloads FFmpeg from gyan.dev and includes license/notice files.
4. Parses the staged PowerShell script to validate syntax.
5. Installs Inno Setup and compiles the installer.
6. Uploads the installer as a workflow artifact.

On a pushed tag matching `v*`, the workflow also publishes a GitHub Release with the installer attached. A manual workflow dispatch is also supported.

Before reporting completion:
- Inspect the workflow run for the exact commit being changed.
- Confirm all relevant jobs/steps completed successfully.
- If the workflow fails, inspect the failing step/log and distinguish code failures from transient network/dependency failures.
- Confirm the artifact exists before linking or claiming it is available.
- Remember: PowerShell parser validation is not a substitute for testing the actual WinForms UI and conversion on Windows.

Suggested manual Windows smoke test:
1. Install/update using the generated setup executable.
2. Launch from Start Menu and desktop shortcut; verify no console window remains.
3. Switch Dutch ↔ English and inspect every visible control.
4. Convert a short sample in both Fit and Fill modes.
5. Combine two sample videos and check playback/order.
6. Cancel a longer conversion; confirm completed outputs remain and partial files are removed.
7. Copy to a test USB drive with a root-level `VIDEO` folder; test one drive, multiple candidate drives, duplicate filenames, and disconnect/error handling.
8. Test update check with no update and with a newer test release only when safe to do so.

## 9. Versioning and releases

- Keep the source `$AppVersion`, installer `MyAppVersion`, and workflow fallback version consistent where applicable. The workflow substitutes the version during packaging, but the committed defaults should still be intentional.
- Use semantic versioning for releases and ensure the tag is `vX.Y.Z`.
- Do not create or push a release tag unless explicitly authorized by the owner.
- Verify the release contains the expected installer asset. A GitHub Release without the setup EXE is not a usable release.
- The app's updater reads the latest GitHub Release and expects an asset named like `CrystalBall-Video-Converter-Setup-X.Y.Z.exe`.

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
