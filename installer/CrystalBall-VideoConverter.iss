#define MyAppName "Crystal Ball Video Converter"
#define MyAppVersion "1.0.8"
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
SetupIconFile=..\assets\CrystalBall.ico
UninstallDisplayIcon={app}\CrystalBall.ico

[Languages]
Name: "dutch"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
dutch.DesktopIconTask=Een snelkoppeling op het bureaublad maken
english.DesktopIconTask=Create a desktop shortcut
dutch.ExtraShortcuts=Extra snelkoppelingen:
english.ExtraShortcuts=Additional shortcuts:
dutch.LaunchApp=Crystal Ball Video Converter starten
english.LaunchApp=Launch Crystal Ball Video Converter

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIconTask}"; GroupDescription: "{cm:ExtraShortcuts}"; Flags: checkedonce

[Files]
Source: "..\publish\CrystalBall-VideoConverter.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\publish\CrystalBall.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\\publish\\CrystalBall-Launcher.vbs"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\publish\ffmpeg\*"; DestDir: "{app}\ffmpeg"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\publish\LICENSES\*"; DestDir: "{app}\LICENSES"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{sys}\wscript.exe"; Parameters: """{app}\CrystalBall-Launcher.vbs"""; WorkingDir: "{app}"; IconFilename: "{app}\CrystalBall.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{sys}\wscript.exe"; Parameters: """{app}\CrystalBall-Launcher.vbs"""; WorkingDir: "{app}"; IconFilename: "{app}\CrystalBall.ico"; Tasks: desktopicon

[Run]
Filename: "{sys}\wscript.exe"; Parameters: """{app}\CrystalBall-Launcher.vbs"""; WorkingDir: "{app}"; Description: "{cm:LaunchApp}"; Flags: postinstall nowait skipifsilent
