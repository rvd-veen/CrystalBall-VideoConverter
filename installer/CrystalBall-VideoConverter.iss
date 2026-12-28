#define MyAppName "Crystal Ball Video Converter"
#ifndef MyAppVersion
  #define MyAppVersion "2.1.1"
#endif
#define MyAppPublisher "Crystal Ball Video Converter"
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
RestartApplications=no
VersionInfoVersion={#MyAppVersion}
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=Video converter for the 4GB Crystal Ball device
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
dutch.LaunchApp=Crystal Ball Video Converter starten
english.LaunchApp=Launch Crystal Ball Video Converter

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIconTask}"; GroupDescription: "{cm:ExtraShortcuts}"; Flags: checkedonce

[InstallDelete]
; Files of the 1.x PowerShell version.
Type: files; Name: "{app}\CrystalBall-VideoConverter.ps1"
Type: files; Name: "{app}\CrystalBall-Launcher.vbs"
Type: files; Name: "{app}\CrystalBall.ico"

[Files]
Source: "..\publish\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\publish\ffmpeg\*"; DestDir: "{app}\ffmpeg"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\publish\LICENSES\*"; DestDir: "{app}\LICENSES"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Description: "{cm:LaunchApp}"; Flags: postinstall nowait skipifsilent
