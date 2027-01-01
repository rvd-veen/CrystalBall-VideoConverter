# End-to-end test on a disposable Windows machine: it installs, upgrades and uninstalls software.
param([Parameter(Mandatory)][string]$Installer, [Parameter(Mandatory)][string]$OldInstaller, [Parameter(Mandatory)][string]$FfmpegDir)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing

$shots = New-Item -ItemType Directory -Force screenshots
$work = New-Item -ItemType Directory -Force (Join-Path $env:RUNNER_TEMP "e2e Jos$([char]0xE9)")
$app = Join-Path $env:ProgramFiles 'MomentReel'
$oldApp = Join-Path $env:ProgramFiles 'CrystalBallVideoConverter'
$exe = Join-Path $app 'MomentReel.exe'
$output = Join-Path ([Environment]::GetFolderPath('MyVideos')) 'MomentReel'
$temp = Join-Path $env:LOCALAPPDATA 'MomentReel\Temp'

function Assert($condition, $message) { if (-not $condition) { throw "FAILED: $message" } else { Write-Host "ok   $message" } }
function Install($setup) {
    $p = Start-Process $setup -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/TASKS=desktopicon' -Wait -PassThru
    Assert ($p.ExitCode -eq 0) "installer $(Split-Path -Leaf $setup) exit code 0"
}
function Screenshot($name) {
    Start-Sleep -Seconds 1
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bitmap = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $bitmap.Save((Join-Path $shots "$name.png")); $g.Dispose(); $bitmap.Dispose()
}
function Window($process) {
    for ($i = 0; $i -lt 100; $i++) {
        $process.Refresh()
        if ($process.HasExited) { throw "application exited with code $($process.ExitCode)" }
        if ($process.MainWindowHandle -ne 0) { return [System.Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle) }
        Start-Sleep -Milliseconds 200
    }
    throw 'no window'
}
function Find($process, $name, $seconds = 20) {
    $condition = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $name)
    $until = (Get-Date).AddSeconds($seconds)
    do {
        $element = (Window $process).FindFirst([System.Windows.Automation.TreeScope]::Descendants, $condition)
        if ($element) { return $element }
        Start-Sleep -Milliseconds 300
    } while ((Get-Date) -lt $until)
    Screenshot "not-found"
    throw "element not found: $name"
}
# Making asks for a confirmation first.
function Make($process) {
    Click $process "Maak video$([char]0x2026)"
    Click $process 'Akkoord, maak video'
}
function Click($process, $name) {
    $element = Find $process $name
    $pattern = $null
    if ($element.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern, [ref]$pattern)) { $pattern.Invoke() }
    else { $element.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle() }
    Start-Sleep -Milliseconds 500
}
function Sample($name, $size, $seconds) {
    $path = Join-Path $work $name
    & "$FfmpegDir\ffmpeg.exe" -loglevel error -y -f lavfi -i "testsrc=size=${size}:rate=25:duration=$seconds" -f lavfi -i "sine=duration=$seconds" -shortest -c:v libx264 -preset ultrafast -c:a aac $path
    if ($LASTEXITCODE -ne 0) { throw "sample $name" }
    return $path
}
function Outputs { @(Get-ChildItem -LiteralPath $output -Filter *.mp4 -ErrorAction SilentlyContinue) }
function TempFiles { @(Get-ChildItem -LiteralPath $temp -Recurse -File -ErrorAction SilentlyContinue) }
function Launch($files, $extra = @(), [switch]$keep) {
    # Each part of this test starts with an empty list, unless it is about keeping it.
    if (-not $keep) { Remove-Item -LiteralPath (Join-Path $env:LOCALAPPDATA 'MomentReel\list.json') -ErrorAction SilentlyContinue }
    $arguments = @($extra) + @($files | ForEach-Object { "`"$_`"" })
    if ($arguments.Count) { Start-Process $exe -ArgumentList $arguments -PassThru } else { Start-Process $exe -PassThru }
}

Write-Host '--- upgrade from 1.0.6'
Install $OldInstaller
Assert (Test-Path "$oldApp\CrystalBall-VideoConverter.ps1") '1.0.6 is installed'
Install $Installer
Assert (Test-Path $exe) 'exe is installed'
Assert (-not (Test-Path $oldApp)) 'old program folder is removed'
Assert (Test-Path "$app\ffmpeg\bin\ffmpeg.exe") 'ffmpeg is installed'
Assert (Test-Path "$app\LICENSES\GPL-3.0.txt") 'licenses are installed'
$entries = @(Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like 'Crystal Ball*' -or $_.DisplayName -like 'Memory Ball*' -or $_.DisplayName -like 'MomentReel*' })
Assert ($entries.Count -eq 1) "one entry in installed programs ($($entries.Count))"
Assert ($entries[0].DisplayName -like 'MomentReel*') 'listed under the new name'
Assert (-not (Test-Path "$env:PUBLIC\Desktop\Crystal Ball Video Converter.lnk")) 'old desktop shortcut is removed'
$shell = New-Object -ComObject WScript.Shell
foreach ($link in "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\MomentReel.lnk", "$env:PUBLIC\Desktop\MomentReel.lnk") {
    Assert ($shell.CreateShortcut($link).TargetPath -eq $exe) "shortcut points to the exe: $link"
}

Write-Host '--- convert and combine through the window'
$a = Sample "een $([char]0xE9).mp4" '640x360' 2
$b = Sample 'twee.mp4' '360x640' 2
$before = (Get-FileHash -LiteralPath $a).Hash
# Without a choice of their own, people get the language of the system.
$settings = Join-Path $env:LOCALAPPDATA 'MomentReel\settings.json'
Remove-Item -LiteralPath $settings -ErrorAction SilentlyContinue
$dutch = (Get-UICulture).TwoLetterISOLanguageName -eq 'nl'
$p = Launch @($a, $b)
Find $p $(if ($dutch) { '+ Voeg toe' } else { '+ Add' }) | Out-Null
$p.CloseMainWindow() | Out-Null
$p.WaitForExit(10000) | Out-Null
# The rest of this test reads the Dutch names, as chosen by the user.
New-Item -ItemType Directory -Force (Split-Path $settings) | Out-Null
Set-Content -LiteralPath $settings -Value '{"language":"nl"}' -Encoding ascii
$p = Launch @($a, $b)
Find $p "+ Voeg toe" | Out-Null
Screenshot '1-nederlands'
# Combining is on by default; turn it off for the first run.
Click $p "Alles in $([char]0xE9)$([char]0xE9)n video"
Make $p
Find $p 'OK' 120 | Out-Null
Screenshot '2-klaar'
Click $p 'OK'
Assert ((Outputs).Count -eq 2) 'two converted videos'
Click $p "Alles in $([char]0xE9)$([char]0xE9)n video"
Make $p
Find $p 'OK' 120 | Out-Null
Click $p 'OK'
Assert ((Outputs).Count -eq 3) 'one combined video added'
foreach ($file in Outputs) {
    $info = & "$FfmpegDir\ffprobe.exe" -v error -select_streams v -show_entries stream=codec_name,width,height,pix_fmt -of csv=p=0 $file.FullName
    Assert ($info -eq 'h264,480,480,yuv420p') "format of $($file.Name): $info"
}
Assert ((Get-FileHash -LiteralPath $a).Hash -eq $before) 'original unchanged'
Assert ((TempFiles).Count -eq 0) 'temp folder empty'

Write-Host '--- photo and video into one video'
$photo = Join-Path $work 'vakantie.jpg'
& "$FfmpegDir\ffmpeg.exe" -loglevel error -y -f lavfi -i 'color=red:size=800x600' -frames:v 1 -update 1 $photo
$p.CloseMainWindow() | Out-Null
$p.WaitForExit(10000) | Out-Null
$before = @(Outputs).Count
$p = Launch @($photo, $a)
Make $p
Find $p 'OK' 120 | Out-Null
Screenshot '2b-fotos'
Click $p 'OK'
Assert (@(Outputs).Count -eq $before + 1) 'photo and video combined'


Click $p 'Geavanceerd'
foreach ($pair in @(@("+ Voeg toe", "Selecteer video's en foto's"), @('Wijzigen', "Kies de map waarin de omgezette video's worden opgeslagen"))) {
    Click $p $pair[0]
    $dialog = Find $p $pair[1]
    Screenshot "dialog-$($pair[0].Substring(0,6))"
    $dialog.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern).Close()
    Start-Sleep -Seconds 1
    Assert (-not $p.HasExited) "dialog opens and closes: $($pair[1])"
}

Write-Host '--- copy to a device (subst drive)'
$device = New-Item -ItemType Directory -Force (Join-Path $work 'device\VIDEO')
Assert (-not (Find $p 'Zet op apparaat').Current.IsEnabled) 'no device: the copy button is greyed out'
subst X: (Split-Path $device)
try {
    Start-Sleep -Seconds 5
    Assert ((Find $p 'Zet op apparaat').Current.IsEnabled) 'device connected: the copy button works'
    Click $p 'Zet op apparaat'
    Click $p 'Ja'
    Find $p 'Ja' | Out-Null
    Screenshot '3-kopieren'
    Click $p 'Ja'
    Find $p 'OK' 60 | Out-Null
    Click $p 'OK'
    Assert (@(Get-ChildItem -LiteralPath $device -Filter *.mp4).Count -eq 4) 'four videos on the device'
    Click $p 'Zet op apparaat'
    Click $p 'Ja'
    Find $p "Alle video's staan al op je memory ball. Er is niets gekopieerd." | Out-Null
    Click $p 'OK'
} finally { subst X: /D }

Write-Host '--- manual update check against GitHub'
Click $p 'Instellingen'
Click $p 'Zoek naar updates'
$version = [regex]::Match((Split-Path $Installer -Leaf), '\d+\.\d+\.\d+').Value
Find $p "Je gebruikt al de nieuwste versie ($version)." 40 | Out-Null
Click $p 'OK'
$p.CloseMainWindow() | Out-Null
Assert ($p.WaitForExit(10000)) 'closes normally when idle'

Write-Host '--- English'
$p = Launch @() @('--lang', 'en')
Find $p 'Select videos and photos' | Out-Null
Screenshot '4-english'
$second = Launch @($a)
Assert ($second.WaitForExit(15000)) 'a second start closes again'
Assert (-not $p.HasExited) 'the first window stays'
Find $p (Split-Path -Leaf $a) | Out-Null
Assert (@(Get-Process MomentReel).Count -eq 1) 'one instance'
$p.CloseMainWindow() | Out-Null
$p.WaitForExit(10000) | Out-Null
$p = Launch @() @('--lang', 'en') -keep
Find $p (Split-Path -Leaf $a) | Out-Null
Assert $true 'the list is back after closing'
$p.CloseMainWindow() | Out-Null
$p.WaitForExit(10000) | Out-Null

Write-Host '--- close during a conversion'
# Long, so that the conversion is surely still running after the two questions.
$long = Sample 'lang.mp4' '1920x1080' 900
$count = (Outputs).Count
$p = Launch @($long)
Make $p
Start-Sleep -Seconds 2
Assert (Get-Process ffmpeg -ErrorAction SilentlyContinue) 'ffmpeg is running'
$p.CloseMainWindow() | Out-Null
Find $p 'Ja' | Out-Null
Screenshot '5-sluiten'
Click $p 'Nee'
Assert (-not $p.HasExited) '"Nee" keeps the app open'
Assert (Get-Process ffmpeg -ErrorAction SilentlyContinue) '"Nee" keeps converting'
$p.CloseMainWindow() | Out-Null
Click $p 'Ja'
Assert ($p.WaitForExit(15000)) '"Ja" closes the app'
Start-Sleep -Seconds 1
Assert (-not (Get-Process ffmpeg -ErrorAction SilentlyContinue)) 'no ffmpeg left'
Assert ((TempFiles).Count -eq 0) 'temp folder empty after close'
Assert ((Outputs).Count -eq $count) 'no partial result in the output folder'

Write-Host '--- application killed during a conversion'
$p = Launch @($long)
Make $p
Start-Sleep -Seconds 2
Assert (Get-Process ffmpeg -ErrorAction SilentlyContinue) 'ffmpeg is running'
Stop-Process -Id $p.Id -Force
Start-Sleep -Seconds 2
Assert (-not (Get-Process ffmpeg -ErrorAction SilentlyContinue)) 'ffmpeg ends with the app'
Assert ((Outputs).Count -eq $count) 'no partial result in the output folder'

Write-Host '--- uninstall'
$u = Start-Process "$app\unins000.exe" -ArgumentList '/VERYSILENT', '/SUPPRESSMSGBOXES' -Wait -PassThru
Start-Sleep -Seconds 3
Assert (-not (Test-Path $exe)) 'exe removed'
Assert ((Outputs).Count -eq $count) 'converted videos are kept'
