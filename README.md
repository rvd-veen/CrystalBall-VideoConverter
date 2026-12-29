# Memory Ball Video Maker

**NL:** video's, foto's en muziek in één filmpje, voor je memory ball (Crystal Ball) en voor andere schermen en apps.
**EN:** videos, photos and music in one movie, for your memory ball (Crystal Ball) and for other screens and apps.

*Voorheen / formerly: Crystal Ball Video Converter.*

**[Nederlands](#nederlands)** · **[English](#english)**

---

## Nederlands

Een Windows-programma dat video's en foto's geschikt maakt voor het Crystal Ball-apparaat met 4 GB opslag.

### Ook voor gewone video's en andere doeleinden
Je hebt geen memory ball nodig. Je kunt de app ook gebruiken om gewoon video's om te zetten naar MP4 of samen te voegen, bijvoorbeeld voor een tv, telefoon, fotolijst, presentatie of sociale media. Alle functies werken dan ook:

- Video's omzetten naar MP4 (MP4, MOV, AVI, MKV, WMV, WEBM, M4V en 3GP als invoer), elk apart of samengevoegd tot één film.
- Foto's ertussen zetten en zelf de volgorde en de tijd per foto bepalen.
- Achtergrondmuziek toevoegen en het volume instellen.
- Liggend, staand of vierkant, tot Full HD, in drie kwaliteiten (onder **Meer instellingen**).
- De video's in een eigen map bewaren en daar afspelen. Kopiëren naar een bol hoeft niet.

### Voor welke bol?
Voor kleine videobollen die je met een USB-kabel aan de computer aansluit. Ze worden onder verschillende namen en merken verkocht, zoals *Crystal Ball*, *Memory Sphere* of *videobol*.

| Kenmerk | Volgens productomschrijvingen |
|---|---|
| Formaat | ongeveer 7 cm |
| Geheugen | 4 GB |
| Aansluiting | USB-C (poort op de bol) |
| Bestanden | MP4 (H.264) voor video, JPG voor foto's |
| Kleuren | onder andere wit en zwart |
| Bediening en geluid | bij sommige modellen een draaiwieltje en een speaker |

Niet elk model is getest en verkopers kunnen afwijken. Probeer eerst één korte video. Foto's komen als stilstaand beeld in een video te staan. Draadloos overzetten ondersteunt de app niet.

### Wat kan het?
- Video's (en foto's: JPG, PNG, BMP, WEBP; nog geen HEIC) omzetten naar vierkante MP4's van 480 × 480 pixels (H.264, yuv420p, 30 fps, AAC).
- Het hele beeld behouden met zwarte randen, of het vierkant vullen door randen weg te snijden.
- Video's en foto's door elkaar toevoegen (ook door ze in het venster te slepen) en de volgorde bepalen door regels te verslepen. Ze worden standaard samengevoegd tot één filmpje, de oudste eerst (op opnamedatum, anders bestandsdatum). Dit kun je uitzetten.
- Klik op een video of foto om hem in de app te bekijken en te bewerken: een kwartslag draaien, begin en eind kiezen, of de tijd van een foto. Je eigen bestanden veranderen nooit.
- Een rustige overgang via zwart en een titel aan het begin (maximaal 40 tekens).
- **Bekijk een proefje**: een kort filmpje van het begin, in de app.
- Licht of donker (of zoals Windows), grotere tekst, en bestanden als lijst of als plaatjes (onder **Weergave**).
- Instellen hoe lang een foto te zien is: standaard 4 seconden, voor alle foto's samen of per foto (1 tot 60).
- Standaard het formaat van de Crystal Ball (480 × 480). Voor andere apparaten of apps kun je onder **Meer instellingen** een ander formaat (tot 1920 × 1080 of staand 1080 × 1920) en een hogere kwaliteit kiezen.
- Optioneel achtergrondmuziek toevoegen (MP3, M4A, AAC, WAV, FLAC, OGG, OPUS, WMA) en het volume van de muziek en van je video's apart instellen. Beveiligde muziek van streamingdiensten werkt niet.
- Zelf een uitvoermap kiezen en de video's naar de map `VIDEO` op het apparaat kopiëren. Bestaande bestanden worden nooit overschreven.
- Kan een bestand niet worden omgezet tijdens het samenvoegen, dan zie je de reden en kies je overslaan of stoppen.
- Een conversie pauzeren, **stoppen en bewaren** (de video wordt gemaakt van wat klaar is) of annuleren, met snelheid en resterende tijd in beeld.
- Op Windows leest de videokaart de video's waar dat kan. Lukt dat niet, loopt het vast of is de video te kort, dan doet de processor het (zie **Details**). Uit te zetten onder **Meer instellingen**.
- Een conversie veilig annuleren. Voltooide video's blijven bewaard en tijdelijke bestanden worden opgeruimd.
- Onder **Eerder gemaakt** de video's terugzien die nog in je bewaarmap staan, en afspelen.
- Handmatig controleren op updates. Een gedownloade installer wordt alleen gestart als de SHA-256 klopt met die op GitHub.
- Nederlands en Engels, in de app en in de installer.

Je originele video's worden nooit gewijzigd of verwijderd.

### Installeren
1. Download `MemoryBall-VideoMaker-Setup-X.Y.Z.exe` van de [releasepagina](https://github.com/rvd-veen/MemoryBall-VideoMaker/releases).
2. Start het bestand en volg de stappen. FFmpeg zit erbij, je hoeft niets anders te installeren.

Heb je versie 1.x? Installeer 2.x er gewoon overheen, of gebruik de knop **Zoek naar updates**. Je video's blijven staan. Een snelkoppeling die je zelf naar de oude versie hebt gemaakt, moet je opnieuw maken.

De installer is niet digitaal ondertekend. Windows kan daarom waarschuwen voor een onbekende uitgever. Zie [Ondertekening](#licentie-en-ondertekening).

### Gebruiken
1. Voeg je video's en foto's toe.
2. Kies hoe het beeld passend wordt gemaakt en of je wilt samenvoegen.
3. Klik op **Maak video**.
4. Sluit de kristallen bol aan en klik op **Zet op apparaat**. De knop is grijs zolang er geen apparaat met een map `VIDEO` is aangesloten.

### Waar staan de bestanden?
- Programma: `%ProgramFiles%\MemoryBallVideoMaker` (bij een update van een eerdere versie blijft het `CrystalBallVideoConverter`)
- Tijdelijke bestanden: `%LOCALAPPDATA%\CrystalBallVideoConverter\Temp`
- Omgezette video's: standaard `Memory Ball Video Maker` in je map Video's (video's uit `CrystalBallVideoConverter` van eerdere versies blijven daar staan en worden nog getoond)

### Licentie en ondertekening
De broncode valt onder de [MIT-licentie](LICENSE). Onderdelen van derden, zoals FFmpeg (van [gyan.dev](https://www.gyan.dev/ffmpeg/builds/)), houden hun eigen licentie. De teksten staan in de map `LICENSES` van de installatie.

De aanvraag bij het open-sourceprogramma van SignPath Foundation is niet geaccepteerd. Er is geen vertrouwd certificaat ingesteld. Download installers alleen van de officiële releasepagina. Zie het [ondertekeningsbeleid](CODE_SIGNING_POLICY.md) (Engels).

---

## English

A Windows program that prepares videos and photos for the 4GB Crystal Ball device.

### Also for ordinary videos and other uses
You do not need a memory ball. You can also use the app just to convert videos to MP4 or join them, for example for a TV, phone, photo frame, presentation or social media. All features work then too:

- Convert videos to MP4 (MP4, MOV, AVI, MKV, WMV, WEBM, M4V and 3GP as input), one by one or joined into one movie.
- Put photos in between and choose the order and the time per photo.
- Add background music and set the volume.
- Landscape, portrait or square, up to Full HD, in three qualities (under **More settings**).
- Keep the videos in your own folder and play them there. Copying to a ball is optional.

### Which ball?
For small video globes that connect to the computer with a USB cable. They are sold under various names and brands, such as *Crystal Ball*, *Memory Sphere* or *video orb*.

| Feature | According to product descriptions |
|---|---|
| Size | about 7 cm |
| Storage | 4 GB |
| Connection | USB-C (port on the ball) |
| Files | MP4 (H.264) for video, JPG for photos |
| Colours | including white and black |
| Controls and sound | some models have a control wheel and a speaker |

Not every model has been tested and sellers may differ. Try one short video first. Photos are shown as still pictures inside a video. It does not support wireless transfer.

### What it does
- Converts videos (and photos: JPG, PNG, BMP, WEBP; no HEIC yet) to square 480 × 480 MP4 (H.264, yuv420p, 30 fps, AAC).
- Keeps the full image with black bars, or fills the square by cropping the edges.
- Adds videos and photos in any mix (drag and drop works too); drag lines to set the order. By default they are combined into one movie, oldest first (by recording date, else file date). You can turn this off.
- Click a video or photo to watch and edit it in the app: turn it a quarter, choose where it starts and stops, or set the time of a photo. Your own files are never changed.
- A gentle transition through black and a title at the start (at most 40 characters).
- **Watch a sample**: a short video of the start, inside the app.
- Light or dark (or like Windows), larger text, and files as a list or as pictures (under **View**).
- Sets how long a photo is shown: 4 seconds by default, for all photos at once or per photo (1 to 60).
- Uses the Crystal Ball format (480 × 480) by default. For other devices or apps, **More settings** offers other sizes (up to 1920 × 1080 or portrait 1080 × 1920) and higher quality.
- Optionally adds background music (MP3, M4A, AAC, WAV, FLAC, OGG, OPUS, WMA), with separate volumes for the music and for your videos. Protected music from streaming services does not work.
- Lets you choose an output folder and copy the videos to the `VIDEO` folder on the device. Existing files are never overwritten.
- If a file cannot be converted while combining, you see the reason and choose to skip it or stop.
- Pause a conversion, **stop and keep** (the video is made from what is done) or cancel, with speed and time left shown.
- On Windows the graphics card reads the videos when it can. If that fails, hangs or gives a too short video, the processor does it (see **Details**). It can be switched off under **More settings**.
- Cancels a conversion safely. Completed videos are kept and temporary files are removed.
- Lists the videos still in your save folder under **Made earlier**, ready to play.
- Checks for updates when you ask it to. A downloaded installer is only started when its SHA-256 matches the one on GitHub.
- Dutch and English, in the application and in the installer.

Your original videos are never changed or deleted.

### Install
1. Download `MemoryBall-VideoMaker-Setup-X.Y.Z.exe` from the [releases page](https://github.com/rvd-veen/MemoryBall-VideoMaker/releases).
2. Run it and follow the steps. FFmpeg is included; nothing else is needed.

Upgrading from 1.x? Install 2.x over it, or use **Check for updates**. Your videos are kept. A shortcut you made yourself to the old version has to be created again.

The installer is not digitally signed, so Windows may warn about an unknown publisher. See [Signing](#license-and-signing).

### Use
1. Add your videos and photos.
2. Choose how the image should fit and whether to combine them.
3. Click **Make video**.
4. Connect the Crystal Ball and click **Put on device**. The button is greyed out while no device with a `VIDEO` folder is connected.

### Where are the files?
- Program: `%ProgramFiles%\MemoryBallVideoMaker` (an update of an earlier version stays in `CrystalBallVideoConverter`)
- Temporary files: `%LOCALAPPDATA%\CrystalBallVideoConverter\Temp`
- Converted videos: by default `Memory Ball Video Maker` in your Videos folder (videos in `CrystalBallVideoConverter` from earlier versions stay there and are still listed)

### License and signing
The source code is under the [MIT License](LICENSE). Third-party components, such as FFmpeg (from [gyan.dev](https://www.gyan.dev/ffmpeg/builds/)), keep their own licenses. The texts are in the `LICENSES` folder of the installation.

The application to the SignPath Foundation open-source program was not accepted. No trusted signing certificate is configured. Only download installers from the official releases page. See the [code signing policy](CODE_SIGNING_POLICY.md).

---

## For developers / Voor ontwikkelaars

The application is written in Rust (egui). `cargo build --release` builds it; FFmpeg must be on `PATH` when you run it outside the installer. GitHub Actions tests on Windows, builds the installer and runs an end-to-end test. A tag `vX.Y.Z` that matches `Cargo.toml` publishes a release.

Read [AGENTS.md](AGENTS.md) before changing the code, and see [CONTRIBUTING.md](CONTRIBUTING.md).
