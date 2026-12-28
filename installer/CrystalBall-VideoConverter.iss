#define MyAppName "Memory Ball Video Maker"
#ifndef MyAppVersion
  #define MyAppVersion "2.2.2"
#endif
#define MyAppPublisher "Memory Ball Video Maker"
#define MyAppExeName "CrystalBall-VideoConverter.exe"

[Setup]
; Same AppId as 1.x, so installing 2.x upgrades an existing installation.
AppId={{A17C8E6B-6D71-4F91-9A2D-2A4B8F61B903}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\CrystalBallVideoConverter
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
OutputDir=..\output
; The in-app updater of every version looks for this file name.
OutputBaseFilename=CrystalBall-Video-Converter-Setup-{#MyAppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
; Makes Windows reload icons after installing.
ChangesAssociations=yes
RestartApplications=no
VersionInfoVersion={#MyAppVersion}
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=Videos, photos and music for memory balls and other screens
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}
SetupIconFile=..\assets\CrystalBall.ico
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "dutch"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
dutch.DesktopIconTask=Een snelkoppeling op het bureaublad maken
english.DesktopIconTask=Create a desktop shortcut
dutch.ExtraShortcuts=Extra snelkoppelingen:
english.ExtraShortcuts=Additional shortcuts:
dutch.LaunchApp=Memory Ball Video Maker starten
english.LaunchApp=Launch Memory Ball Video Maker

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIconTask}"; GroupDescription: "{cm:ExtraShortcuts}"; Flags: checkedonce

[InstallDelete]
; Files of the 1.x PowerShell version.
Type: files; Name: "{app}\CrystalBall-VideoConverter.ps1"
Type: files; Name: "{app}\CrystalBall-Launcher.vbs"
Type: files; Name: "{app}\CrystalBall.ico"
; Shortcuts under the earlier name.
Type: files; Name: "{autoprograms}\Crystal Ball Video Converter.lnk"
Type: files; Name: "{autodesktop}\Crystal Ball Video Converter.lnk"

[Files]
Source: "..\publish\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\publish\ffmpeg\*"; DestDir: "{app}\ffmpeg"; Flags: ignoreversion recursesubdirs createallsubdirs
; A new file name, so that Windows does not show a remembered old icon.
Source: "..\assets\CrystalBall.ico"; DestDir: "{app}"; DestName: "MemoryBall.ico"; Flags: ignoreversion
Source: "..\publish\LICENSES\*"; DestDir: "{app}\LICENSES"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\MemoryBall.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\MemoryBall.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Description: "{cm:LaunchApp}"; Flags: postinstall nowait skipifsilent
