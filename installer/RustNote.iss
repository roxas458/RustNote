[Setup]
AppId=RustNote
AppName=RustNote
AppVersion=0.1.0
DefaultDirName={autopf}\RustNote
DefaultGroupName=RustNote
OutputDir=..\dist
OutputBaseFilename=RustNote-0.1.0-Windows-x64-Setup
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\rustnote.exe
ChangesAssociations=yes

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
Name: "fileintegration"; Description: "Register RustNote for .txt files and add Open with RustNote"; Flags: unchecked

[Files]
Source: "..\target\release\rustnote.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\RustNote"; Filename: "{app}\rustnote.exe"
Name: "{autodesktop}\RustNote"; Filename: "{app}\rustnote.exe"; Tasks: desktopicon

[Registry]
Root: HKLM; Subkey: "Software\Classes\Applications\rustnote.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "RustNote"; Flags: uninsdeletekey; Tasks: fileintegration
Root: HKLM; Subkey: "Software\Classes\Applications\rustnote.exe\shell\open\command"; ValueType: string; ValueData: """{app}\rustnote.exe"" ""%1"""; Tasks: fileintegration
Root: HKLM; Subkey: "Software\Classes\Applications\rustnote.exe\SupportedTypes"; ValueType: string; ValueName: ".txt"; ValueData: ""; Tasks: fileintegration
Root: HKLM; Subkey: "Software\Classes\*\shell\RustNote"; ValueType: string; ValueData: "Open with RustNote"; Flags: uninsdeletekey; Tasks: fileintegration
Root: HKLM; Subkey: "Software\Classes\*\shell\RustNote\command"; ValueType: string; ValueData: """{app}\rustnote.exe"" ""%1"""; Tasks: fileintegration

[Run]
Filename: "{app}\rustnote.exe"; Description: "Launch RustNote"; Flags: nowait postinstall skipifsilent
