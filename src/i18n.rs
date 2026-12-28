//! All user-facing text. Every message has a Dutch and an English form, so the
//! compiler rejects a message that lacks a translation.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Nl,
    En,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    Title, Intro, Selected, DropHint, AddVideos, Clear, SaveTo, Browse, FitQuestion, Fit, Fill,
    Combine, OrderHint, Up, Down, Start, Copy, CheckUpdates, Stop, Ready, StopRequested,
    Added { total: usize, added: usize },
    CombineOn, SelectVideos, VideoFiles, AllFiles, Cleared, ChooseOutput,
    Preparing { i: usize, n: usize, name: String },
    ConvertFailed(String), MergeFailed, Merging, CombinedFile(String), OrderUsed, Item(String),
    NoSelectionTitle, NoSelection, FfmpegMissingTitle, FfmpegMissing, NoOutputTitle, NoOutput,
    OutputUnavailableTitle, OutputUnavailable(String), NoWriteTitle, NoWrite(String),
    NoSourcesTitle, NoSources,
    CombineError(Box<Msg>),
    /// Text from Windows or FFmpeg, shown as it is.
    Raw(String),
    Processing { i: usize, n: usize, name: String },
    ItemError { name: String, error: String },
    Ok(String), OriginalKept(String), SaveError(String),
    CancelledStatus { ok: usize, failed: usize },
    StoppedTitle, Stopped,
    DoneStatus { ok: usize, failed: usize },
    DoneTitle, Done { ok: usize, failed: usize },
    OutputMissing, NoMp4Title, NoMp4(String), UsbTitle, UsbError(String),
    NoDeviceTitle, NoDevice, DeviceFoundTitle, DeviceFound { label: String, folder: String },
    PickTitle, Pick, Continue, Cancel, Yes, No, Close,
    AllPresentTitle, AllPresent, UnavailableTitle, Unavailable,
    NoSpaceTitle, NoSpace { need: u64, free: u64 },
    ConfirmCopyTitle, ConfirmCopy { n: usize, folder: String },
    CopyingTo(String), Copying { i: usize, n: usize, name: String },
    Disconnected, AlreadyExists, Copied(String), SizeMismatch,
    CopyError { name: String, error: Box<Msg> }, CopyCancelled, CopyAborted,
    CopyStatus { ok: usize, failed: usize }, CopyDone { ok: usize, failed: usize },
    CheckingUpdates, LatestStatus(String), Latest(String), NoUpdateTitle, NoInstaller,
    UpdateAvailableTitle, UpdateAvailable { latest: String, current: String }, Downloading,
    DownloadIncomplete, UpdateFailedStatus, UpdateFailed(String), UpdateFailedTitle,
    BusyTitle, BusyConvert, BusyCopy, FolderError(String),
}

fn mb(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / (1024.0 * 1024.0))
}

impl Msg {
    pub fn text(&self, lang: Lang) -> String {
        use Msg::*;
        macro_rules! t {
            ($nl:literal, $en:literal) => {
                match lang {
                    Lang::Nl => format!($nl),
                    Lang::En => format!($en),
                }
            };
        }
        match self {
            Title => t!("Video's klaarmaken voor je Crystal Ball", "Prepare videos for your Crystal Ball"),
            Intro => t!("Voeg één of meer video's toe. De app maakt compatibele MP4-video's van 480 × 480 pixels. Je originelen blijven altijd behouden.", "Add one or more videos. The app creates compatible 480 × 480 MP4 videos. Your original files are always kept."),
            Selected => t!("Geselecteerde video's:", "Selected videos:"),
            DropHint => t!("Tip: sleep video's vanuit Verkenner hierheen om ze toe te voegen.", "Tip: drag videos here from File Explorer to add them."),
            AddVideos => t!("Video's toevoegen...", "Add videos..."),
            Clear => t!("Selectie wissen", "Clear selection"),
            SaveTo => t!("Eindresultaten opslaan in:", "Save converted videos to:"),
            Browse => t!("Bladeren...", "Browse..."),
            FitQuestion => t!("Hoe moet het beeld passend worden gemaakt?", "How should the video fit the square?"),
            Fit => t!("Alles behouden (eventueel zwarte randen)", "Fit (keep the full image; add black bars if needed)"),
            Fill => t!("Beeld vullen (randen van video kunnen wegvallen)", "Fill (crop the edges if needed)"),
            Combine => t!("Geselecteerde video's samenvoegen tot één filmpje", "Combine selected videos into one movie"),
            OrderHint => t!("Bij samenvoegen: oudste video eerst, nieuwste als laatste. Zelf aanpassen kan met Omhoog/Omlaag.", "When combining: oldest video first, newest last. Change it with Move up / Move down."),
            Up => t!("Omhoog", "Move up"),
            Down => t!("Omlaag", "Move down"),
            Start => t!("Start conversie", "Start conversion"),
            Msg::Copy => t!("Kopieer naar Crystal Ball", "Copy to Crystal Ball"),
            CheckUpdates => t!("Controleren op updates", "Check for updates"),
            Stop => t!("Stoppen", "Stop"),
            Ready => t!("Klaar om video's toe te voegen.", "Ready to add videos."),
            StopRequested => t!("Stoppen aangevraagd... huidige bewerking wordt veilig afgebroken.", "Stop requested... the current operation is being safely cancelled."),
            Added { total, added } => t!("{total} video('s) geselecteerd. {added} nieuw toegevoegd.", "{total} video(s) selected. {added} newly added."),
            CombineOn => t!("Samenvoegen ingeschakeld: oudste video eerst.", "Combine enabled: oldest video first."),
            SelectVideos => t!("Selecteer video's", "Select videos"),
            VideoFiles => t!("Videobestanden", "Video files"),
            AllFiles => t!("Alle bestanden", "All files"),
            Cleared => t!("Selectie gewist.", "Selection cleared."),
            ChooseOutput => t!("Kies de map waarin de omgezette video's worden opgeslagen", "Choose the folder where converted videos will be saved"),
            Preparing { i, n, name } => t!("Video voorbereiden {i} van {n}: {name}", "Preparing video {i} of {n}: {name}"),
            ConvertFailed(name) => t!("Omzetten van '{name}' is mislukt.", "Conversion failed for '{name}'."),
            MergeFailed => t!("Het samenvoegen van de videodelen is mislukt.", "Combining the video segments failed."),
            Merging => t!("Alle video's samenvoegen tot één filmpje...", "Combining all videos into one movie..."),
            CombinedFile(p) => t!("Samengevoegd bestand: {p}", "Combined file: {p}"),
            OrderUsed => t!("Gebruikte volgorde:", "Order used:"),
            Item(name) => t!(" - {name}", " - {name}"),
            NoSelectionTitle => t!("Geen video's geselecteerd", "No videos selected"),
            NoSelection => t!("Voeg eerst één of meer video's toe.", "Add one or more videos first."),
            FfmpegMissingTitle => t!("FFmpeg ontbreekt", "FFmpeg missing"),
            FfmpegMissing => t!("De meegeleverde FFmpeg-bestanden ontbreken. Voer de installatie opnieuw uit of herstel de applicatie.", "The bundled FFmpeg files are missing. Reinstall or repair the application."),
            NoOutputTitle => t!("Opslagmap ontbreekt", "Output folder missing"),
            NoOutput => t!("Kies eerst een opslagmap.", "Choose an output folder first."),
            OutputUnavailableTitle => t!("Uitvoermap niet beschikbaar", "Output folder unavailable"),
            OutputUnavailable(e) => t!("De uitvoermap kan niet worden aangemaakt:\n{e}", "The output folder could not be created:\n{e}"),
            NoWriteTitle => t!("Geen schrijfrechten", "No write permission"),
            NoWrite(d) => t!("Er kan niet naar deze map worden geschreven:\n{d}\n\nKies een andere map of controleer de toegangsrechten.", "Cannot write to this folder:\n{d}\n\nChoose another folder or check your permissions."),
            NoSourcesTitle => t!("Bronbestanden ontbreken", "Source files missing"),
            NoSources => t!("Geen van de geselecteerde videobestanden bestaat nog. Voeg de video's opnieuw toe.", "None of the selected video files can be found. Add the videos again."),
            CombineError(e) => {
                let e = e.text(lang);
                t!("FOUT bij samenvoegen: {e}", "ERROR while combining: {e}")
            }
            Raw(text) => text.clone(),
            Processing { i, n, name } => t!("Bezig met {i} van {n}: {name}", "Processing {i} of {n}: {name}"),
            ItemError { name, error } => t!("FOUT: {name} - {error} (origineel behouden)", "ERROR: {name} - {error} (original kept)"),
            Msg::Ok(name) => t!("OK: {name}", "OK: {name}"),
            OriginalKept(name) => t!("Origineel behouden: {name}", "Original kept: {name}"),
            SaveError(e) => t!("FOUT: resultaat kon niet definitief worden opgeslagen; origineel behouden: {e}", "ERROR: could not save the final result; original kept: {e}"),
            CancelledStatus { ok, failed } => t!("Geannuleerd. Gelukt: {ok} | Mislukt: {failed}", "Cancelled. Successful: {ok} | Failed: {failed}"),
            StoppedTitle => t!("Verwerking gestopt", "Processing stopped"),
            Stopped => t!("De verwerking is gestopt. Voltooide resultaten zijn bewaard; tijdelijke bestanden zijn opgeruimd. Originelen zijn behouden.", "Processing stopped. Completed results have been kept; temporary files were cleaned up. Original files are kept."),
            DoneStatus { ok, failed } => t!("Klaar. Gelukt: {ok} | Mislukt: {failed}", "Done. Successful: {ok} | Failed: {failed}"),
            DoneTitle => t!("Klaar", "Done"),
            Done { ok, failed } => t!("Verwerking afgerond.\nGelukt: {ok}\nMislukt: {failed}\n\nAlle originele videobestanden zijn behouden.", "Processing complete.\nSuccessful: {ok}\nFailed: {failed}\n\nAll original video files have been kept."),
            OutputMissing => t!("De gekozen uitvoermap bestaat niet. Kies eerst een geldige map.", "The selected output folder does not exist. Choose a valid folder first."),
            NoMp4Title => t!("Geen video's gevonden", "No videos found"),
            NoMp4(d) => t!("Er staan nog geen MP4-video's in:\n{d}", "There are no MP4 videos in:\n{d}"),
            UsbTitle => t!("USB-detectie", "USB detection"),
            UsbError(e) => t!("De aangesloten apparaten konden niet worden gecontroleerd: {e}", "Connected devices could not be checked: {e}"),
            NoDeviceTitle => t!("Kristallen bol niet gevonden", "Crystal Ball not found"),
            NoDevice => t!("Geen aangesloten station gevonden met een map VIDEO in de hoofdmap.\n\nSluit de kristallen bol aan en controleer of de map VIDEO direct op de schijf staat.", "No connected drive with a VIDEO folder in its root was found.\n\nConnect your Crystal Ball and make sure the VIDEO folder is directly on the drive."),
            DeviceFoundTitle => t!("Apparaat gevonden", "Device found"),
            DeviceFound { label, folder } => t!("Ik heb dit apparaat gevonden:\n\n{label}\n\nKopiëren naar {folder}?", "This device was found:\n\n{label}\n\nCopy to {folder}?"),
            PickTitle => t!("Kies de kristallen bol", "Select your Crystal Ball"),
            Pick => t!("Er zijn meerdere stations met een map VIDEO gevonden. Kies het juiste apparaat:", "Multiple drives with a VIDEO folder were found. Select the correct device:"),
            Continue => t!("Doorgaan", "Continue"),
            Cancel => t!("Annuleren", "Cancel"),
            Yes => t!("Ja", "Yes"),
            No => t!("Nee", "No"),
            Close => t!("OK", "OK"),
            AllPresentTitle => t!("Alles is al aanwezig", "Everything is already there"),
            AllPresent => t!("Alle video's staan al op de kristallen bol. Er is niets gekopieerd.", "All videos are already on the Crystal Ball. Nothing was copied."),
            UnavailableTitle => t!("Apparaat niet beschikbaar", "Device unavailable"),
            Unavailable => t!("De VIDEO-map is niet meer bereikbaar. Controleer de USB-verbinding en probeer opnieuw.", "The VIDEO folder is no longer accessible. Check the USB connection and try again."),
            NoSpaceTitle => t!("Onvoldoende opslagruimte", "Not enough storage space"),
            NoSpace { need, free } => {
                let (need, free) = (mb(*need), mb(*free));
                t!("Waarschijnlijk onvoldoende vrije ruimte op de kristallen bol.\nNodig: {need} MB\nVrij: {free} MB\n\nMaak ruimte vrij of kies minder video's.", "Probably not enough free space on the Crystal Ball.\nRequired: {need} MB\nAvailable: {free} MB\n\nFree up space or select fewer videos.")
            }
            ConfirmCopyTitle => t!("Kopiëren bevestigen", "Confirm copy"),
            ConfirmCopy { n, folder } => t!("{n} nieuwe video('s) worden gekopieerd naar:\n{folder}\n\nBestaande bestanden blijven staan. Doorgaan?", "{n} new video(s) will be copied to:\n{folder}\n\nExisting files will be kept. Continue?"),
            CopyingTo(f) => t!("Kopiëren naar {f}", "Copying to {f}"),
            Copying { i, n, name } => t!("Kopiëren {i} van {n}: {name}", "Copying {i} of {n}: {name}"),
            Disconnected => t!("De VIDEO-map is niet meer bereikbaar. Is de kristallen bol losgekoppeld?", "The VIDEO folder is no longer accessible. Has the Crystal Ball been disconnected?"),
            AlreadyExists => t!("Er bestaat inmiddels al een bestand met deze naam. Het bestaande bestand is niet overschreven.", "A file with this name already exists. The existing file was not overwritten."),
            Copied(name) => t!("Gekopieerd en gecontroleerd: {name}", "Copied and verified: {name}"),
            SizeMismatch => t!("Bestandsgrootte wijkt af na kopiëren; het onvolledige bestand wordt verwijderd.", "File size differs after copying; the incomplete file will be deleted."),
            CopyError { name, error } => {
                let error = error.text(lang);
                t!("FOUT bij {name}: {error}", "ERROR for {name}: {error}")
            }
            CopyCancelled => t!("Kopiëren gestopt.", "Copying stopped."),
            CopyAborted => t!("Apparaat niet meer bereikbaar; overige kopieeracties worden gestopt.", "Device is no longer accessible; remaining copy operations will be stopped."),
            CopyStatus { ok, failed } => t!("Kopiëren klaar. Gelukt: {ok} | Mislukt: {failed}", "Copy complete. Successful: {ok} | Failed: {failed}"),
            CopyDone { ok, failed } => t!("Kopiëren afgerond.\nGelukt: {ok}\nMislukt: {failed}\n\nBestaande video's zijn niet overschreven.", "Copy complete.\nSuccessful: {ok}\nFailed: {failed}\n\nExisting videos were not overwritten."),
            CheckingUpdates => t!("Controleren op updates...", "Checking for updates..."),
            LatestStatus(v) => t!("Je gebruikt de nieuwste versie ({v}).", "You are using the latest version ({v})."),
            Latest(v) => t!("Je gebruikt al de nieuwste versie ({v}).", "You are already using the latest version ({v})."),
            NoUpdateTitle => t!("Geen update beschikbaar", "No update available"),
            NoInstaller => t!("De nieuwste GitHub-release bevat geen installerbestand.", "The latest GitHub release does not contain an installer file."),
            UpdateAvailableTitle => t!("Update beschikbaar", "Update available"),
            UpdateAvailable { latest, current } => t!("Versie {latest} is beschikbaar. Je huidige versie is {current}. Wilt u de update downloaden en installeren? De app wordt hiervoor afgesloten.", "Version {latest} is available. Your current version is {current}. Do you want to download and install the update? The app will close."),
            Downloading => t!("Update downloaden...", "Downloading update..."),
            DownloadIncomplete => t!("De installerdownload lijkt onvolledig.", "The installer download appears to be incomplete."),
            UpdateFailedStatus => t!("Updatecontrole mislukt.", "Update check failed."),
            UpdateFailed(e) => t!("Updatecontrole mislukt: {e}. Download eventueel handmatig via GitHub Releases.", "Update check failed: {e}. You can also download it manually from GitHub Releases."),
            UpdateFailedTitle => t!("Update mislukt", "Update failed"),
            BusyTitle => t!("Bezig", "Busy"),
            BusyConvert => t!("Er is nog een conversie bezig. Wil je die stoppen en de app afsluiten? Voltooide video's blijven bewaard.", "A conversion is still running. Do you want to stop it and close the app? Completed videos are kept."),
            BusyCopy => t!("Er wordt nog gekopieerd. Wil je dat stoppen en de app afsluiten? Volledig gekopieerde video's blijven staan.", "Videos are still being copied. Do you want to stop and close the app? Fully copied videos are kept."),
            FolderError(e) => t!("De gebruikersmappen konden niet worden aangemaakt. Controleer de toegangsrechten.\n{e}", "The user folders could not be created. Check your permissions.\n{e}"),
        }
    }
}
