; Inno Setup script for Any Video Downloader.
; The GitHub workflow passes in: AppVersion, Arch (x64 or x86), StageDir (folder holding the files to install).
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef Arch
  #define Arch "x64"
#endif
#ifndef StageDir
  #define StageDir "..\stage"
#endif
#define AppName "Any Video Downloader"
#define AppExe  "any_video_downloader.exe"

[Setup]
AppId={{8F3A2C1E-5B7D-4E96-A1C4-2D9E6B0F7A53}
AppName={#AppName}
AppVersion={#AppVersion}
DefaultDirName={autopf}\{#AppName}
DisableProgramGroupPage=yes
; Page 1: Terms & Conditions (must be accepted to continue)
LicenseFile=TERMS.txt
; Page 2: install location (the user can change it)
DisableDirPage=no
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#AppExe}
OutputBaseFilename=AnyVideoDownloader-Setup-{#Arch}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; Installs just for you by default (no admin popup), so the app's "Update yt-dlp" button
; can write to its own folder. The user can still choose "all users" in a dialog.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
#if Arch == "x64"
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif

[Tasks]
; Page 3: checkboxes for shortcuts
Name: "desktopicon"; Description: "Create a &desktop shortcut"; GroupDescription: "Shortcuts:"; Flags: unchecked
Name: "startmenu";   Description: "Create a &Start Menu entry"; GroupDescription: "Shortcuts:"

[Files]
Source: "{#StageDir}\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\yt-dlp.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\ffmpeg.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#StageDir}\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: startmenu
Name: "{autodesktop}\{#AppName}";  Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExe}"; Description: "Launch {#AppName}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; yt-dlp's self-update can leave extra files behind; remove the whole folder on uninstall.
Type: filesandordirs; Name: "{app}"
