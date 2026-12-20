; Omowser — instalador por usuario para Inno Setup 6.
; La versión se recibe siempre con /DAppVersion=<versión>; no repetirla aquí.

#ifndef AppVersion
  #error AppVersion no está definido; compila con ISCC /DAppVersion=<version>
#endif

#define AppName "Omowser"
#define AppPublisher "elpedrito95"

[Setup]
AppId={{48001023-fc86-4aa7-8393-5c3d6fbce748}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppCopyright=Copyright (c) elpedrito95
DefaultDirName={localappdata}\Programs\Omowser
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
RestartApplications=no
OutputDir=..\dist
OutputBaseFilename=Omowser-Setup-{#AppVersion}
SetupIconFile=..\assets\omowser.ico
UninstallDisplayIcon={app}\omowser.exe
UninstallDisplayName={#AppName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
VersionInfoCompany={#AppPublisher}
VersionInfoDescription=Instalador de Omowser
VersionInfoProductName={#AppName}
VersionInfoVersion={#AppVersion}
VersionInfoProductVersion={#AppVersion}

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
Name: "desktopicon"; Description: "Crear un acceso directo en el escritorio"; GroupDescription: "Opciones adicionales:"; Flags: unchecked

[Files]
Source: "..\target\release\omowser.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "installed.marker"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Omowser"; Filename: "{app}\omowser.exe"; WorkingDir: "{app}"; IconFilename: "{app}\omowser.exe"; AppUserModelID: "elpedrito95.Omowser"
Name: "{autodesktop}\Omowser"; Filename: "{app}\omowser.exe"; WorkingDir: "{app}"; IconFilename: "{app}\omowser.exe"; AppUserModelID: "elpedrito95.Omowser"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\omowser.exe"; ValueType: string; ValueName: ""; ValueData: "{app}\omowser.exe"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\omowser.exe"; ValueType: string; ValueName: "Path"; ValueData: "{app}"

[Run]
Filename: "{app}\omowser.exe"; WorkingDir: "{app}"; Description: "Ejecutar Omowser"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: filesandordirs; Name: "{app}"

[Code]
const
  WebView2ClientKey = 'Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function WebView2VersionPresent(Root: Integer): Boolean;
var
  Version: String;
begin
  Version := '';
  Result := RegQueryStringValue(Root, WebView2ClientKey, 'pv', Version);
  if Result then
  begin
    Version := Trim(Version);
    Result := (Version <> '') and (Version <> '0.0.0.0');
  end;
end;

function IsWebView2Installed(): Boolean;
begin
  Result := WebView2VersionPresent(HKLM64) or
            WebView2VersionPresent(HKLM32) or
            WebView2VersionPresent(HKCU64) or
            WebView2VersionPresent(HKCU32);
end;

function InitializeSetup(): Boolean;
begin
  Result := IsWebView2Installed();
  if not Result then
  begin
    MsgBox('Omowser necesita Microsoft Edge WebView2 Runtime para funcionar.' + #13#10#13#10 +
      'Instálalo con el instalador oficial:' + #13#10 +
      'https://developer.microsoft.com/microsoft-edge/webview2/' + #13#10#13#10 +
      'Después vuelve a ejecutar este instalador.', mbError, MB_OK);
  end;
end;

function TryDeleteDataDir(const DataDir: String): Boolean;
var
  Attempt: Integer;
begin
  for Attempt := 1 to 10 do
  begin
    if DelTree(DataDir, True, True, True) then
    begin
      Result := True;
      Exit;
    end;
    Sleep(300);
  end;
  Result := not DirExists(DataDir);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    DataDir := ExpandConstant('{localappdata}\Omowser');
    if DirExists(DataDir) then
    begin
      if MsgBox('¿Quieres eliminar también los datos de Omowser?' + #13#10#13#10 +
        'Se borrarán los marcadores, la configuración, la lista de bloqueo, la página de inicio y el perfil de WebView2 en:' + #13#10 +
        DataDir + #13#10#13#10 +
        'Si eliges No, los datos se conservarán para una reinstalación posterior.',
        mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      begin
        if not TryDeleteDataDir(DataDir) then
        begin
          MsgBox('No se pudieron eliminar todos los datos de Omowser en:' + #13#10 +
            DataDir + #13#10#13#10 +
            'Cierra Omowser y los procesos de WebView2 que los estén usando y elimina la carpeta manualmente.',
            mbError, MB_OK);
        end;
      end;
    end;
  end;
end;
