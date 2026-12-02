; Inno Setup script for WOR Workbench.
; Built by .github/workflows/release.yml after the portable bundle is staged.

[Setup]
AppId={{8E1B7C2A-4D3F-4A9B-9C61-5F2D7E8A1B30}
AppName=WOR Workbench
AppVersion=0.1.1
AppPublisher=WOR
DefaultDirName={localappdata}\Programs\WOR Workbench
PrivilegesRequired=lowest
DefaultGroupName=WOR Workbench
DisableProgramGroupPage=yes
OutputDir=..\dist
OutputBaseFilename=WOR-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayName=WOR Workbench
UninstallDisplayIcon={app}\wor-desktop.exe

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"

[Files]
Source: "..\dist\wor\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\WOR Workbench"; Filename: "{app}\wor-desktop.exe"
Name: "{group}\WOR Server"; Filename: "{app}\wor-server.exe"
Name: "{autodesktop}\WOR Workbench"; Filename: "{app}\wor-desktop.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\wor-desktop.exe"; Description: "Launch WOR Workbench"; Flags: nowait postinstall skipifsilent
