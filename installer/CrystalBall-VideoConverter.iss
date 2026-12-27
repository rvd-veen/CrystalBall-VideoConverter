#define MyAppName "Crystal Ball Video Converter"
#define MyAppVersion "1.0.2"
#define MyAppPublisher "Crystal Ball Video Converter"
#define MyAppExeName "CrystalBall-VideoConverter.ps1"

[Setup]
AppId={{A17C8E6B-6D71-4F91-9A2D-2A4B8F61B903}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\CrystalBallVideoConverter
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
OutputDir=..\output
OutputBaseFilename=CrystalBall-Video-Converter-Setup-{#MyAppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
ArchitecturesInstallIn64BitMode=x64
CloseApplications=yes
RestartApplications=no
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=Video converter for the 4GB Crystal Ball device
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}

[Languages]
Name: "dutch"; MessagesFile: "compiler:Languages\Dutch.isl"

[Tasks]
Name: "desktopicon"; Description: "Een snelkoppeling op het bureaublad maken"; GroupDescription: "Extra snelkoppelingen:"; Flags: checkedonce

[Files]
Source: "..\publish\CrystalBall-VideoConverter.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\publish\CrystalBall-Launcher.vbs"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\publish\ffmpeg\*"; DestDir: "{app}\ffmpeg"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\publish\LICENSES\*"; DestDir: "{app}\LICENSES"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{sys}\wscript.exe"; Parameters: """{app}\CrystalBall-Launcher.vbs"""; WorkingDir: "{app}"; IconFilename: "{localappdata}\CrystalBallVideoConverter\KristallenBol.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -STA -File ""{app}\{#MyAppExeName}"""; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -STA -File ""{app}\{#MyAppExeName}"""; Description: "Crystal Ball Video Converter starten"; Flags: postinstall nowait skipifsilent
