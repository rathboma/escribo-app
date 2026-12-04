; Inno Setup script for the Windows installer. bin/package-windows.sh runs it:
;   iscc /DVersion=1.2.3 /DExe=<escribo.exe> /DOutputDir=<dist> escribo.iss
; It installs per user by default (no admin prompt), or for everyone if the
; user picks that in the wizard.

#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef Exe
  #define Exe "..\..\target\release\escribo.exe"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

[Setup]
; Never change AppId: Windows matches upgrades and the uninstaller by it.
AppId={{6F0B1D52-8C3E-4E57-9B1A-3C1E2A6D7F40}
AppName=escribo
AppVersion={#Version}
AppVerName=escribo {#Version}
AppPublisher=escribo
AppPublisherURL=https://escriboapp.com
AppSupportURL=https://escriboapp.com
DefaultDirName={autopf}\escribo
DefaultGroupName=escribo
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir={#OutputDir}
OutputBaseFilename=escribo-{#Version}-windows-installer
SetupIconFile=..\..\build\icon.ico
UninstallDisplayIcon={app}\escribo.exe
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#Exe}"; DestDir: "{app}"; DestName: "escribo.exe"; Flags: ignoreversion
Source: "..\..\build\icon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\escribo"; Filename: "{app}\escribo.exe"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\escribo"; Filename: "{app}\escribo.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\escribo.exe"; Description: "{cm:LaunchProgram,escribo}"; Flags: nowait postinstall skipifsilent
