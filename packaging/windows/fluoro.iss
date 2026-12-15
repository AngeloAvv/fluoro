; Inno Setup 6.3+ script for the Fluoro installer. Built by tool/package/windows.ps1, which passes:
;   /DAppVersion=0.1.0  /DArch=x64|arm64  /DBundleDir=<staged bundle>  /DOutputDir=<dist>  /DRepoDir=<repo root>
#ifndef AppVersion
  #error AppVersion is required
#endif

[Setup]
AppId={{B6B2C8E0-5D3E-4B5B-9B8C-6F0F0D6A8E21}
AppName=Fluoro
AppVersion={#AppVersion}
AppPublisher=Fluoro contributors
DefaultDirName={autopf}\Fluoro
DefaultGroupName=Fluoro
UninstallDisplayIcon={app}\fluoro.exe
LicenseFile={#RepoDir}\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=fluoro-{#AppVersion}-windows-{#Arch}-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; The installer and the app never need elevation. Only the Flash helper elevates, through UAC, when the user
; presses Flash (ADR 0002). Installing per user is the default; the dialog lets an administrator pick all users.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
#if Arch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif

[Files]
Source: "{#BundleDir}\*"; DestDir: "{app}"; Flags: recursesubdirs createallsubdirs ignoreversion

[Icons]
Name: "{group}\Fluoro"; Filename: "{app}\fluoro.exe"
Name: "{autodesktop}\Fluoro"; Filename: "{app}\fluoro.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Run]
Filename: "{app}\fluoro.exe"; Description: "Launch Fluoro"; Flags: nowait postinstall skipifsilent runasoriginaluser
