# Video Kristallen Bol - Windows GUI
$AppVersion = "1.0.8"
$GitHubRepository = "rvd-veen/CrystalBall-VideoConverter"

# UI language and translations
$script:Language = "nl"
$script:Translations = @{
    en = @{
        'De gebruikersmappen konden niet worden aangemaakt:`r`n$BaseFolder`r`n$OutputFolder`r`n`r`nControleer de toegangsrechten.`r`nDetails: $($_.Exception.Message)' = 'The user folders could not be created:`r`n$BaseFolder`r`n$OutputFolder`r`n`r`nCheck your permissions.`r`nDetails: $($_.Exception.Message)'
        'Kan mappen niet initialiseren' = 'Unable to initialize folders'
        'Video''s klaarmaken voor je Crystal Ball' = 'Prepare videos for your Crystal Ball'
        'Voeg één of meer video''s toe. De app maakt compatibele MP4-video''s van 480 × 480 pixels. Je originelen blijven altijd behouden.' = 'Add one or more videos. The app creates compatible 480 × 480 MP4 videos. Your original files are always kept.'
        'Geselecteerde video''s:' = 'Selected videos:'
        'Tip: sleep video''s vanuit Verkenner hierheen om ze toe te voegen.' = 'Tip: drag videos here from File Explorer to add them.'
        'Video''s toevoegen...' = 'Add videos...'
        'Selectie wissen' = 'Clear selection'
        'Eindresultaten opslaan in:' = 'Save converted videos to:'
        'Bladeren...' = 'Browse...'
        'Hoe moet het beeld passend worden gemaakt?' = 'How should the video fit the square?'
        'Alles behouden (eventueel zwarte randen)' = 'Fit (keep the full image; add black bars if needed)'
        'Beeld vullen (randen van video kunnen wegvallen)' = 'Fill (crop the edges if needed)'
        'Geselecteerde video''s samenvoegen tot één filmpje' = 'Combine selected videos into one movie'
        'Standaard: oudste eerst op basis van datum gewijzigd. Pas volgorde zelf aan met Omhoog/Omlaag.' = 'Default order: oldest modified first. Change the order with Move up / Move down.'
        'Omhoog' = 'Move up'
        'Omlaag' = 'Move down'
        'Start conversie' = 'Start conversion'
        'Kopieer naar Crystal Ball' = 'Copy to Crystal Ball'
        'Controleren op updates' = 'Check for updates'
        'Stoppen' = 'Stop'
        'Stoppen aangevraagd... huidige bewerking wordt veilig afgebroken.' = 'Stop requested... the current operation is being safely cancelled.'
        'Klaar om video''s toe te voegen.' = 'Ready to add videos.'
        '$($script:files.Count) video(''s) geselecteerd. $added nieuw toegevoegd.' = '$($script:files.Count) video(s) selected. $added newly added.'
        'Samenvoegen ingeschakeld: oudste video eerst.' = 'Combine enabled: oldest video first.'
        'Selecteer video''s' = 'Select videos'
        'Videobestanden|*.mp4;*.mov;*.avi;*.mkv;*.wmv;*.webm;*.m4v;*.3gp|Alle bestanden|*.*' = 'Video files|*.mp4;*.mov;*.avi;*.mkv;*.wmv;*.webm;*.m4v;*.3gp|All files|*.*'
        'Selectie gewist.' = 'Selection cleared.'
        'Kies de map waarin de omgezette video''s worden opgeslagen' = 'Choose the folder where converted videos will be saved'
        'FFmpeg kon niet worden gestart.' = 'FFmpeg could not be started.'
        'Video voorbereiden $segmentIndex van $($Sources.Count): $([IO.Path]::GetFileName($source))' = 'Preparing video $segmentIndex of $($Sources.Count): $([IO.Path]::GetFileName($source))'
        'Omzetten van ''$([IO.Path]::GetFileName($source))'' is mislukt.' = 'Conversion failed for ''$([IO.Path]::GetFileName($source))''.'
        'Het samenvoegen van de videodelen is mislukt.' = 'Combining the video segments failed.'
        'Alle video''s samenvoegen tot één filmpje...' = 'Combining all videos into one movie...'
        'Samengevoegd bestand: $finalOutput`r`n' = 'Combined file: $finalOutput`r`n'
        'Gebruikte volgorde:`r`n' = 'Order used:`r`n'
        ' - $([IO.Path]::GetFileName($source))`r`n' = ' - $([IO.Path]::GetFileName($source))`r`n'
        'Voeg eerst één of meer video''s toe.' = 'Add one or more videos first.'
        'Geen video''s geselecteerd' = 'No videos selected'
        'De meegeleverde FFmpeg-bestanden ontbreken. Voer de installatie opnieuw uit of herstel de applicatie.' = 'The bundled FFmpeg files are missing. Reinstall or repair the application.'
        'FFmpeg ontbreekt' = 'FFmpeg missing'
        'Kies eerst een opslagmap.' = 'Choose an output folder first.'
        'Opslagmap ontbreekt' = 'Output folder missing'
        'De uitvoermap kan niet worden aangemaakt:`r`n$destination`r`n`r`n$($_.Exception.Message)' = 'The output folder could not be created:`r`n$destination`r`n`r`n$($_.Exception.Message)'
        'Uitvoermap niet beschikbaar' = 'Output folder unavailable'
        'Er kan niet naar deze map worden geschreven:`r`n$destination`r`n`r`nKies een andere map of controleer de toegangsrechten.' = 'Cannot write to this folder:`r`n$destination`r`n`r`nChoose another folder or check your permissions.'
        'Geen schrijfrechten' = 'No write permission'
        'Geen van de geselecteerde videobestanden bestaat nog. Voeg de video''s opnieuw toe.' = 'None of the selected video files can be found. Add the videos again.'
        'Bronbestanden ontbreken' = 'Source files missing'
        'FOUT bij samenvoegen: $($_.Exception.Message)`r`n' = 'ERROR while combining: $($_.Exception.Message)`r`n'
        'Bezig met $index van $($script:files.Count): $([System.IO.Path]::GetFileName($source))' = 'Processing $index of $($script:files.Count): $([System.IO.Path]::GetFileName($source))'
        'FOUT: $([System.IO.Path]::GetFileName($source)) - $($_.Exception.Message)`r`n' = 'ERROR: $([System.IO.Path]::GetFileName($source)) - $($_.Exception.Message)`r`n'
        'OK: $([System.IO.Path]::GetFileName($target))`r`n' = 'OK: $([System.IO.Path]::GetFileName($target))`r`n'
        'Origineel behouden: $([IO.Path]::GetFileName($source))`r`n' = 'Original kept: $([IO.Path]::GetFileName($source))`r`n'
        'FOUT: resultaat kon niet definitief worden opgeslagen; origineel behouden: $($_.Exception.Message)`r`n' = 'ERROR: could not save the final result; original kept: $($_.Exception.Message)`r`n'
        'FOUT: $([IO.Path]::GetFileName($source)) - origineel behouden`r`n' = 'ERROR: $([IO.Path]::GetFileName($source)) - original kept`r`n'
        'Geannuleerd. Gelukt: $success | Mislukt: $failed' = 'Cancelled. Successful: $success | Failed: $failed'
        'De verwerking is gestopt. Voltooide resultaten zijn bewaard; tijdelijke bestanden zijn opgeruimd. Originelen zijn behouden.' = 'Processing stopped. Completed results have been kept; temporary files were cleaned up. Original files are kept.'
        'Verwerking gestopt' = 'Processing stopped'
        'Klaar. Gelukt: $success | Mislukt: $failed' = 'Done. Successful: $success | Failed: $failed'
        'Verwerking afgerond.`r`nGelukt: $success`r`nMislukt: $failed`r`n`r`nAlle originele videobestanden zijn behouden.' = 'Processing complete.`r`nSuccessful: $success`r`nFailed: $failed`r`n`r`nAll original video files have been kept.'
        'Klaar' = 'Done'
        'De gekozen uitvoermap bestaat niet. Kies eerst een geldige map.' = 'The selected output folder does not exist. Choose a valid folder first.'
        'Uitvoermap ontbreekt' = 'Output folder missing'
        'Er staan nog geen MP4-video''s in:`r`n$copySourceFolder' = 'There are no MP4 videos in:`r`n$copySourceFolder'
        'Geen video''s gevonden' = 'No videos found'
        'De aangesloten apparaten konden niet worden gecontroleerd: $($_.Exception.Message)' = 'Connected devices could not be checked: $($_.Exception.Message)'
        'USB-detectie' = 'USB detection'
        'Geen aangesloten station gevonden met een map VIDEO in de hoofdmap.`r`n`r`nSluit de kristallen bol aan en controleer of de map VIDEO direct op de schijf staat.' = 'No connected drive with a VIDEO folder in its root was found.`r`n`r`nConnect your Crystal Ball and make sure the VIDEO folder is directly on the drive.'
        'Kristallen bol niet gevonden' = 'Crystal Ball not found'
        'Ik heb dit apparaat gevonden:`r`n`r`n$($selected.Label)`r`n`r`nKopiëren naar $($selected.VideoFolder)?' = 'This device was found:`r`n`r`n$($selected.Label)`r`n`r`nCopy to $($selected.VideoFolder)?'
        'Apparaat gevonden' = 'Device found'
        'Kies de kristallen bol' = 'Select your Crystal Ball'
        'Er zijn meerdere stations met een map VIDEO gevonden. Kies het juiste apparaat:' = 'Multiple drives with a VIDEO folder were found. Select the correct device:'
        'Doorgaan' = 'Continue'
        'Annuleren' = 'Cancel'
        'Alle video''s staan al op de kristallen bol. Er is niets gekopieerd.' = 'All videos are already on the Crystal Ball. Nothing was copied.'
        'Alles is al aanwezig' = 'Everything is already there'
        'De VIDEO-map is niet meer bereikbaar. Controleer de USB-verbinding en probeer opnieuw.' = 'The VIDEO folder is no longer accessible. Check the USB connection and try again.'
        'Apparaat niet beschikbaar' = 'Device unavailable'
        'Waarschijnlijk onvoldoende vrije ruimte op de kristallen bol.`r`nNodig: $([math]::Round($requiredBytes / 1MB, 1)) MB`r`nVrij: $([math]::Round($freeBytes / 1MB, 1)) MB`r`n`r`nMaak ruimte vrij of kies minder video''s.' = 'Probably not enough free space on the Crystal Ball.`r`nRequired: $([math]::Round($requiredBytes / 1MB, 1)) MB`r`nAvailable: $([math]::Round($freeBytes / 1MB, 1)) MB`r`n`r`nFree up space or select fewer videos.'
        'Onvoldoende opslagruimte' = 'Not enough storage space'
        '$($toCopy.Count) nieuwe video(''s) worden gekopieerd naar:`r`n$($selected.VideoFolder)`r`n`r`nBestaande bestanden blijven staan. Doorgaan?' = '$($toCopy.Count) new video(s) will be copied to:`r`n$($selected.VideoFolder)`r`n`r`nExisting files will be kept. Continue?'
        'Kopiëren bevestigen' = 'Confirm copy'
        'Kopiëren naar $($selected.VideoFolder)`r`n' = 'Copying to $($selected.VideoFolder)`r`n'
        'Kopiëren $i van $($toCopy.Count): $($file.Name)' = 'Copying $i of $($toCopy.Count): $($file.Name)'
        'De VIDEO-map is niet meer bereikbaar. Is de kristallen bol losgekoppeld?' = 'The VIDEO folder is no longer accessible. Has the Crystal Ball been disconnected?'
        'Er bestaat inmiddels al een bestand met deze naam. Het bestaande bestand is niet overschreven.' = 'A file with this name already exists. The existing file was not overwritten.'
        'Gekopieerd en gecontroleerd: $($file.Name)`r`n' = 'Copied and verified: $($file.Name)`r`n'
        'Bestandsgrootte wijkt af na kopiëren; het onvolledige bestand wordt verwijderd.' = 'File size differs after copying; the incomplete file will be deleted.'
        'FOUT bij $($file.Name): $($_.Exception.Message)`r`n' = 'ERROR for $($file.Name): $($_.Exception.Message)`r`n'
        'Apparaat niet meer bereikbaar; overige kopieeracties worden gestopt.`r`n' = 'Device is no longer accessible; remaining copy operations will be stopped.`r`n'
        'Kopiëren klaar. Gelukt: $copied | Mislukt: $copyFailed' = 'Copy complete. Successful: $copied | Failed: $copyFailed'
        'Kopiëren afgerond.`r`nGelukt: $copied`r`nMislukt: $copyFailed`r`n`r`nBestaande video''s zijn niet overschreven.' = 'Copy complete.`r`nSuccessful: $copied`r`nFailed: $copyFailed`r`n`r`nExisting videos were not overwritten.'
        'Controleren op updates...' = 'Checking for updates...'
        'Je gebruikt de nieuwste versie ($AppVersion).' = 'You are using the latest version ($AppVersion).'
        'Je gebruikt al de nieuwste versie ($AppVersion).' = 'You are already using the latest version ($AppVersion).'
        'Geen update beschikbaar' = 'No update available'
        'De nieuwste GitHub-release bevat geen installerbestand.' = 'The latest GitHub release does not contain an installer file.'
        'Versie $latestVersion is beschikbaar. Je huidige versie is $AppVersion. Wilt u de update downloaden en installeren? De app wordt hiervoor afgesloten.' = 'Version $latestVersion is available. Your current version is $AppVersion. Do you want to download and install the update? The app will close.'
        'Update beschikbaar' = 'Update available'
        'Update downloaden...' = 'Downloading update...'
        'De installerdownload lijkt onvolledig.' = 'The installer download appears to be incomplete.'
        'Updatecontrole mislukt.' = 'Update check failed.'
        'Updatecontrole mislukt: ' = 'Update check failed: '
        '. Download eventueel handmatig via GitHub Releases.' = '. You can also download it manually from GitHub Releases.'
        'Update mislukt' = 'Update failed'
        'Er is nog een conversie bezig. Wil je die stoppen en de app afsluiten? Voltooide video''s blijven bewaard.' = 'A conversion is still running. Do you want to stop it and close the app? Completed videos are kept.'
        'Conversie bezig' = 'Conversion in progress'
    }
}
function T([string]$Text) {
    if ($script:Language -eq "en" -and $script:Translations.en.ContainsKey($Text)) {
        return $ExecutionContext.InvokeCommand.ExpandString($script:Translations.en[$Text])
    }
    return $ExecutionContext.InvokeCommand.ExpandString($Text)
}
# Vereist: FFmpeg geïnstalleerd via winget (Gyan.FFmpeg.Shared)

# Verberg het PowerShell-consolevenster; de Windows Forms-app blijft zichtbaar.
# Dit werkt ook wanneer het script via een gewone PowerShell-snelkoppeling wordt gestart.
Add-Type -Namespace KristallenBol -Name ConsoleWindow -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("kernel32.dll")]
public static extern System.IntPtr GetConsoleWindow();

[System.Runtime.InteropServices.DllImport("user32.dll")]
public static extern bool ShowWindow(System.IntPtr hWnd, int nCmdShow);

[System.Runtime.InteropServices.DllImport("kernel32.dll")]
public static extern bool FreeConsole();
'@
$consoleWindow = [KristallenBol.ConsoleWindow]::GetConsoleWindow()
if ($consoleWindow -ne [System.IntPtr]::Zero) {
    [void][KristallenBol.ConsoleWindow]::ShowWindow($consoleWindow, 0)
}
# Koppel het proces los van de console-host; sluiten van een terminalvenster kan de app niet meer beëindigen.
[void][KristallenBol.ConsoleWindow]::FreeConsole()

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
[System.Windows.Forms.Application]::EnableVisualStyles()

$form = New-Object System.Windows.Forms.Form
$form.Text = "Crystal Ball Video Converter v$AppVersion"
# Programma staat onder Program Files; gebruikersdata en uitvoer staan in schrijfbare mappen.
$InstallFolder = if ($PSScriptRoot) { $PSScriptRoot } else { Split-Path -Parent $PSCommandPath }
$BaseFolder = Join-Path $env:LOCALAPPDATA "CrystalBallVideoConverter"
$TempFolder = Join-Path $BaseFolder "Temp"
$OutputFolder = Join-Path ([Environment]::GetFolderPath([Environment+SpecialFolder]::MyVideos)) "CrystalBallVideoConverter"
$BundledFfmpeg = Join-Path $InstallFolder "ffmpeg\bin\ffmpeg.exe"
$BundledFfprobe = Join-Path $InstallFolder "ffmpeg\bin\ffprobe.exe"

try {
    foreach ($folder in @($BaseFolder, $TempFolder, $OutputFolder)) {
        if (-not (Test-Path -LiteralPath $folder -PathType Container)) {
            New-Item -ItemType Directory -Path $folder -Force -ErrorAction Stop | Out-Null
        }
    }
} catch {
    [System.Windows.Forms.MessageBox]::Show(
        (T 'De gebruikersmappen konden niet worden aangemaakt:`r`n$BaseFolder`r`n$OutputFolder`r`n`r`nControleer de toegangsrechten.`r`nDetails: $($_.Exception.Message)'),
        (T 'Kan mappen niet initialiseren'), "OK", "Error"
    ) | Out-Null
    return
}
 
# Ruim tijdelijke resten van eerdere afgebroken sessies op (ouder dan 48 uur).
try {
    Get-ChildItem -LiteralPath $TempFolder -File -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -lt (Get-Date).AddHours(-48) } |
        Remove-Item -Force -ErrorAction SilentlyContinue
    Get-ChildItem -LiteralPath $TempFolder -Directory -ErrorAction SilentlyContinue |
        Where-Object { $_.LastWriteTime -lt (Get-Date).AddHours(-48) } |
        Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
} catch { }

# Gebruik het officiële Crystal Ball-icoon in titelbalk en taakbalk.
$appIconPath = Join-Path $InstallFolder "CrystalBall.ico"
if (Test-Path -LiteralPath $appIconPath) { try { $form.Icon = New-Object System.Drawing.Icon($appIconPath) } catch { } }
$form.AutoScaleMode = [System.Windows.Forms.AutoScaleMode]::Dpi
$form.AutoScaleDimensions = New-Object System.Drawing.SizeF(96, 96)
$form.Size = New-Object System.Drawing.Size(900, 850)
$form.StartPosition = "CenterScreen"
$form.MinimumSize = New-Object System.Drawing.Size(820, 780)

$font = New-Object System.Drawing.Font("Segoe UI", 9)
$form.Font = $font

# Language selector
$languageLabel = New-Object System.Windows.Forms.Label
$languageLabel.Text = "Taal / Language"
$languageLabel.Location = New-Object System.Drawing.Point(730, 15)
$languageLabel.Size = New-Object System.Drawing.Size(120, 20)
$form.Controls.Add($languageLabel)
$languageCombo = New-Object System.Windows.Forms.ComboBox
$languageCombo.DropDownStyle = "DropDownList"
$languageCombo.Location = New-Object System.Drawing.Point(730, 37)
$languageCombo.Size = New-Object System.Drawing.Size(120, 25)
[void]$languageCombo.Items.Add("Nederlands")
[void]$languageCombo.Items.Add("English")
$languageCombo.SelectedIndex = 0
$form.Controls.Add($languageCombo)


$title = New-Object System.Windows.Forms.Label
$title.Text = (T 'Video''s klaarmaken voor je Crystal Ball')
$title.Font = New-Object System.Drawing.Font("Segoe UI", 14, [System.Drawing.FontStyle]::Bold)
$title.Location = New-Object System.Drawing.Point(20, 15)
$title.Size = New-Object System.Drawing.Size(700, 32)
$form.Controls.Add($title)

$intro = New-Object System.Windows.Forms.Label
$intro.Text = (T 'Voeg één of meer video''s toe. De app maakt compatibele MP4-video''s van 480 × 480 pixels. Je originelen blijven altijd behouden.')
$intro.Location = New-Object System.Drawing.Point(22, 52)
$intro.Size = New-Object System.Drawing.Size(700, 42)
$form.Controls.Add($intro)

$listLabel = New-Object System.Windows.Forms.Label
$listLabel.Text = (T 'Geselecteerde video''s:')
$listLabel.Location = New-Object System.Drawing.Point(22, 105)
$listLabel.Size = New-Object System.Drawing.Size(250, 22)
$form.Controls.Add($listLabel)

$list = New-Object System.Windows.Forms.ListBox
$list.Location = New-Object System.Drawing.Point(22, 130)
$list.Size = New-Object System.Drawing.Size(690, 115)
$list.HorizontalScrollbar = $true
$list.AllowDrop = $true
$form.Controls.Add($list)

$dropHint = New-Object System.Windows.Forms.Label
$dropHint.Text = (T 'Tip: sleep video''s vanuit Verkenner hierheen om ze toe te voegen.')
$dropHint.Location = New-Object System.Drawing.Point(22, 247)
$dropHint.Size = New-Object System.Drawing.Size(690, 18)
$dropHint.ForeColor = [System.Drawing.Color]::DimGray
$form.Controls.Add($dropHint)

$addButton = New-Object System.Windows.Forms.Button
$addButton.Text = (T 'Video''s toevoegen...')
$addButton.Location = New-Object System.Drawing.Point(730, 130)
$addButton.Size = New-Object System.Drawing.Size(110, 34)
$form.Controls.Add($addButton)

$removeButton = New-Object System.Windows.Forms.Button
$removeButton.Text = (T 'Selectie wissen')
$removeButton.Location = New-Object System.Drawing.Point(730, 172)
$removeButton.Size = New-Object System.Drawing.Size(110, 34)
$form.Controls.Add($removeButton)

$outLabel = New-Object System.Windows.Forms.Label
$outLabel.Text = (T 'Eindresultaten opslaan in:')
$outLabel.Location = New-Object System.Drawing.Point(22, 270)
$outLabel.Size = New-Object System.Drawing.Size(260, 22)
$form.Controls.Add($outLabel)

$outBox = New-Object System.Windows.Forms.TextBox
$outBox.Location = New-Object System.Drawing.Point(22, 295)
$outBox.Size = New-Object System.Drawing.Size(690, 25)
$outBox.Text = $OutputFolder
$form.Controls.Add($outBox)

$outButton = New-Object System.Windows.Forms.Button
$outButton.Text = (T 'Bladeren...')
$outButton.Location = New-Object System.Drawing.Point(730, 291)
$outButton.Size = New-Object System.Drawing.Size(120, 32)
$form.Controls.Add($outButton)

$modeLabel = New-Object System.Windows.Forms.Label
$modeLabel.Text = (T 'Hoe moet het beeld passend worden gemaakt?')
$modeLabel.Location = New-Object System.Drawing.Point(22, 335)
$modeLabel.Size = New-Object System.Drawing.Size(500, 22)
$form.Controls.Add($modeLabel)

$fitRadio = New-Object System.Windows.Forms.RadioButton
$fitRadio.Text = (T 'Alles behouden (eventueel zwarte randen)')
$fitRadio.Location = New-Object System.Drawing.Point(25, 360)
$fitRadio.Size = New-Object System.Drawing.Size(330, 24)
$fitRadio.Checked = $true
$form.Controls.Add($fitRadio)

$cropRadio = New-Object System.Windows.Forms.RadioButton
$cropRadio.Text = (T 'Beeld vullen (randen van video kunnen wegvallen)')
$cropRadio.Location = New-Object System.Drawing.Point(25, 386)
$cropRadio.Size = New-Object System.Drawing.Size(500, 24)
$form.Controls.Add($cropRadio)

$combineCheck = New-Object System.Windows.Forms.CheckBox
$combineCheck.Text = (T 'Geselecteerde video''s samenvoegen tot één filmpje')
$combineCheck.Location = New-Object System.Drawing.Point(22, 415)
$combineCheck.Size = New-Object System.Drawing.Size(500, 24)
$form.Controls.Add($combineCheck)

$orderHint = New-Object System.Windows.Forms.Label
$orderHint.Text = (T 'Standaard: oudste eerst op basis van datum gewijzigd. Pas volgorde zelf aan met Omhoog/Omlaag.')
$orderHint.Location = New-Object System.Drawing.Point(22, 438)
$orderHint.Size = New-Object System.Drawing.Size(700, 18)
$orderHint.ForeColor = [System.Drawing.Color]::DimGray
$form.Controls.Add($orderHint)

$upButton = New-Object System.Windows.Forms.Button
$upButton.Text = (T 'Omhoog')
$upButton.Location = New-Object System.Drawing.Point(730, 210)
$upButton.Size = New-Object System.Drawing.Size(110, 28)
$form.Controls.Add($upButton)

$downButton = New-Object System.Windows.Forms.Button
$downButton.Text = (T 'Omlaag')
$downButton.Location = New-Object System.Drawing.Point(730, 244)
$downButton.Size = New-Object System.Drawing.Size(110, 28)
$form.Controls.Add($downButton)

$startButton = New-Object System.Windows.Forms.Button
$startButton.Text = (T 'Start conversie')
$startButton.Font = New-Object System.Drawing.Font("Segoe UI", 10, [System.Drawing.FontStyle]::Bold)
$startButton.Location = New-Object System.Drawing.Point(22, 490)
$startButton.Size = New-Object System.Drawing.Size(170, 40)
$startButton.BackColor = [System.Drawing.Color]::FromArgb(220, 240, 220)
$form.Controls.Add($startButton)

$copyButton = New-Object System.Windows.Forms.Button
$copyButton.Text = (T 'Kopieer naar Crystal Ball')
$copyButton.Font = New-Object System.Drawing.Font("Segoe UI", 9, [System.Drawing.FontStyle]::Bold)
$copyButton.Location = New-Object System.Drawing.Point(205, 490)
$copyButton.Size = New-Object System.Drawing.Size(230, 40)
$copyButton.BackColor = [System.Drawing.Color]::FromArgb(220, 232, 250)
$form.Controls.Add($copyButton)

$updateButton = New-Object System.Windows.Forms.Button
$updateButton.Text = (T 'Controleren op updates')
$updateButton.Location = New-Object System.Drawing.Point(590, 490)
$updateButton.Size = New-Object System.Drawing.Size(240, 40)
$form.Controls.Add($updateButton)

$stopButton = New-Object System.Windows.Forms.Button
$stopButton.Text = (T 'Stoppen')
$stopButton.Font = New-Object System.Drawing.Font("Segoe UI", 9, [System.Drawing.FontStyle]::Bold)
$stopButton.Location = New-Object System.Drawing.Point(455, 490)
$stopButton.Size = New-Object System.Drawing.Size(120, 40)
$stopButton.BackColor = [System.Drawing.Color]::FromArgb(250, 225, 225)
$stopButton.Enabled = $false
$form.Controls.Add($stopButton)
$script:cancelRequested = $false
$script:currentProcess = $null
$script:closeAfterStop = $false
# Sluiten tijdens een conversie: eerst FFmpeg stoppen en opruimen, daarna pas het venster sluiten.
$form.Add_FormClosing({
    param($formSender, $closeArgs)
    if (-not $script:currentProcess) { return }
    $forced = $closeArgs.CloseReason -eq [System.Windows.Forms.CloseReason]::WindowsShutDown -or
        $closeArgs.CloseReason -eq [System.Windows.Forms.CloseReason]::TaskManagerClosing
    if (-not $forced) {
        $closeArgs.Cancel = $true
        if ($script:closeAfterStop) { return }
        $answer = [System.Windows.Forms.MessageBox]::Show((T 'Er is nog een conversie bezig. Wil je die stoppen en de app afsluiten? Voltooide video''s blijven bewaard.'), (T 'Conversie bezig'), [System.Windows.Forms.MessageBoxButtons]::YesNo, [System.Windows.Forms.MessageBoxIcon]::Question, [System.Windows.Forms.MessageBoxDefaultButton]::Button2)
        if ($answer -ne [System.Windows.Forms.DialogResult]::Yes) { return }
        $script:closeAfterStop = $true
    }
    $script:cancelRequested = $true
    try { if (-not $script:currentProcess.HasExited) { $script:currentProcess.Kill() } } catch { }
})
$stopButton.Add_Click({
    if ($script:currentProcess -and -not $script:currentProcess.HasExited) {
        $script:cancelRequested = $true
        $status.Text = (T 'Stoppen aangevraagd... huidige bewerking wordt veilig afgebroken.')
        try { $script:currentProcess.Kill() } catch { }
    } else {
        $script:cancelRequested = $true
    }
    $stopButton.Enabled = $false
})

$progress = New-Object System.Windows.Forms.ProgressBar
$progress.Location = New-Object System.Drawing.Point(22, 535)
$progress.Size = New-Object System.Drawing.Size(808, 22)
$progress.Minimum = 0
$progress.Value = 0
$form.Controls.Add($progress)

$status = New-Object System.Windows.Forms.Label
$status.Text = (T 'Klaar om video''s toe te voegen.')
$status.Location = New-Object System.Drawing.Point(22, 565)
$status.Size = New-Object System.Drawing.Size(800, 22)
$form.Controls.Add($status)

$log = New-Object System.Windows.Forms.TextBox
$log.Location = New-Object System.Drawing.Point(22, 590)
$log.Size = New-Object System.Drawing.Size(808, 150)
$log.Multiline = $true
$log.ReadOnly = $true
$log.ScrollBars = "Vertical"
$form.Controls.Add($log)


function Set-UiLanguage {
    $form.Text = (T 'Crystal Ball Video Converter v$AppVersion')
    $title.Text = (T 'Video''s klaarmaken voor je Crystal Ball')
    $intro.Text = (T 'Voeg één of meer video''s toe. De app maakt compatibele MP4-video''s van 480 × 480 pixels. Je originelen blijven altijd behouden.')
    $listLabel.Text = (T 'Geselecteerde video''s:')
    $dropHint.Text = (T 'Tip: sleep video''s vanuit Verkenner hierheen om ze toe te voegen.')
    $addButton.Text = (T 'Video''s toevoegen...')
    $removeButton.Text = (T 'Selectie wissen')
    $outLabel.Text = (T 'Eindresultaten opslaan in:')
    $outButton.Text = (T 'Bladeren...')
    $modeLabel.Text = (T 'Hoe moet het beeld passend worden gemaakt?')
    $fitRadio.Text = (T 'Alles behouden (eventueel zwarte randen)')
    $cropRadio.Text = (T 'Beeld vullen (randen van video kunnen wegvallen)')
    $combineCheck.Text = (T 'Geselecteerde video''s samenvoegen tot één filmpje')
    $orderHint.Text = (T 'Standaard: oudste eerst op basis van datum gewijzigd. Pas volgorde zelf aan met Omhoog/Omlaag.')
    $upButton.Text = (T 'Omhoog')
    $downButton.Text = (T 'Omlaag')
    $startButton.Text = (T 'Start conversie')
    $copyButton.Text = (T 'Kopieer naar Crystal Ball')
    $updateButton.Text = (T 'Controleren op updates')
    $stopButton.Text = (T 'Stoppen')
    if ($script:Language -eq "en") {
        $languageLabel.Text = "Language"
        $languageCombo.SelectedIndex = 1
    } else {
        $languageLabel.Text = "Taal"
        $languageCombo.SelectedIndex = 0
    }
}
$languageCombo.Add_SelectedIndexChanged({
    if ($languageCombo.SelectedIndex -eq 1) { $script:Language = "en" } else { $script:Language = "nl" }
    Set-UiLanguage
})
Set-UiLanguage

$script:files = New-Object System.Collections.ArrayList
$script:manualOrder = $false

function Test-FolderWritable([string]$Path) {
    try {
        if (-not (Test-Path -LiteralPath $Path -PathType Container)) {
            New-Item -ItemType Directory -Path $Path -Force -ErrorAction Stop | Out-Null
        }
        $probe = Join-Path $Path (".boltest_" + [guid]::NewGuid().ToString("N") + ".tmp")
        [System.IO.File]::WriteAllText($probe, "test")
        Remove-Item -LiteralPath $probe -Force -ErrorAction Stop
        return $true
    } catch {
        return $false
    }
}

function Get-FreeBytes([string]$Path) {
    try {
        $root = [System.IO.Path]::GetPathRoot([System.IO.Path]::GetFullPath($Path))
        $drive = [System.IO.DriveInfo]::new($root)
        return [int64]$drive.AvailableFreeSpace
    } catch {
        return [int64]-1
    }
}

function Add-VideoFiles([string[]]$Paths) {
    $added = 0
    foreach ($f in $Paths) {
        if ((Test-Path -LiteralPath $f -PathType Leaf) -and
            ([System.IO.Path]::GetExtension($f) -match '^\.(mp4|mov|avi|mkv|wmv|webm|m4v|3gp)$')) {
            $normalized = [System.IO.Path]::GetFullPath($f)
            $alreadyAdded = $false
            foreach ($existing in $script:files) {
                if ([string]::Equals([System.IO.Path]::GetFullPath($existing), $normalized, [System.StringComparison]::OrdinalIgnoreCase)) {
                    $alreadyAdded = $true
                    break
                }
            }
            if ($alreadyAdded) { continue }
            [void]$script:files.Add($normalized)
            [void]$list.Items.Add($normalized)
            $added++
        }
    }
    $status.Text = (T '$($script:files.Count) video(''s) geselecteerd. $added nieuw toegevoegd.')
}

function Set-DefaultVideoOrder {
    if ($script:manualOrder -or $script:files.Count -lt 2) { return }
    $ordered = @($script:files | Sort-Object { (Get-Item -LiteralPath $_).LastWriteTime })
    $script:files.Clear()
    $list.Items.Clear()
    foreach ($item in $ordered) {
        [void]$script:files.Add($item)
        [void]$list.Items.Add($item)
    }
}
$combineCheck.Add_CheckedChanged({
    if ($combineCheck.Checked) {
        $script:manualOrder = $false
        Set-DefaultVideoOrder
        $status.Text = (T 'Samenvoegen ingeschakeld: oudste video eerst.')
    }
})
$upButton.Add_Click({
    $i = $list.SelectedIndex
    if ($i -gt 0) {
        $item = $script:files[$i]
        $script:files.RemoveAt($i)
        $script:files.Insert($i - 1, $item)
        $list.Items.RemoveAt($i)
        $list.Items.Insert($i - 1, $item)
        $list.SelectedIndex = $i - 1
        $script:manualOrder = $true
    }
})
$downButton.Add_Click({
    $i = $list.SelectedIndex
    if ($i -ge 0 -and $i -lt ($script:files.Count - 1)) {
        $item = $script:files[$i]
        $script:files.RemoveAt($i)
        $script:files.Insert($i + 1, $item)
        $list.Items.RemoveAt($i)
        $list.Items.Insert($i + 1, $item)
        $list.SelectedIndex = $i + 1
        $script:manualOrder = $true
    }
})

$addButton.Add_Click({
    $dialog = New-Object System.Windows.Forms.OpenFileDialog
    $dialog.Title = (T 'Selecteer video''s')
    $dialog.Filter = (T 'Videobestanden|*.mp4;*.mov;*.avi;*.mkv;*.wmv;*.webm;*.m4v;*.3gp|Alle bestanden|*.*')
    $dialog.Multiselect = $true
    $preferredSourceFolder = [Environment]::GetFolderPath([Environment+SpecialFolder]::MyVideos)
    if (-not (Test-Path -LiteralPath $preferredSourceFolder -PathType Container)) {
        $preferredSourceFolder = [Environment]::GetFolderPath([Environment+SpecialFolder]::DesktopDirectory)
    }
    if (Test-Path -LiteralPath $preferredSourceFolder -PathType Container) {
        $dialog.InitialDirectory = $preferredSourceFolder
    }
    if ($dialog.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
        Add-VideoFiles -Paths $dialog.FileNames
    }
})

$list.Add_DragEnter({
    if ($_.Data.GetDataPresent([System.Windows.Forms.DataFormats]::FileDrop)) {
        $_.Effect = [System.Windows.Forms.DragDropEffects]::Copy
    } else {
        $_.Effect = [System.Windows.Forms.DragDropEffects]::None
    }
})
$list.Add_DragDrop({
    $dropped = $_.Data.GetData([System.Windows.Forms.DataFormats]::FileDrop)
    Add-VideoFiles -Paths $dropped
})
$form.Add_DragEnter({
    if ($_.Data.GetDataPresent([System.Windows.Forms.DataFormats]::FileDrop)) {
        $_.Effect = [System.Windows.Forms.DragDropEffects]::Copy
    } else {
        $_.Effect = [System.Windows.Forms.DragDropEffects]::None
    }
})
$form.Add_DragDrop({
    $dropped = $_.Data.GetData([System.Windows.Forms.DataFormats]::FileDrop)
    Add-VideoFiles -Paths $dropped
})

$removeButton.Add_Click({
    $script:files.Clear()
    $list.Items.Clear()
    $status.Text = (T 'Selectie gewist.')
})

$outButton.Add_Click({
    $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
    $dialog.Description = (T 'Kies de map waarin de omgezette video''s worden opgeslagen')
    $currentOutput = $outBox.Text.Trim()
    if (Test-Path -LiteralPath $currentOutput -PathType Container) {
        $dialog.SelectedPath = $currentOutput
    } elseif (Test-Path -LiteralPath $OutputFolder -PathType Container) {
        $dialog.SelectedPath = $OutputFolder
    }
    if ($dialog.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
        $outBox.Text = $dialog.SelectedPath
    }
})

function New-UniqueVideoPath {
    param(
        [Parameter(Mandatory=$true)][string]$Folder,
        [Parameter(Mandatory=$true)][string]$BaseName
    )
    $safeBase = [regex]::Replace($BaseName, '[^\p{L}\p{Nd}_-]+', '_').Trim('_')
    if ([string]::IsNullOrWhiteSpace($safeBase)) { $safeBase = "Video" }
    $stamp = Get-Date -Format "yyyyMMdd_HHmmss"
    do {
        $unique = [guid]::NewGuid().ToString("N").Substring(0,8).ToUpperInvariant()
        $candidate = Join-Path $Folder ("{0}_{1}_{2}.mp4" -f $safeBase, $stamp, $unique)
    } while (Test-Path -LiteralPath $candidate)
    return $candidate
}

function Invoke-FfmpegProcess {
    param([Parameter(Mandatory=$true)][string]$Executable, [Parameter(Mandatory=$true)][string[]]$Arguments)
    if ($script:cancelRequested) { throw "CONVERSION_CANCELLED" }
    $psi = New-Object System.Diagnostics.ProcessStartInfo
    $psi.FileName = $Executable
    $psi.UseShellExecute = $false
    $psi.CreateNoWindow = $true
    $psi.Arguments = (($Arguments | ForEach-Object {
        $v = [string]$_
        if ($v -match '[\s"]') { '"' + $v.Replace('"','\"') + '"' } else { $v }
    }) -join ' ')
    $proc = New-Object System.Diagnostics.Process
    $proc.StartInfo = $psi
    if (-not $proc.Start()) { throw (T 'FFmpeg kon niet worden gestart.') }
    $script:currentProcess = $proc
    try {
        while (-not $proc.WaitForExit(150)) {
            [System.Windows.Forms.Application]::DoEvents()
            if ($script:cancelRequested -and -not $proc.HasExited) {
                try { $proc.Kill() } catch { }
            }
        }
        $proc.WaitForExit()
        if ($script:cancelRequested) { throw "CONVERSION_CANCELLED" }
        return $proc.ExitCode
    } finally {
        $script:currentProcess = $null
        $proc.Dispose()
    }
}

function Invoke-CombinedVideoConversion {
    param([string[]]$Sources, [string]$Destination, [string]$FfmpegPath)

    $segments = New-Object System.Collections.ArrayList
    $workFolder = Join-Path $TempFolder ([guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $workFolder -Force | Out-Null
    $concatFile = Join-Path $workFolder (".bolconcat_" + [guid]::NewGuid().ToString("N") + ".txt")
    $tempOutput = $null
    try {
        $segmentIndex = 0
        foreach ($source in $Sources) {
            $segmentIndex++
            $segment = Join-Path $workFolder ("segment_" + [guid]::NewGuid().ToString("N") + ".mp4")
            $status.Text = (T 'Video voorbereiden $segmentIndex van $($Sources.Count): $([IO.Path]::GetFileName($source))')
            $form.Refresh()
            if ($fitRadio.Checked) {
                $vf = "scale=480:480:force_original_aspect_ratio=decrease,pad=480:480:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30"
            } else {
                $vf = "scale=480:480:force_original_aspect_ratio=increase,crop=480:480,setsar=1,fps=30"
            }

            $hasAudio = $false
            $ffprobePath = if (Test-Path -LiteralPath $BundledFfprobe -PathType Leaf) { $BundledFfprobe } else { (Get-Command ffprobe -ErrorAction SilentlyContinue).Source }
            if ($ffprobePath) {
                $audioInfo = & $ffprobePath -v error -select_streams a:0 -show_entries stream=index -of csv=p=0 $source 2>$null
                $hasAudio = -not [string]::IsNullOrWhiteSpace(($audioInfo | Out-String).Trim())
            }

            if ($hasAudio) {
                $segmentArgs = @("-hide_banner","-loglevel","error","-y","-i",$source,"-vf",$vf,"-map","0:v:0","-map","0:a:0","-c:v","libx264","-profile:v","baseline","-level","3.0","-pix_fmt","yuv420p","-b:v","1200k","-r","30","-c:a","aac","-b:a","128k","-ar","44100","-ac","2","-movflags","+faststart",$segment)
            } else {
                $segmentArgs = @("-hide_banner","-loglevel","error","-y","-i",$source,"-f","lavfi","-i","anullsrc=channel_layout=stereo:sample_rate=44100","-vf",$vf,"-map","0:v:0","-map","1:a:0","-c:v","libx264","-profile:v","baseline","-level","3.0","-pix_fmt","yuv420p","-b:v","1200k","-r","30","-c:a","aac","-b:a","128k","-shortest","-movflags","+faststart",$segment)
            }

            $segmentExitCode = Invoke-FfmpegProcess -Executable $FfmpegPath -Arguments $segmentArgs
            if ($segmentExitCode -ne 0 -or -not (Test-Path -LiteralPath $segment) -or (Get-Item -LiteralPath $segment).Length -le 0) {
                throw (T 'Omzetten van ''$([IO.Path]::GetFileName($source))'' is mislukt.')
            }
            [void]$segments.Add($segment)
            $progress.Value = [Math]::Min($segmentIndex, $progress.Maximum)
        }

        $concatLines = foreach ($segmentPath in $segments) {
            $escaped = $segmentPath.Replace('\','/').Replace("'","'\''")
            "file '$escaped'"
        }
        [IO.File]::WriteAllLines($concatFile, [string[]]$concatLines, [Text.Encoding]::ASCII)

        $finalOutput = New-UniqueVideoPath -Folder $Destination -BaseName "Samengevoegde_video"
        $tempOutput = Join-Path $workFolder "combined.partial.mp4"
        $status.Text = (T 'Alle video''s samenvoegen tot één filmpje...')
        $form.Refresh()
        $mergeExitCode = Invoke-FfmpegProcess -Executable $FfmpegPath -Arguments @("-hide_banner","-loglevel","error","-y","-f","concat","-safe","0","-i",$concatFile,"-c","copy","-movflags","+faststart",$tempOutput)
        if ($mergeExitCode -ne 0 -or -not (Test-Path -LiteralPath $tempOutput) -or (Get-Item -LiteralPath $tempOutput).Length -le 0) {
            throw (T 'Het samenvoegen van de videodelen is mislukt.')
        }
        Move-Item -LiteralPath $tempOutput -Destination $finalOutput -ErrorAction Stop
        $progress.Value = $progress.Maximum
        $log.AppendText((T 'Samengevoegd bestand: $finalOutput`r`n'))
        $log.AppendText((T 'Gebruikte volgorde:`r`n'))
        foreach ($source in $Sources) { $log.AppendText((T ' - $([IO.Path]::GetFileName($source))`r`n')) }
        return $true
    } finally {
        foreach ($segmentPath in $segments) {
            if (Test-Path -LiteralPath $segmentPath) { Remove-Item -LiteralPath $segmentPath -Force -ErrorAction SilentlyContinue }
        }
        if (Test-Path -LiteralPath $concatFile) { Remove-Item -LiteralPath $concatFile -Force -ErrorAction SilentlyContinue }
        if ($tempOutput -and (Test-Path -LiteralPath $tempOutput)) { Remove-Item -LiteralPath $tempOutput -Force -ErrorAction SilentlyContinue }
        if (Test-Path -LiteralPath $workFolder) { Remove-Item -LiteralPath $workFolder -Recurse -Force -ErrorAction SilentlyContinue }
    }
}

$startButton.Add_Click({
    if ($script:files.Count -eq 0) {
        [System.Windows.Forms.MessageBox]::Show((T 'Voeg eerst één of meer video''s toe.'), (T 'Geen video''s geselecteerd'), "OK", "Information") | Out-Null
        return
    }

    $ffmpegPath = $null
    if (Test-Path -LiteralPath $BundledFfmpeg -PathType Leaf) {
        $ffmpegPath = $BundledFfmpeg
    } else {
        $ffmpegCommand = Get-Command ffmpeg -ErrorAction SilentlyContinue
        if ($ffmpegCommand) { $ffmpegPath = $ffmpegCommand.Source }
    }
    if (-not $ffmpegPath) {
        [System.Windows.Forms.MessageBox]::Show((T 'De meegeleverde FFmpeg-bestanden ontbreken. Voer de installatie opnieuw uit of herstel de applicatie.'), (T 'FFmpeg ontbreekt'), "OK", "Error") | Out-Null
        return
    }

    $destination = $outBox.Text.Trim()
    if ([string]::IsNullOrWhiteSpace($destination)) {
        [System.Windows.Forms.MessageBox]::Show((T 'Kies eerst een opslagmap.'), (T 'Opslagmap ontbreekt'), "OK", "Warning") | Out-Null
        return
    }
    try {
        if (-not (Test-Path -LiteralPath $destination -PathType Container)) {
            New-Item -ItemType Directory -Force -Path $destination -ErrorAction Stop | Out-Null
        }
    } catch {
        [System.Windows.Forms.MessageBox]::Show((T 'De uitvoermap kan niet worden aangemaakt:`r`n$destination`r`n`r`n$($_.Exception.Message)'), (T 'Uitvoermap niet beschikbaar'), "OK", "Error") | Out-Null
        return
    }
    if (-not (Test-FolderWritable -Path $destination)) {
        [System.Windows.Forms.MessageBox]::Show((T 'Er kan niet naar deze map worden geschreven:`r`n$destination`r`n`r`nKies een andere map of controleer de toegangsrechten.'), (T 'Geen schrijfrechten'), "OK", "Error") | Out-Null
        return
    }
    $validSources = @($script:files | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })
    if ($validSources.Count -eq 0) {
        [System.Windows.Forms.MessageBox]::Show((T 'Geen van de geselecteerde videobestanden bestaat nog. Voeg de video''s opnieuw toe.'), (T 'Bronbestanden ontbreken'), "OK", "Warning") | Out-Null
        return
    }
    $script:files.Clear()
    $list.Items.Clear()
    foreach ($sourceFile in $validSources) {
        [void]$script:files.Add($sourceFile)
        [void]$list.Items.Add($sourceFile)
    }

    $script:cancelRequested = $false
    $stopButton.Enabled = $true
    $startButton.Enabled = $false
    $addButton.Enabled = $false
    $removeButton.Enabled = $false
    $outButton.Enabled = $false
    $copyButton.Enabled = $false
    $updateButton.Enabled = $false
    $progress.Value = 0
    $progress.Maximum = $script:files.Count
    $log.Clear()

    $success = 0
    $failed = 0
    $index = 0

    if ($combineCheck.Checked) {
        try {
            if (-not $script:manualOrder) { Set-DefaultVideoOrder }
            $progress.Maximum = $script:files.Count + 1
            $combinedOk = Invoke-CombinedVideoConversion -Sources @($script:files) -Destination $destination -FfmpegPath $ffmpegPath
            if ($combinedOk) { $success = 1 } else { $failed = 1 }
        } catch {
            if (-not $script:cancelRequested) { $failed = 1; $log.AppendText((T 'FOUT bij samenvoegen: $($_.Exception.Message)`r`n')) }
        }
    } else {
        foreach ($source in @($script:files)) {
            $index++
            $base = [System.IO.Path]::GetFileNameWithoutExtension($source)
            $target = New-UniqueVideoPath -Folder $destination -BaseName $base
            $tempTarget = Join-Path $TempFolder ([guid]::NewGuid().ToString("N") + ".partial.mp4")
            if (Test-Path -LiteralPath $tempTarget) { Remove-Item -LiteralPath $tempTarget -Force -ErrorAction SilentlyContinue }
            $status.Text = (T 'Bezig met $index van $($script:files.Count): $([System.IO.Path]::GetFileName($source))')
            $form.Refresh()
    
            if ($fitRadio.Checked) {
                $filter = "scale=480:480:force_original_aspect_ratio=decrease,pad=480:480:(ow-iw)/2:(oh-ih)/2,setsar=1,fps=30"
            } else {
                $filter = "scale=480:480:force_original_aspect_ratio=increase,crop=480:480,setsar=1,fps=30"
            }
    
            $args = @(
                "-hide_banner", "-loglevel", "error", "-y",
                "-i", $source,
                "-vf", $filter,
                "-c:v", "libx264", "-profile:v", "baseline", "-level", "3.0",
                "-pix_fmt", "yuv420p", "-b:v", "1200k",
                "-c:a", "aac", "-b:a", "128k",
                "-movflags", "+faststart",
                $tempTarget
            )
    
            try {
                $ffmpegExitCode = Invoke-FfmpegProcess -Executable $ffmpegPath -Arguments $args
            } catch {
                if (Test-Path -LiteralPath $tempTarget) { Remove-Item -LiteralPath $tempTarget -Force -ErrorAction SilentlyContinue }
                if ($script:cancelRequested) { break }
                $failed++
                $log.AppendText((T 'FOUT: $([System.IO.Path]::GetFileName($source)) - $($_.Exception.Message)`r`n'))
                continue
            }
            if ($ffmpegExitCode -eq 0 -and (Test-Path -LiteralPath $tempTarget) -and (Get-Item -LiteralPath $tempTarget).Length -gt 0) {
                try {
                    Move-Item -LiteralPath $tempTarget -Destination $target -ErrorAction Stop
                    $success++
                    $log.AppendText((T 'OK: $([System.IO.Path]::GetFileName($target))`r`n'))
                    $log.AppendText((T 'Origineel behouden: $([IO.Path]::GetFileName($source))`r`n'))
                } catch {
                    $failed++
                    $log.AppendText((T 'FOUT: resultaat kon niet definitief worden opgeslagen; origineel behouden: $($_.Exception.Message)`r`n'))
                    if (Test-Path -LiteralPath $tempTarget) { Remove-Item -LiteralPath $tempTarget -Force -ErrorAction SilentlyContinue }
                }
            } else {
                if ($script:cancelRequested) {
                    if (Test-Path -LiteralPath $tempTarget) { Remove-Item -LiteralPath $tempTarget -Force -ErrorAction SilentlyContinue }
                    break
                }
                $failed++
                $log.AppendText((T 'FOUT: $([IO.Path]::GetFileName($source)) - origineel behouden`r`n'))
                if (Test-Path -LiteralPath $tempTarget) { Remove-Item -LiteralPath $tempTarget -Force -ErrorAction SilentlyContinue }
            }
            $progress.Value = $index
            $form.Refresh()
        }
    }

    for ($q = $script:files.Count - 1; $q -ge 0; $q--) {
        if (-not (Test-Path -LiteralPath $script:files[$q])) {
            $script:files.RemoveAt($q)
            $list.Items.RemoveAt($q)
        }
    }

    $stopButton.Enabled = $false
    $startButton.Enabled = $true
    $addButton.Enabled = $true
    $removeButton.Enabled = $true
    $outButton.Enabled = $true
    $copyButton.Enabled = $true
    $updateButton.Enabled = $true
    if ($script:closeAfterStop) { $form.Close(); return }
    if ($script:cancelRequested) { $status.Text = (T 'Geannuleerd. Gelukt: $success | Mislukt: $failed'); [System.Windows.Forms.MessageBox]::Show((T 'De verwerking is gestopt. Voltooide resultaten zijn bewaard; tijdelijke bestanden zijn opgeruimd. Originelen zijn behouden.'), (T 'Verwerking gestopt'), "OK", "Information") | Out-Null } else { $status.Text = (T 'Klaar. Gelukt: $success | Mislukt: $failed'); [System.Windows.Forms.MessageBox]::Show((T 'Verwerking afgerond.`r`nGelukt: $success`r`nMislukt: $failed`r`n`r`nAlle originele videobestanden zijn behouden.'), (T 'Klaar'), "OK", "Information") | Out-Null }
})


$copyButton.Add_Click({
    $copySourceFolder = $outBox.Text.Trim()
    if ([string]::IsNullOrWhiteSpace($copySourceFolder) -or -not (Test-Path -LiteralPath $copySourceFolder -PathType Container)) {
        [System.Windows.Forms.MessageBox]::Show((T 'De gekozen uitvoermap bestaat niet. Kies eerst een geldige map.'), (T 'Uitvoermap ontbreekt'), "OK", "Warning") | Out-Null
        return
    }

    $videoFiles = @(Get-ChildItem -LiteralPath $copySourceFolder -File -Filter "*.mp4" -ErrorAction SilentlyContinue)
    if ($videoFiles.Count -eq 0) {
        [System.Windows.Forms.MessageBox]::Show((T 'Er staan nog geen MP4-video''s in:`r`n$copySourceFolder'), (T 'Geen video''s gevonden'), "OK", "Information") | Out-Null
        return
    }

    # Zoek aangesloten stations met een map VIDEO in de hoofdmap.
    $candidates = @()
    try {
        $disks = Get-CimInstance Win32_LogicalDisk -ErrorAction Stop | Where-Object { $_.DriveType -in 2, 3 }
        foreach ($disk in $disks) {
            $root = "$($disk.DeviceID)\"
            $videoFolder = Join-Path $root "VIDEO"
            if (Test-Path -LiteralPath $videoFolder -PathType Container) {
                $candidates += [PSCustomObject]@{
                    Root = $root
                    VideoFolder = $videoFolder
                    Label = "$($disk.DeviceID)  -  $($disk.VolumeName)  ($($disk.FileSystem))"
                }
            }
        }
    } catch {
        [System.Windows.Forms.MessageBox]::Show((T 'De aangesloten apparaten konden niet worden gecontroleerd: $($_.Exception.Message)'), (T 'USB-detectie'), "OK", "Error") | Out-Null
        return
    }

    if ($candidates.Count -eq 0) {
        [System.Windows.Forms.MessageBox]::Show((T 'Geen aangesloten station gevonden met een map VIDEO in de hoofdmap.`r`n`r`nSluit de kristallen bol aan en controleer of de map VIDEO direct op de schijf staat.'), (T 'Kristallen bol niet gevonden'), "OK", "Warning") | Out-Null
        return
    }

    $selected = $null
    if ($candidates.Count -eq 1) {
        $selected = $candidates[0]
        $answer = [System.Windows.Forms.MessageBox]::Show(
            (T 'Ik heb dit apparaat gevonden:`r`n`r`n$($selected.Label)`r`n`r`nKopiëren naar $($selected.VideoFolder)?'),
            (T 'Apparaat gevonden'),
            [System.Windows.Forms.MessageBoxButtons]::YesNo,
            [System.Windows.Forms.MessageBoxIcon]::Question
        )
        if ($answer -ne [System.Windows.Forms.DialogResult]::Yes) { return }
    } else {
        $pickForm = New-Object System.Windows.Forms.Form
        $pickForm.Text = (T 'Kies de kristallen bol')
        $pickForm.Size = New-Object System.Drawing.Size(470, 180)
        $pickForm.StartPosition = "CenterParent"
        $pickLabel = New-Object System.Windows.Forms.Label
        $pickLabel.Text = (T 'Er zijn meerdere stations met een map VIDEO gevonden. Kies het juiste apparaat:')
        $pickLabel.Location = New-Object System.Drawing.Point(12, 12)
        $pickLabel.Size = New-Object System.Drawing.Size(430, 38)
        $pickForm.Controls.Add($pickLabel)
        $pickCombo = New-Object System.Windows.Forms.ComboBox
        $pickCombo.DropDownStyle = "DropDownList"
        $pickCombo.Location = New-Object System.Drawing.Point(12, 55)
        $pickCombo.Size = New-Object System.Drawing.Size(430, 25)
        foreach ($candidate in $candidates) { [void]$pickCombo.Items.Add($candidate.Label) }
        $pickCombo.SelectedIndex = 0
        $pickForm.Controls.Add($pickCombo)
        $ok = New-Object System.Windows.Forms.Button
        $ok.Text = (T 'Doorgaan')
        $ok.DialogResult = [System.Windows.Forms.DialogResult]::OK
        $ok.Location = New-Object System.Drawing.Point(260, 95)
        $ok.Size = New-Object System.Drawing.Size(85, 30)
        $pickForm.Controls.Add($ok)
        $cancel = New-Object System.Windows.Forms.Button
        $cancel.Text = (T 'Annuleren')
        $cancel.DialogResult = [System.Windows.Forms.DialogResult]::Cancel
        $cancel.Location = New-Object System.Drawing.Point(355, 95)
        $cancel.Size = New-Object System.Drawing.Size(85, 30)
        $pickForm.Controls.Add($cancel)
        $pickForm.AcceptButton = $ok
        $pickForm.CancelButton = $cancel
        if ($pickForm.ShowDialog($form) -ne [System.Windows.Forms.DialogResult]::OK) { return }
        $selected = $candidates[$pickCombo.SelectedIndex]
    }

    $existingNames = @{}
    Get-ChildItem -LiteralPath $selected.VideoFolder -File -ErrorAction SilentlyContinue | ForEach-Object {
        $existingNames[$_.Name.ToLowerInvariant()] = $true
    }

    $toCopy = @($videoFiles | Where-Object { -not $existingNames.ContainsKey($_.Name.ToLowerInvariant()) })
    if ($toCopy.Count -eq 0) {
        [System.Windows.Forms.MessageBox]::Show((T 'Alle video''s staan al op de kristallen bol. Er is niets gekopieerd.'), (T 'Alles is al aanwezig'), "OK", "Information") | Out-Null
        return
    }

    if (-not (Test-Path -LiteralPath $selected.VideoFolder -PathType Container)) {
        [System.Windows.Forms.MessageBox]::Show((T 'De VIDEO-map is niet meer bereikbaar. Controleer de USB-verbinding en probeer opnieuw.'), (T 'Apparaat niet beschikbaar'), "OK", "Warning") | Out-Null
        return
    }
    $requiredBytes = [int64](($toCopy | Measure-Object -Property Length -Sum).Sum)
    $freeBytes = Get-FreeBytes -Path $selected.VideoFolder
    if ($freeBytes -ge 0 -and $freeBytes -lt ($requiredBytes + 5MB)) {
        [System.Windows.Forms.MessageBox]::Show(
            (T 'Waarschijnlijk onvoldoende vrije ruimte op de kristallen bol.`r`nNodig: $([math]::Round($requiredBytes / 1MB, 1)) MB`r`nVrij: $([math]::Round($freeBytes / 1MB, 1)) MB`r`n`r`nMaak ruimte vrij of kies minder video''s.'),
            (T 'Onvoldoende opslagruimte'), "OK", "Warning"
        ) | Out-Null
        return
    }

    $confirm = [System.Windows.Forms.MessageBox]::Show(
        (T '$($toCopy.Count) nieuwe video(''s) worden gekopieerd naar:`r`n$($selected.VideoFolder)`r`n`r`nBestaande bestanden blijven staan. Doorgaan?'),
        (T 'Kopiëren bevestigen'),
        [System.Windows.Forms.MessageBoxButtons]::YesNo,
        [System.Windows.Forms.MessageBoxIcon]::Question
    )
    if ($confirm -ne [System.Windows.Forms.DialogResult]::Yes) { return }

    $copyButton.Enabled = $false
    $startButton.Enabled = $false
    $addButton.Enabled = $false
    $removeButton.Enabled = $false
    $outButton.Enabled = $false
    $progress.Value = 0
    $progress.Maximum = $toCopy.Count
    $log.AppendText((T 'Kopiëren naar $($selected.VideoFolder)`r`n'))
    $copied = 0
    $copyFailed = 0
    $i = 0

    foreach ($file in $toCopy) {
        $i++
        $status.Text = (T 'Kopiëren $i van $($toCopy.Count): $($file.Name)')
        $form.Refresh()
        $destinationFile = Join-Path $selected.VideoFolder $file.Name
        $temporaryCopy = Join-Path $selected.VideoFolder (".$($file.Name).copying")
        try {
            if (-not (Test-Path -LiteralPath $selected.VideoFolder -PathType Container)) {
                throw (T 'De VIDEO-map is niet meer bereikbaar. Is de kristallen bol losgekoppeld?')
            }
            if (Test-Path -LiteralPath $destinationFile) {
                throw (T 'Er bestaat inmiddels al een bestand met deze naam. Het bestaande bestand is niet overschreven.')
            }
            if (Test-Path -LiteralPath $temporaryCopy) {
                Remove-Item -LiteralPath $temporaryCopy -Force -ErrorAction Stop
            }
            Copy-Item -LiteralPath $file.FullName -Destination $temporaryCopy -ErrorAction Stop
            if ((Test-Path -LiteralPath $temporaryCopy) -and (Get-Item -LiteralPath $temporaryCopy).Length -eq $file.Length) {
                Move-Item -LiteralPath $temporaryCopy -Destination $destinationFile -ErrorAction Stop
                $copied++
                $log.AppendText((T 'Gekopieerd en gecontroleerd: $($file.Name)`r`n'))
            } else {
                throw (T 'Bestandsgrootte wijkt af na kopiëren; het onvolledige bestand wordt verwijderd.')
            }
        } catch {
            $copyFailed++
            $log.AppendText((T 'FOUT bij $($file.Name): $($_.Exception.Message)`r`n'))
            if (Test-Path -LiteralPath $temporaryCopy) {
                Remove-Item -LiteralPath $temporaryCopy -Force -ErrorAction SilentlyContinue
            }
            if (-not (Test-Path -LiteralPath $selected.VideoFolder -PathType Container)) {
                $log.AppendText((T 'Apparaat niet meer bereikbaar; overige kopieeracties worden gestopt.`r`n'))
                break
            }
        }
        $progress.Value = $i
        $form.Refresh()
    }

    $copyButton.Enabled = $true
    $startButton.Enabled = $true
    $addButton.Enabled = $true
    $removeButton.Enabled = $true
    $outButton.Enabled = $true
    $status.Text = (T 'Kopiëren klaar. Gelukt: $copied | Mislukt: $copyFailed')
    [System.Windows.Forms.MessageBox]::Show((T 'Kopiëren afgerond.`r`nGelukt: $copied`r`nMislukt: $copyFailed`r`n`r`nBestaande video''s zijn niet overschreven.'), (T 'Klaar'), "OK", "Information") | Out-Null
})

$updateButton.Add_Click({
    $updateButton.Enabled = $false
    $status.Text = (T 'Controleren op updates...')
    $form.Refresh()
    try {
        [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$GitHubRepository/releases/latest" -Headers @{ "User-Agent" = "CrystalBallVideoConverter" } -TimeoutSec 20
        $latestVersion = ([string]$release.tag_name).TrimStart("v")
        if ([version]$latestVersion -le [version]$AppVersion) {
            $status.Text = (T 'Je gebruikt de nieuwste versie ($AppVersion).')
            [System.Windows.Forms.MessageBox]::Show((T 'Je gebruikt al de nieuwste versie ($AppVersion).'), (T 'Geen update beschikbaar'), "OK", "Information") | Out-Null
        } else {
            $asset = $release.assets | Where-Object { $_.name -match "^CrystalBall-Video-Converter-Setup-.*\.exe$" } | Select-Object -First 1
            if (-not $asset) { throw (T 'De nieuwste GitHub-release bevat geen installerbestand.') }
            $answer = [System.Windows.Forms.MessageBox]::Show((T 'Versie $latestVersion is beschikbaar. Je huidige versie is $AppVersion. Wilt u de update downloaden en installeren? De app wordt hiervoor afgesloten.'), (T 'Update beschikbaar'), [System.Windows.Forms.MessageBoxButtons]::YesNo, [System.Windows.Forms.MessageBoxIcon]::Question)
            if ($answer -eq [System.Windows.Forms.DialogResult]::Yes) {
                $installerPath = Join-Path $TempFolder ("CrystalBall-Setup-" + $latestVersion + ".exe")
                $status.Text = (T 'Update downloaden...')
                $form.Refresh()
                # Deze app draait zonder console. Schakel PowerShell-voortgang uit om Win32-fout 0x6 te voorkomen.
                $previousProgressPreference = $ProgressPreference
                $ProgressPreference = 'SilentlyContinue'
                try {
                    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $installerPath -Headers @{ "User-Agent" = "CrystalBallVideoConverter" } -UseBasicParsing -TimeoutSec 300
                } finally {
                    $ProgressPreference = $previousProgressPreference
                }
                if (-not (Test-Path -LiteralPath $installerPath) -or (Get-Item -LiteralPath $installerPath).Length -lt 1MB) { throw (T 'De installerdownload lijkt onvolledig.') }
                # Start de installer via de Windows Shell, onafhankelijk van de verborgen console.
                $installerStartInfo = New-Object System.Diagnostics.ProcessStartInfo
                $installerStartInfo.FileName = $installerPath
                $installerStartInfo.WorkingDirectory = $TempFolder
                $installerStartInfo.UseShellExecute = $true
                $installerStartInfo.WindowStyle = [System.Diagnostics.ProcessWindowStyle]::Normal
                [void][System.Diagnostics.Process]::Start($installerStartInfo)
                $form.Close()
            }
        }
    } catch {
        $status.Text = (T 'Updatecontrole mislukt.')
        [System.Windows.Forms.MessageBox]::Show((T 'Updatecontrole mislukt: ') + $_.Exception.Message + (T '. Download eventueel handmatig via GitHub Releases.'), (T 'Update mislukt'), "OK", "Warning") | Out-Null
    } finally {
        if (-not $form.IsDisposed) { $updateButton.Enabled = $true }
    }
})
# Gebruik de standaard WinForms-berichtlus voor correcte taakbalkactivering
# en betrouwbaar herstel van het venster na minimaliseren.
$form.ShowInTaskbar = $true
$form.MinimizeBox = $true
$form.ShowIcon = $true
[System.Windows.Forms.Application]::Run($form)
