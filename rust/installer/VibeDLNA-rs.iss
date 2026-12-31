; Instalador de VibeDLNA nativo (Rust + Slint).
;
; Identidad propia y carpeta propia para convivir con el instalador de WinForms
; mientras dure la migracion. El actualizador nativo espera este nombre de
; salida: VibeDLNA-rs-Setup-<version>.exe.
; La licencia del proyecto es GPL-3.0-only (texto en LICENSE, en la raiz).

#define MyAppName "VibeDLNA nativo"
#ifndef MyAppVersion
#define MyAppVersion "0.1.1"
#endif
#define MyAppPublisher "VibeDLNA"
#define MyAppExeName "vibedlna.exe"
#define MyStageDir "..\..\artifacts\rust-release"

[Setup]
AppId={{C7E4B0F2-4D5A-4E8B-9A3C-1F6D2B7E9C44}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\VibeDLNA-rs
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
OutputBaseFilename=VibeDLNA-rs-Setup-{#MyAppVersion}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\vibedlna-app\assets\app.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
CloseApplications=yes
LicenseFile=..\..\LICENSE
VersionInfoVersion={#MyAppVersion}
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=VibeDLNA nativo (Rust + Slint)
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el escritorio"; GroupDescription: "Accesos directos:"; Flags: unchecked

[Files]
Source: "{#MyStageDir}\vibedlna.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\LEEME.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\TERCEROS.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\OFL-Chivo.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#MyStageDir}\OFL-ChivoMono.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Desinstalar {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{userdesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Abrir {#MyAppName}"; Flags: nowait postinstall skipifsilent
