#define MyAppName "MomentReel"
#ifndef MyAppVersion
  #define MyAppVersion "3.0.0"
#endif
#define MyAppPublisher "MomentReel"
#define MyAppExeName "MomentReel.exe"

[Setup]
; Same AppId as 1.x, so installing 2.x upgrades an existing installation.
AppId={{A17C8E6B-6D71-4F91-9A2D-2A4B8F61B903}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
; An upgrade moves to the new folder too; [Code] removes the program files from the old one.
DefaultDirName={autopf}\MomentReel
UsePreviousAppDir=no
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
OutputDir=..\output
OutputBaseFilename=MomentReel-Setup-{#MyAppVersion}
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
VersionInfoDescription=Videos, photos and music for TVs, phones and memory balls
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}
SetupIconFile=..\assets\MomentReel.ico
UninstallDisplayIcon={app}\{#MyAppExeName}

[Languages]
Name: "dutch"; MessagesFile: "compiler:Languages\Dutch.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
dutch.DesktopIconTask=Een snelkoppeling op het bureaublad maken
english.DesktopIconTask=Create a desktop shortcut
dutch.ExtraShortcuts=Extra snelkoppelingen:
english.ExtraShortcuts=Additional shortcuts:
dutch.LaunchApp=MomentReel starten
english.LaunchApp=Launch MomentReel

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopIconTask}"; GroupDescription: "{cm:ExtraShortcuts}"; Flags: checkedonce

[InstallDelete]
; Files of the 1.x PowerShell version.
Type: files; Name: "{app}\CrystalBall-VideoConverter.ps1"
Type: files; Name: "{app}\CrystalBall-Launcher.vbs"
Type: files; Name: "{app}\CrystalBall.ico"
Type: files; Name: "{app}\LICENSES\CrystalBall-VideoConverter-MIT.txt"
; Files under earlier names, for an installation in the same folder.
Type: files; Name: "{app}\CrystalBall-VideoConverter.exe"
Type: files; Name: "{app}\MemoryBall.ico"
Type: files; Name: "{app}\LICENSES\MemoryBall-VideoMaker-MIT.txt"
; Shortcuts under the earlier name.
Type: files; Name: "{autoprograms}\Crystal Ball Video Converter.lnk"
Type: files; Name: "{autodesktop}\Crystal Ball Video Converter.lnk"
Type: files; Name: "{autoprograms}\Memory Ball Video Maker.lnk"
Type: files; Name: "{autodesktop}\Memory Ball Video Maker.lnk"

[Files]
Source: "..\publish\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\publish\ffmpeg\*"; DestDir: "{app}\ffmpeg"; Flags: ignoreversion recursesubdirs createallsubdirs
; A new file name, so that Windows does not show a remembered old icon.
Source: "..\assets\MomentReel.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\publish\LICENSES\*"; DestDir: "{app}\LICENSES"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\MomentReel.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\MomentReel.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; Description: "{cm:LaunchApp}"; Flags: postinstall nowait skipifsilent

[Code]
const
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{A17C8E6B-6D71-4F91-9A2D-2A4B8F61B903}_is1';

var
  OldDir: String;

{ Remembers where the earlier version is, before this installation replaces that registration. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  OldDir := '';
  if not RegQueryStringValue(HKLM64, UninstallKey, 'Inno Setup: App Path', OldDir) then
    RegQueryStringValue(HKLM32, UninstallKey, 'Inno Setup: App Path', OldDir);
  Result := '';
end;

{ Removes only the files this program installed; a folder goes only when it is empty. }
procedure RemoveOldProgram(Dir: String);
begin
  DeleteFile(Dir + '\CrystalBall-VideoConverter.exe');
  DeleteFile(Dir + '\CrystalBall-VideoConverter.ps1');
  DeleteFile(Dir + '\CrystalBall-Launcher.vbs');
  DeleteFile(Dir + '\CrystalBall.ico');
  DeleteFile(Dir + '\MemoryBall.ico');
  DeleteFile(Dir + '\MomentReel.exe');
  DeleteFile(Dir + '\MomentReel.ico');
  DeleteFile(Dir + '\ffmpeg\bin\ffmpeg.exe');
  DeleteFile(Dir + '\ffmpeg\bin\ffprobe.exe');
  DeleteFile(Dir + '\LICENSES\GPL-3.0.txt');
  DeleteFile(Dir + '\LICENSES\MemoryBall-VideoMaker-MIT.txt');
  DeleteFile(Dir + '\LICENSES\CrystalBall-VideoConverter-MIT.txt');
  DeleteFile(Dir + '\LICENSES\MomentReel-MIT.txt');
  DeleteFile(Dir + '\LICENSES\Rust-components.txt');
  DeleteFile(Dir + '\LICENSES\FFmpeg-BUILD-NOTICE.txt');
  DeleteFile(Dir + '\unins000.exe');
  DeleteFile(Dir + '\unins000.dat');
  DeleteFile(Dir + '\unins000.msg');
  RemoveDir(Dir + '\ffmpeg\bin');
  RemoveDir(Dir + '\ffmpeg');
  RemoveDir(Dir + '\LICENSES');
  RemoveDir(Dir);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and (OldDir <> '') and
     (CompareText(RemoveBackslashUnlessRoot(OldDir), RemoveBackslashUnlessRoot(ExpandConstant('{app}'))) <> 0) then
    RemoveOldProgram(RemoveBackslashUnlessRoot(OldDir));
end;
