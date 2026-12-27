# Video Kristallen Bol - Windows GUI
$AppVersion = "1.0.3"
$GitHubRepository = "rvd-veen/CrystalBall-VideoConverter"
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
        "De gebruikersmappen konden niet worden aangemaakt:`r`n$BaseFolder`r`n$OutputFolder`r`n`r`nControleer de toegangsrechten.`r`nDetails: $($_.Exception.Message)",
        "Kan mappen niet initialiseren", "OK", "Error"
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

# Maak bij het starten alvast het eigen applicatie-icoon aan.
# Daardoor is het icoon ook beschikbaar wanneer de gebruiker later handmatig
# een snelkoppeling maakt.
try {
    $startupIconPath = Join-Path $BaseFolder "KristallenBol.ico"
    $bitmap = New-Object System.Drawing.Bitmap(64, 64)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $graphics.Clear([System.Drawing.Color]::Transparent)
    $iconRect = New-Object System.Drawing.Rectangle(4, 4, 56, 56)
    $iconBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $iconRect,
        [System.Drawing.Color]::FromArgb(35, 105, 220),
        [System.Drawing.Color]::FromArgb(20, 35, 95),
        [System.Drawing.Drawing2D.LinearGradientMode]::ForwardDiagonal
    )
    $graphics.FillEllipse($iconBrush, 4, 4, 56, 56)
    $iconPen = New-Object System.Drawing.Pen([System.Drawing.Color]::White, 3)
    $graphics.DrawEllipse($iconPen, 5, 5, 54, 54)
    $iconPoints = [System.Drawing.Point[]]@(
        (New-Object System.Drawing.Point(26, 18)),
        (New-Object System.Drawing.Point(47, 32)),
        (New-Object System.Drawing.Point(26, 46))
    )
    $graphics.FillPolygon([System.Drawing.Brushes]::White, $iconPoints)
    $graphics.Dispose()
    $iconBrush.Dispose()
    $iconPen.Dispose()

    $nativeIconHandle = $bitmap.GetHicon()
    $startupIcon = [System.Drawing.Icon]::FromHandle($nativeIconHandle)
    $iconStream = [System.IO.File]::Open($startupIconPath, [System.IO.FileMode]::Create)
    try {
        $startupIcon.Save($iconStream)
    } finally {
        $iconStream.Dispose()
        $startupIcon.Dispose()
        $bitmap.Dispose()
    }
} catch {
    [System.Windows.Forms.MessageBox]::Show(
        "Het applicatie-icoon kon niet worden aangemaakt. De video-omzetter blijft beschikbaar.`r`n$($_.Exception.Message)",
        "Icoon niet beschikbaar", "OK", "Warning"
    ) | Out-Null
}
$form.Size = New-Object System.Drawing.Size(790, 800)
$form.StartPosition = "CenterScreen"
$form.MinimumSize = New-Object System.Drawing.Size(790, 800)

$font = New-Object System.Drawing.Font("Segoe UI", 9)
$form.Font = $font

$title = New-Object System.Windows.Forms.Label
$title.Text = "Video's klaarmaken voor je Crystal Ball"
$title.Font = New-Object System.Drawing.Font("Segoe UI", 14, [System.Drawing.FontStyle]::Bold)
$title.Location = New-Object System.Drawing.Point(20, 15)
$title.Size = New-Object System.Drawing.Size(700, 32)
$form.Controls.Add($title)

$intro = New-Object System.Windows.Forms.Label
$intro.Text = "Voeg één of meer video's toe. De app maakt compatibele MP4-video's van 480 × 480 pixels. Je originelen blijven altijd behouden."
$intro.Location = New-Object System.Drawing.Point(22, 52)
$intro.Size = New-Object System.Drawing.Size(700, 42)
$form.Controls.Add($intro)

$listLabel = New-Object System.Windows.Forms.Label
$listLabel.Text = "Geselecteerde video's:"
$listLabel.Location = New-Object System.Drawing.Point(22, 105)
$listLabel.Size = New-Object System.Drawing.Size(250, 22)
$form.Controls.Add($listLabel)

$list = New-Object System.Windows.Forms.ListBox
$list.Location = New-Object System.Drawing.Point(22, 130)
$list.Size = New-Object System.Drawing.Size(585, 115)
$list.HorizontalScrollbar = $true
$list.AllowDrop = $true
$form.Controls.Add($list)

$dropHint = New-Object System.Windows.Forms.Label
$dropHint.Text = "Tip: sleep video's vanuit Verkenner hierheen om ze toe te voegen."
$dropHint.Location = New-Object System.Drawing.Point(22, 247)
$dropHint.Size = New-Object System.Drawing.Size(585, 18)
$dropHint.ForeColor = [System.Drawing.Color]::DimGray
$form.Controls.Add($dropHint)

$addButton = New-Object System.Windows.Forms.Button
$addButton.Text = "Video's toevoegen..."
$addButton.Location = New-Object System.Drawing.Point(620, 130)
$addButton.Size = New-Object System.Drawing.Size(110, 34)
$form.Controls.Add($addButton)

$removeButton = New-Object System.Windows.Forms.Button
$removeButton.Text = "Selectie wissen"
$removeButton.Location = New-Object System.Drawing.Point(620, 172)
$removeButton.Size = New-Object System.Drawing.Size(110, 34)
$form.Controls.Add($removeButton)

$outLabel = New-Object System.Windows.Forms.Label
$outLabel.Text = "Eindresultaten opslaan in:"
$outLabel.Location = New-Object System.Drawing.Point(22, 270)
$outLabel.Size = New-Object System.Drawing.Size(100, 22)
$form.Controls.Add($outLabel)

$outBox = New-Object System.Windows.Forms.TextBox
$outBox.Location = New-Object System.Drawing.Point(22, 295)
$outBox.Size = New-Object System.Drawing.Size(585, 25)
$outBox.Text = $OutputFolder
$form.Controls.Add($outBox)

$outButton = New-Object System.Windows.Forms.Button
$outButton.Text = "Bladeren..."
$outButton.Location = New-Object System.Drawing.Point(620, 291)
$outButton.Size = New-Object System.Drawing.Size(110, 32)
$form.Controls.Add($outButton)

$modeLabel = New-Object System.Windows.Forms.Label
$modeLabel.Text = "Hoe moet het beeld passend worden gemaakt?"
$modeLabel.Location = New-Object System.Drawing.Point(22, 335)
$modeLabel.Size = New-Object System.Drawing.Size(500, 22)
$form.Controls.Add($modeLabel)

$fitRadio = New-Object System.Windows.Forms.RadioButton
$fitRadio.Text = "Alles behouden (eventueel zwarte randen)"
$fitRadio.Location = New-Object System.Drawing.Point(25, 360)
$fitRadio.Size = New-Object System.Drawing.Size(330, 24)
$fitRadio.Checked = $true
$form.Controls.Add($fitRadio)

$cropRadio = New-Object System.Windows.Forms.RadioButton
$cropRadio.Text = "Beeld vullen (randen van video kunnen wegvallen)"
$cropRadio.Location = New-Object System.Drawing.Point(25, 386)
$cropRadio.Size = New-Object System.Drawing.Size(500, 24)
$form.Controls.Add($cropRadio)

$combineCheck = New-Object System.Windows.Forms.CheckBox
$combineCheck.Text = "Geselecteerde video's samenvoegen tot één filmpje"
$combineCheck.Location = New-Object System.Drawing.Point(22, 415)
$combineCheck.Size = New-Object System.Drawing.Size(500, 24)
$form.Controls.Add($combineCheck)

$orderHint = New-Object System.Windows.Forms.Label
$orderHint.Text = "Standaard: oudste eerst op basis van datum gewijzigd. Pas volgorde zelf aan met Omhoog/Omlaag."
$orderHint.Location = New-Object System.Drawing.Point(22, 438)
$orderHint.Size = New-Object System.Drawing.Size(700, 18)
$orderHint.ForeColor = [System.Drawing.Color]::DimGray
$form.Controls.Add($orderHint)

$upButton = New-Object System.Windows.Forms.Button
$upButton.Text = "Omhoog"
$upButton.Location = New-Object System.Drawing.Point(620, 210)
$upButton.Size = New-Object System.Drawing.Size(110, 28)
$form.Controls.Add($upButton)

$downButton = New-Object System.Windows.Forms.Button
$downButton.Text = "Omlaag"
$downButton.Location = New-Object System.Drawing.Point(620, 244)
$downButton.Size = New-Object System.Drawing.Size(110, 28)
$form.Controls.Add($downButton)

$shortcutCheck = New-Object System.Windows.Forms.CheckBox
$shortcutCheck.Text = "Maak ook een snelkoppeling op mijn bureaublad"
$shortcutCheck.Location = New-Object System.Drawing.Point(22, 455)
$shortcutCheck.Size = New-Object System.Drawing.Size(400, 24)
$shortcutCheck.Checked = $false
$form.Controls.Add($shortcutCheck)

$shortcutButton = New-Object System.Windows.Forms.Button
$shortcutButton.Text = "Snelkoppeling maken"
$shortcutButton.Location = New-Object System.Drawing.Point(500, 450)
$shortcutButton.Size = New-Object System.Drawing.Size(180, 30)
$form.Controls.Add($shortcutButton)
$shortcutButton.Enabled = $false
$shortcutCheck.Add_CheckedChanged({ $shortcutButton.Enabled = $shortcutCheck.Checked })

$startButton = New-Object System.Windows.Forms.Button
$startButton.Text = "Start conversie"
$startButton.Font = New-Object System.Drawing.Font("Segoe UI", 10, [System.Drawing.FontStyle]::Bold)
$startButton.Location = New-Object System.Drawing.Point(22, 490)
$startButton.Size = New-Object System.Drawing.Size(170, 40)
$startButton.BackColor = [System.Drawing.Color]::FromArgb(220, 240, 220)
$form.Controls.Add($startButton)

$copyButton = New-Object System.Windows.Forms.Button
$copyButton.Text = "Kopieer naar Crystal Ball"
$copyButton.Font = New-Object System.Drawing.Font("Segoe UI", 9, [System.Drawing.FontStyle]::Bold)
$copyButton.Location = New-Object System.Drawing.Point(205, 490)
$copyButton.Size = New-Object System.Drawing.Size(230, 40)
$copyButton.BackColor = [System.Drawing.Color]::FromArgb(220, 232, 250)
$form.Controls.Add($copyButton)

$stopButton = New-Object System.Windows.Forms.Button
$stopButton.Text = "Stoppen"
$stopButton.Font = New-Object System.Drawing.Font("Segoe UI", 9, [System.Drawing.FontStyle]::Bold)
$stopButton.Location = New-Object System.Drawing.Point(455, 490)
$stopButton.Size = New-Object System.Drawing.Size(120, 40)
$stopButton.BackColor = [System.Drawing.Color]::FromArgb(250, 225, 225)
$stopButton.Enabled = $false
$form.Controls.Add($stopButton)
$script:cancelRequested = $false
$script:currentProcess = $null
$stopButton.Add_Click({
    if ($script:currentProcess -and -not $script:currentProcess.HasExited) {
        $script:cancelRequested = $true
        $status.Text = "Stoppen aangevraagd... huidige bewerking wordt veilig afgebroken."
        try { $script:currentProcess.Kill() } catch { }
    } else {
        $script:cancelRequested = $true
    }
    $stopButton.Enabled = $false
})

$progress = New-Object System.Windows.Forms.ProgressBar
$progress.Location = New-Object System.Drawing.Point(22, 535)
$progress.Size = New-Object System.Drawing.Size(708, 22)
$progress.Minimum = 0
$progress.Value = 0
$form.Controls.Add($progress)

$status = New-Object System.Windows.Forms.Label
$status.Text = "Klaar om video's toe te voegen."
$status.Location = New-Object System.Drawing.Point(22, 565)
$status.Size = New-Object System.Drawing.Size(700, 22)
$form.Controls.Add($status)

$log = New-Object System.Windows.Forms.TextBox
$log.Location = New-Object System.Drawing.Point(22, 590)
$log.Size = New-Object System.Drawing.Size(708, 130)
$log.Multiline = $true
$log.ReadOnly = $true
$log.ScrollBars = "Vertical"
$form.Controls.Add($log)

$script:files = New-Object System.Collections.ArrayList
$script:manualOrder = $false

function New-KristallenBolShortcut {
    try {
        $desktop = [Environment]::GetFolderPath([Environment+SpecialFolder]::DesktopDirectory)
        if ([string]::IsNullOrWhiteSpace($desktop) -or -not (Test-Path -LiteralPath $desktop -PathType Container)) {
            throw "De bureaubladmap is niet beschikbaar."
        }

        $scriptPath = Join-Path $InstallFolder "CrystalBall-VideoConverter.ps1"
        if (-not (Test-Path -LiteralPath $scriptPath -PathType Leaf)) {
            # Gebruik het daadwerkelijk gestarte script als de bestandsnaam anders is.
            $scriptPath = $PSCommandPath
        }
        if ([string]::IsNullOrWhiteSpace($scriptPath) -or -not (Test-Path -LiteralPath $scriptPath -PathType Leaf)) {
            throw "Het PowerShell-script kon niet worden gevonden. Plaats het script eerst in C:\KristallenBol."
        }

        # Maak een herkenbaar eigen pictogram: blauwe kristallen bol met afspeeldriehoek.
        $iconPath = Join-Path $BaseFolder "KristallenBol.ico"
        $bitmap = New-Object System.Drawing.Bitmap(64, 64)
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
        $graphics.Clear([System.Drawing.Color]::Transparent)
        $rect = New-Object System.Drawing.Rectangle(4, 4, 56, 56)
        $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
            $rect,
            [System.Drawing.Color]::FromArgb(35, 105, 220),
            [System.Drawing.Color]::FromArgb(20, 35, 95),
            [System.Drawing.Drawing2D.LinearGradientMode]::ForwardDiagonal
        )
        $graphics.FillEllipse($brush, 4, 4, 56, 56)
        $pen = New-Object System.Drawing.Pen([System.Drawing.Color]::White, 3)
        $graphics.DrawEllipse($pen, 5, 5, 54, 54)
        $points = [System.Drawing.Point[]]@(
            (New-Object System.Drawing.Point(26, 18)),
            (New-Object System.Drawing.Point(47, 32)),
            (New-Object System.Drawing.Point(26, 46))
        )
        $graphics.FillPolygon([System.Drawing.Brushes]::White, $points)
        $graphics.Dispose()
        $brush.Dispose()
        $pen.Dispose()

        $hIcon = $bitmap.GetHicon()
        $icon = [System.Drawing.Icon]::FromHandle($hIcon)
        $stream = [System.IO.File]::Open($iconPath, [System.IO.FileMode]::Create)
        try { $icon.Save($stream) } finally { $stream.Dispose(); $icon.Dispose(); $bitmap.Dispose() }

        $shell = New-Object -ComObject WScript.Shell
        $shortcutPath = Join-Path $desktop "Crystal Ball Video Converter.lnk"
        $shortcut = $shell.CreateShortcut($shortcutPath)
        $launcherPath = Join-Path $InstallFolder "CrystalBall-Launcher.vbs"
        if (Test-Path -LiteralPath $launcherPath -PathType Leaf) {
            $shortcut.TargetPath = Join-Path $env:SystemRoot "System32\wscript.exe"
            $shortcut.Arguments = '"' + $launcherPath + '"'
        } else {
            $shortcut.TargetPath = Join-Path $env:SystemRoot "System32\WindowsPowerShell\v1.0\powershell.exe"
            $shortcut.Arguments = '-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -STA -File "' + $scriptPath + '"'
        }
        $shortcut.WorkingDirectory = $InstallFolder
        $shortcut.IconLocation = "$iconPath,0"
        $shortcut.Description = "Convert videos for your Crystal Ball device"
        $shortcut.Save()
        return $shortcutPath
    } catch {
        throw $_
    }
}

# Maak bij de eerste succesvolle start automatisch een bureaubladsnelkoppeling.
# De snelkoppeling start PowerShell met -ExecutionPolicy Bypass, zodat de gebruiker
# voortaan alleen het bureaubladpictogram hoeft te openen.
try {
    $desktopShortcut = New-KristallenBolShortcut
    $log.AppendText("Bureaubladsnelkoppeling gecontroleerd/aangemaakt: $desktopShortcut`r`n")
} catch {
    $log.AppendText("Automatisch aanmaken van de snelkoppeling is niet gelukt: $($_.Exception.Message)`r`n")
}

$shortcutButton.Add_Click({
    try {
        $created = New-KristallenBolShortcut
        $shortcutCheck.Checked = $true
        [System.Windows.Forms.MessageBox]::Show("De snelkoppeling is aangemaakt op het bureaublad:`r`n$created`r`n`r`nHet pictogram is opgeslagen in $BaseFolder.", "Snelkoppeling aangemaakt", "OK", "Information") | Out-Null
    } catch {
        [System.Windows.Forms.MessageBox]::Show("De snelkoppeling kon niet worden aangemaakt:`r`n$($_.Exception.Message)", "Snelkoppeling mislukt", "OK", "Error") | Out-Null
    }
})

# Zorg automatisch voor één startpunt op het bureaublad.
# De snelkoppeling start PowerShell met een tijdelijke ExecutionPolicy Bypass;
# de systeeminstelling van Windows wordt hierdoor niet gewijzigd.
try {
    $desktopFolder = [Environment]::GetFolderPath([Environment+SpecialFolder]::DesktopDirectory)
    $desktopShortcut = Join-Path $desktopFolder "Crystal Ball Video Converter.lnk"
    if (-not (Test-Path -LiteralPath $desktopShortcut -PathType Leaf)) {
        $null = New-KristallenBolShortcut
        $status.Text = "Snelkoppeling is automatisch op je bureaublad aangemaakt."
    }
} catch {
    # De omzetter blijft bruikbaar als het bureaublad niet toegankelijk is.
    $log.AppendText("Snelkoppeling kon niet automatisch worden aangemaakt: $($_.Exception.Message)`r`n")
}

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
    $status.Text = "$($script:files.Count) video('s) geselecteerd. $added nieuw toegevoegd."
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
        $status.Text = "Samenvoegen ingeschakeld: oudste video eerst."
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
    $dialog.Title = "Selecteer video's"
    $dialog.Filter = "Videobestanden|*.mp4;*.mov;*.avi;*.mkv;*.wmv;*.webm;*.m4v;*.3gp|Alle bestanden|*.*"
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
    $status.Text = "Selectie gewist."
})

$outButton.Add_Click({
    $dialog = New-Object System.Windows.Forms.FolderBrowserDialog
    $dialog.Description = "Kies de map waarin de omgezette video's worden opgeslagen"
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
    if (-not $proc.Start()) { throw "FFmpeg kon niet worden gestart." }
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
            $status.Text = "Video voorbereiden $segmentIndex van $($Sources.Count): $([IO.Path]::GetFileName($source))"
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
                throw "Omzetten van '$([IO.Path]::GetFileName($source))' is mislukt."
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
        $status.Text = "Alle video's samenvoegen tot één filmpje..."
        $form.Refresh()
        $mergeExitCode = Invoke-FfmpegProcess -Executable $FfmpegPath -Arguments @("-hide_banner","-loglevel","error","-y","-f","concat","-safe","0","-i",$concatFile,"-c","copy","-movflags","+faststart",$tempOutput)
        if ($mergeExitCode -ne 0 -or -not (Test-Path -LiteralPath $tempOutput) -or (Get-Item -LiteralPath $tempOutput).Length -le 0) {
            throw "Het samenvoegen van de videodelen is mislukt."
        }
        Move-Item -LiteralPath $tempOutput -Destination $finalOutput -ErrorAction Stop
        $progress.Value = $progress.Maximum
        $log.AppendText("Samengevoegd bestand: $finalOutput`r`n")
        $log.AppendText("Gebruikte volgorde:`r`n")
        foreach ($source in $Sources) { $log.AppendText(" - $([IO.Path]::GetFileName($source))`r`n") }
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
        [System.Windows.Forms.MessageBox]::Show("Voeg eerst één of meer video's toe.", "Geen video's geselecteerd", "OK", "Information") | Out-Null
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
        [System.Windows.Forms.MessageBox]::Show("De meegeleverde FFmpeg-bestanden ontbreken. Voer de installatie opnieuw uit of herstel de applicatie.", "FFmpeg ontbreekt", "OK", "Error") | Out-Null
        return
    }

    $destination = $outBox.Text.Trim()
    if ([string]::IsNullOrWhiteSpace($destination)) {
        [System.Windows.Forms.MessageBox]::Show("Kies eerst een opslagmap.", "Opslagmap ontbreekt", "OK", "Warning") | Out-Null
        return
    }
    try {
        if (-not (Test-Path -LiteralPath $destination -PathType Container)) {
            New-Item -ItemType Directory -Force -Path $destination -ErrorAction Stop | Out-Null
        }
    } catch {
        [System.Windows.Forms.MessageBox]::Show("De uitvoermap kan niet worden aangemaakt:`r`n$destination`r`n`r`n$($_.Exception.Message)", "Uitvoermap niet beschikbaar", "OK", "Error") | Out-Null
        return
    }
    if (-not (Test-FolderWritable -Path $destination)) {
        [System.Windows.Forms.MessageBox]::Show("Er kan niet naar deze map worden geschreven:`r`n$destination`r`n`r`nKies een andere map of controleer de toegangsrechten.", "Geen schrijfrechten", "OK", "Error") | Out-Null
        return
    }
    $validSources = @($script:files | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })
    if ($validSources.Count -eq 0) {
        [System.Windows.Forms.MessageBox]::Show("Geen van de geselecteerde videobestanden bestaat nog. Voeg de video's opnieuw toe.", "Bronbestanden ontbreken", "OK", "Warning") | Out-Null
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
            if (-not $script:cancelRequested) { $failed = 1; $log.AppendText("FOUT bij samenvoegen: $($_.Exception.Message)`r`n") }
        }
    } else {
        foreach ($source in @($script:files)) {
            $index++
            $base = [System.IO.Path]::GetFileNameWithoutExtension($source)
            $target = New-UniqueVideoPath -Folder $destination -BaseName $base
            $tempTarget = Join-Path $TempFolder ([guid]::NewGuid().ToString("N") + ".partial.mp4")
            if (Test-Path -LiteralPath $tempTarget) { Remove-Item -LiteralPath $tempTarget -Force -ErrorAction SilentlyContinue }
            $status.Text = "Bezig met $index van $($script:files.Count): $([System.IO.Path]::GetFileName($source))"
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
                $log.AppendText("FOUT: $([System.IO.Path]::GetFileName($source)) - $($_.Exception.Message)`r`n")
                continue
            }
            if ($ffmpegExitCode -eq 0 -and (Test-Path -LiteralPath $tempTarget) -and (Get-Item -LiteralPath $tempTarget).Length -gt 0) {
                try {
                    Move-Item -LiteralPath $tempTarget -Destination $target -ErrorAction Stop
                    $success++
                    $log.AppendText("OK: $([System.IO.Path]::GetFileName($target))`r`n")
                    $log.AppendText("Origineel behouden: $([System.IO.Path]::GetFileName($source))`r`n")
                } catch {
                    $failed++
                    $log.AppendText("FOUT: resultaat kon niet definitief worden opgeslagen; origineel behouden: $($_.Exception.Message)`r`n")
                    if (Test-Path -LiteralPath $tempTarget) { Remove-Item -LiteralPath $tempTarget -Force -ErrorAction SilentlyContinue }
                }
            } else {
                if ($script:cancelRequested) {
                    if (Test-Path -LiteralPath $tempTarget) { Remove-Item -LiteralPath $tempTarget -Force -ErrorAction SilentlyContinue }
                    break
                }
                $failed++
                $log.AppendText("FOUT: $([System.IO.Path]::GetFileName($source)) - origineel behouden`r`n")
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
    if ($script:cancelRequested) { $status.Text = "Geannuleerd. Gelukt: $success | Mislukt: $failed"; [System.Windows.Forms.MessageBox]::Show("De verwerking is gestopt. Voltooide resultaten zijn bewaard; tijdelijke bestanden zijn opgeruimd. Originelen zijn behouden.", "Verwerking gestopt", "OK", "Information") | Out-Null } else { $status.Text = "Klaar. Gelukt: $success | Mislukt: $failed"; [System.Windows.Forms.MessageBox]::Show("Verwerking afgerond.`r`nGelukt: $success`r`nMislukt: $failed`r`n`r`nAlle originele videobestanden zijn behouden.", "Klaar", "OK", "Information") | Out-Null }
})


$copyButton.Add_Click({
    $copySourceFolder = $outBox.Text.Trim()
    if ([string]::IsNullOrWhiteSpace($copySourceFolder) -or -not (Test-Path -LiteralPath $copySourceFolder -PathType Container)) {
        [System.Windows.Forms.MessageBox]::Show("De gekozen uitvoermap bestaat niet. Kies eerst een geldige map.", "Uitvoermap ontbreekt", "OK", "Warning") | Out-Null
        return
    }

    $videoFiles = @(Get-ChildItem -LiteralPath $copySourceFolder -File -Filter "*.mp4" -ErrorAction SilentlyContinue)
    if ($videoFiles.Count -eq 0) {
        [System.Windows.Forms.MessageBox]::Show("Er staan nog geen MP4-video's in:`r`n$copySourceFolder", "Geen video's gevonden", "OK", "Information") | Out-Null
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
        [System.Windows.Forms.MessageBox]::Show("De aangesloten apparaten konden niet worden gecontroleerd: $($_.Exception.Message)", "USB-detectie", "OK", "Error") | Out-Null
        return
    }

    if ($candidates.Count -eq 0) {
        [System.Windows.Forms.MessageBox]::Show("Geen aangesloten station gevonden met een map VIDEO in de hoofdmap.`r`n`r`nSluit de kristallen bol aan en controleer of de map VIDEO direct op de schijf staat.", "Kristallen bol niet gevonden", "OK", "Warning") | Out-Null
        return
    }

    $selected = $null
    if ($candidates.Count -eq 1) {
        $selected = $candidates[0]
        $answer = [System.Windows.Forms.MessageBox]::Show(
            "Ik heb dit apparaat gevonden:`r`n`r`n$($selected.Label)`r`n`r`nKopiëren naar $($selected.VideoFolder)?",
            "Apparaat gevonden",
            [System.Windows.Forms.MessageBoxButtons]::YesNo,
            [System.Windows.Forms.MessageBoxIcon]::Question
        )
        if ($answer -ne [System.Windows.Forms.DialogResult]::Yes) { return }
    } else {
        $pickForm = New-Object System.Windows.Forms.Form
        $pickForm.Text = "Kies de kristallen bol"
        $pickForm.Size = New-Object System.Drawing.Size(470, 180)
        $pickForm.StartPosition = "CenterParent"
        $pickLabel = New-Object System.Windows.Forms.Label
        $pickLabel.Text = "Er zijn meerdere stations met een map VIDEO gevonden. Kies het juiste apparaat:"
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
        $ok.Text = "Doorgaan"
        $ok.DialogResult = [System.Windows.Forms.DialogResult]::OK
        $ok.Location = New-Object System.Drawing.Point(260, 95)
        $ok.Size = New-Object System.Drawing.Size(85, 30)
        $pickForm.Controls.Add($ok)
        $cancel = New-Object System.Windows.Forms.Button
        $cancel.Text = "Annuleren"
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
        [System.Windows.Forms.MessageBox]::Show("Alle video's staan al op de kristallen bol. Er is niets gekopieerd.", "Alles is al aanwezig", "OK", "Information") | Out-Null
        return
    }

    if (-not (Test-Path -LiteralPath $selected.VideoFolder -PathType Container)) {
        [System.Windows.Forms.MessageBox]::Show("De VIDEO-map is niet meer bereikbaar. Controleer de USB-verbinding en probeer opnieuw.", "Apparaat niet beschikbaar", "OK", "Warning") | Out-Null
        return
    }
    $requiredBytes = [int64](($toCopy | Measure-Object -Property Length -Sum).Sum)
    $freeBytes = Get-FreeBytes -Path $selected.VideoFolder
    if ($freeBytes -ge 0 -and $freeBytes -lt ($requiredBytes + 5MB)) {
        [System.Windows.Forms.MessageBox]::Show(
            "Waarschijnlijk onvoldoende vrije ruimte op de kristallen bol.`r`nNodig: $([math]::Round($requiredBytes / 1MB, 1)) MB`r`nVrij: $([math]::Round($freeBytes / 1MB, 1)) MB`r`n`r`nMaak ruimte vrij of kies minder video's.",
            "Onvoldoende opslagruimte", "OK", "Warning"
        ) | Out-Null
        return
    }

    $confirm = [System.Windows.Forms.MessageBox]::Show(
        "$($toCopy.Count) nieuwe video('s) worden gekopieerd naar:`r`n$($selected.VideoFolder)`r`n`r`nBestaande bestanden blijven staan. Doorgaan?",
        "Kopiëren bevestigen",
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
    $log.AppendText("Kopiëren naar $($selected.VideoFolder)`r`n")
    $copied = 0
    $copyFailed = 0
    $i = 0

    foreach ($file in $toCopy) {
        $i++
        $status.Text = "Kopiëren $i van $($toCopy.Count): $($file.Name)"
        $form.Refresh()
        $destinationFile = Join-Path $selected.VideoFolder $file.Name
        $temporaryCopy = Join-Path $selected.VideoFolder (".$($file.Name).copying")
        try {
            if (-not (Test-Path -LiteralPath $selected.VideoFolder -PathType Container)) {
                throw "De VIDEO-map is niet meer bereikbaar. Is de kristallen bol losgekoppeld?"
            }
            if (Test-Path -LiteralPath $destinationFile) {
                throw "Er bestaat inmiddels al een bestand met deze naam. Het bestaande bestand is niet overschreven."
            }
            if (Test-Path -LiteralPath $temporaryCopy) {
                Remove-Item -LiteralPath $temporaryCopy -Force -ErrorAction Stop
            }
            Copy-Item -LiteralPath $file.FullName -Destination $temporaryCopy -ErrorAction Stop
            if ((Test-Path -LiteralPath $temporaryCopy) -and (Get-Item -LiteralPath $temporaryCopy).Length -eq $file.Length) {
                Move-Item -LiteralPath $temporaryCopy -Destination $destinationFile -ErrorAction Stop
                $copied++
                $log.AppendText("Gekopieerd en gecontroleerd: $($file.Name)`r`n")
            } else {
                throw "Bestandsgrootte wijkt af na kopiëren; het onvolledige bestand wordt verwijderd."
            }
        } catch {
            $copyFailed++
            $log.AppendText("FOUT bij $($file.Name): $($_.Exception.Message)`r`n")
            if (Test-Path -LiteralPath $temporaryCopy) {
                Remove-Item -LiteralPath $temporaryCopy -Force -ErrorAction SilentlyContinue
            }
            if (-not (Test-Path -LiteralPath $selected.VideoFolder -PathType Container)) {
                $log.AppendText("Apparaat niet meer bereikbaar; overige kopieeracties worden gestopt.`r`n")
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
    $status.Text = "Kopiëren klaar. Gelukt: $copied | Mislukt: $copyFailed"
    [System.Windows.Forms.MessageBox]::Show("Kopiëren afgerond.`r`nGelukt: $copied`r`nMislukt: $copyFailed`r`n`r`nBestaande video's zijn niet overschreven.", "Klaar", "OK", "Information") | Out-Null
})

# Gebruik de standaard WinForms-berichtlus voor correcte taakbalkactivering
# en betrouwbaar herstel van het venster na minimaliseren.
$form.ShowInTaskbar = $true
$form.MinimizeBox = $true
$form.ShowIcon = $true
[System.Windows.Forms.Application]::Run($form)
