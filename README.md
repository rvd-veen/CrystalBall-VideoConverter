# Crystal Ball Video Converter

**[Nederlands](#nederlands)** · **[English](#english)**

---

## Nederlands

Een Windows-programma dat video's geschikt maakt voor het Crystal Ball-apparaat met 4 GB opslag.

### Wat kan het?
- Video's omzetten naar vierkante MP4's van 480 × 480 pixels (H.264, yuv420p, 30 fps, AAC).
- Het hele beeld behouden met zwarte randen, of het vierkant vullen door randen weg te snijden.
- Meerdere video's toevoegen (ook door ze in het venster te slepen), de volgorde aanpassen en samenvoegen tot één filmpje.
- Zelf een uitvoermap kiezen en de video's naar de map `VIDEO` op het apparaat kopiëren. Bestaande bestanden worden nooit overschreven.
- Een conversie veilig stoppen. Voltooide video's blijven bewaard en tijdelijke bestanden worden opgeruimd.
- Handmatig controleren op updates.
- Nederlands en Engels, in de app en in de installer.

Je originele video's worden nooit gewijzigd of verwijderd.

### Installeren
1. Download `CrystalBall-Video-Converter-Setup-X.Y.Z.exe` van de [releasepagina](https://github.com/rvd-veen/CrystalBall-VideoConverter/releases).
2. Start het bestand en volg de stappen. FFmpeg zit erbij, je hoeft niets anders te installeren.

Heb je versie 1.x? Installeer 2.x er gewoon overheen, of gebruik de knop **Controleren op updates**. Je video's blijven staan. Een snelkoppeling die je zelf naar de oude versie hebt gemaakt, moet je opnieuw maken.

De installer is niet digitaal ondertekend. Windows kan daarom waarschuwen voor een onbekende uitgever. Zie [Ondertekening](#licentie-en-ondertekening).

### Gebruiken
1. Voeg je video's toe.
2. Kies hoe het beeld passend wordt gemaakt en of je wilt samenvoegen.
3. Klik op **Start conversie**.
4. Sluit de kristallen bol aan en klik op **Kopieer naar Crystal Ball**.

### Waar staan de bestanden?
- Programma: `%ProgramFiles%\CrystalBallVideoConverter`
- Tijdelijke bestanden: `%LOCALAPPDATA%\CrystalBallVideoConverter\Temp`
- Omgezette video's: standaard `CrystalBallVideoConverter` in je map Video's

### Licentie en ondertekening
De broncode valt onder de [MIT-licentie](LICENSE). Onderdelen van derden, zoals FFmpeg (van [gyan.dev](https://www.gyan.dev/ffmpeg/builds/)), houden hun eigen licentie. De teksten staan in de map `LICENSES` van de installatie.

De aanvraag bij het open-sourceprogramma van SignPath Foundation is niet geaccepteerd. Er is geen vertrouwd certificaat ingesteld. Download installers alleen van de officiële releasepagina. Zie het [ondertekeningsbeleid](CODE_SIGNING_POLICY.md) (Engels).

---

## English

A Windows program that prepares videos for the 4GB Crystal Ball device.

### What it does
- Converts videos to square 480 × 480 MP4 (H.264, yuv420p, 30 fps, AAC).
- Keeps the full image with black bars, or fills the square by cropping the edges.
- Adds multiple videos (drag and drop works too), lets you change their order and combines them into one movie.
- Lets you choose an output folder and copy the videos to the `VIDEO` folder on the device. Existing files are never overwritten.
- Stops a conversion safely. Completed videos are kept and temporary files are removed.
- Checks for updates when you ask it to.
- Dutch and English, in the application and in the installer.

Your original videos are never changed or deleted.

### Install
1. Download `CrystalBall-Video-Converter-Setup-X.Y.Z.exe` from the [releases page](https://github.com/rvd-veen/CrystalBall-VideoConverter/releases).
2. Run it and follow the steps. FFmpeg is included; nothing else is needed.

Upgrading from 1.x? Install 2.x over it, or use **Check for updates**. Your videos are kept. A shortcut you made yourself to the old version has to be created again.

The installer is not digitally signed, so Windows may warn about an unknown publisher. See [Signing](#license-and-signing).

### Use
1. Add your videos.
2. Choose how the image should fit and whether to combine them.
3. Click **Start conversion**.
4. Connect the Crystal Ball and click **Copy to Crystal Ball**.

### Where are the files?
- Program: `%ProgramFiles%\CrystalBallVideoConverter`
- Temporary files: `%LOCALAPPDATA%\CrystalBallVideoConverter\Temp`
- Converted videos: by default `CrystalBallVideoConverter` in your Videos folder

### License and signing
The source code is under the [MIT License](LICENSE). Third-party components, such as FFmpeg (from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/)), keep their own licenses. The texts are in the `LICENSES` folder of the installation.

The application to the SignPath Foundation open-source program was not accepted. No trusted signing certificate is configured. Only download installers from the official releases page. See the [code signing policy](CODE_SIGNING_POLICY.md).

---

## For developers / Voor ontwikkelaars

The application is written in Rust (egui). `cargo build --release` builds it; FFmpeg must be on `PATH` when you run it outside the installer. GitHub Actions tests on Windows, builds the installer and runs an end-to-end test. A tag `vX.Y.Z` that matches `Cargo.toml` publishes a release.

Read [AGENTS.md](AGENTS.md) before changing the code, and see [CONTRIBUTING.md](CONTRIBUTING.md).
