; LauncherZapretByVoron — Inno Setup script
;
; Compile (from repo root or via build/build.ps1 -Installer):
;   "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" /DMyAppVersion=1.0.0 installer.iss
;
; The installer requires admin: the bypass runs elevated / as a service and
; keeps the WinDivert kernel driver loaded, which locks engine\bin\WinDivert64.sys
; against delete/replace (DeleteFile code 5). Only an elevated context can stop
; the bypass and unload the driver before files are copied. The app itself embeds
; a requireAdministrator manifest and always starts elevated via UAC.

#define MyAppName "LauncherZapretByVoron"
#ifndef MyAppVersion
  #define MyAppVersion "1.0.0"
#endif
#define MyAppExeName "LauncherZapretByVoron.exe"
#define MyAppPublisher "Voron"
#define MyAppURL "https://github.com/Flowseal/zapret-discord-youtube"

[Setup]
AppId={{B7E4A9C2-5D1F-4E8A-9C3B-2F6A1D8E4B75}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
DefaultDirName={localappdata}\Programs\LauncherZapretByVoron
DefaultGroupName=LauncherZapretByVoron
DisableProgramGroupPage=yes
DisableWelcomePage=no
PrivilegesRequired=admin
OutputDir=.
OutputBaseFilename=LauncherZapretByVoron-{#MyAppVersion}-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
SetupIconFile=..\app\icons\icon.ico
WizardImageFile=wizard_large.bmp
WizardSmallImageFile=wizard_small.bmp

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
; dist is assembled by build/build.ps1 (release exe renamed + engine folder)
; restartreplace: if a file is still locked at copy time (e.g. the WinDivert
; kernel driver is loaded by a running bypass), Inno defers the replacement to
; reboot instead of showing a fatal "file in use / access denied" error.
Source: "..\dist\LauncherZapretByVoron\LauncherZapretByVoron.exe"; DestDir: "{app}"; Flags: ignoreversion restartreplace
Source: "..\dist\LauncherZapretByVoron\engine\*"; DestDir: "{app}\engine"; Flags: ignoreversion recursesubdirs createallsubdirs restartreplace

[Icons]
Name: "{group}\LauncherZapretByVoron"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\LauncherZapretByVoron"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
; shellexec: the app embeds a requireAdministrator manifest, so CreateProcess
; would fail with error 740 from a non-elevated installer. ShellExecuteEx
; triggers the UAC prompt instead.
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent shellexec

[Code]
// --- previous-install detection --------------------------------------------
// An existing copy may be registered per-user (HKCU) or per-machine (HKLM, or
// WOW6432Node for a 32-bit view). The privilege model changed between releases,
// so we scan every hive to make sure an upgrade is recognized no matter how the
// old copy was installed.
const
  AppGuid = 'B7E4A9C2-5D1F-4E8A-9C3B-2F6A1D8E4B75';
  UninKey64 = 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\';
  UninKeyWow = 'SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\';
  UninKeyUser = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\';

var
  PrevFound: Boolean;
  PrevDir: string;
  PrevVer: string;
  DirPresetDone: Boolean;
  InfoLabel: TLabel;

// Look up the AppId uninstall key in all hives; return InstallLocation/Version.
function FindPrevByAppId(out Loc, Ver: string): Boolean;
var
  Hives: array[0..2] of Integer;
  Roots: array[0..2] of string;
  i: Integer;
  Key: string;
begin
  Result := False;
  Loc := '';
  Ver := '';
  Hives[0] := HKLM; Roots[0] := UninKey64;
  Hives[1] := HKLM; Roots[1] := UninKeyWow;
  Hives[2] := HKCU; Roots[2] := UninKeyUser;
  Key := '{' + AppGuid + '}_is1';
  for i := 0 to 2 do
    if RegQueryStringValue(Hives[i], Roots[i] + Key, 'InstallLocation', Loc) and (Loc <> '') then
    begin
      RegQueryStringValue(Hives[i], Roots[i] + Key, 'DisplayVersion', Ver);
      Result := True;
      Exit;
    end;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  if CurPageID = wpSelectDir then
  begin
    // Pre-fill the install folder with the detected previous location (once),
    // so the update replaces the existing copy instead of creating a second one.
    if (not DirPresetDone) and PrevFound then
    begin
      WizardForm.DirEdit.Text := PrevDir;
      DirPresetDone := True;
    end;
    // Show the detection result as inline text under the folder field (no modal
    // popup — the user just reads it and clicks Next).
    if InfoLabel = nil then
    begin
      InfoLabel := TLabel.Create(WizardForm);
      InfoLabel.Parent := WizardForm.DirEdit.Parent;
      InfoLabel.AutoSize := True;
      InfoLabel.Font.Size := 9;
    end;
    InfoLabel.Left := WizardForm.DirEdit.Left;
    InfoLabel.Top := WizardForm.DirEdit.Top + WizardForm.DirEdit.Height + 10;
    if PrevFound then
      InfoLabel.Caption := 'Обнаружена установленная копия v' + PrevVer + ' — обновление заменит файлы в указанной папке.'
    else
      InfoLabel.Caption := 'Ранее установленная копия не найдена — будет выполнена чистая установка.';
    InfoLabel.Visible := True;
  end
  else if InfoLabel <> nil then
    InfoLabel.Visible := False;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
  begin
    // Earlier installs may have left a desktop shortcut on the user desktop
    // and/or the All Users desktop (the two differ across privilege models),
    // which showed up as two icons. Remove both here so that once [Icons]
    // recreates the shortcut exactly one remains.
    DeleteFile(ExpandConstant('{commondesktop}\LauncherZapretByVoron.lnk'));
    DeleteFile(ExpandConstant('{userdesktop}\LauncherZapretByVoron.lnk'));
  end;
end;

function InitializeSetup: Boolean;
var
  RC: Integer;
begin
  Result := True;
  DirPresetDone := False;

  // Detect an existing copy. No popup — the result is shown as inline text on
  // the folder-select page (see CurPageChanged).
  PrevFound := FindPrevByAppId(PrevDir, PrevVer);
  if PrevFound then
  begin
    if (Length(PrevDir) > 0) and (PrevDir[Length(PrevDir)] = '\') then
      SetLength(PrevDir, Length(PrevDir) - 1);
    if PrevVer = '' then PrevVer := '?';
  end;

  // Stop everything that locks the engine files before they are overwritten.
  // This installer runs elevated (PrivilegesRequired=admin), so it can kill the
  // bypass processes and stop the services that keep the WinDivert kernel driver
  // loaded — a loaded driver file cannot be deleted/replaced (DeleteFile code 5).
  // restartreplace on [Files] remains as a final safety net.
  Exec('taskkill', '/F /IM winws2.exe', '', SW_HIDE, ewWaitUntilTerminated, RC);
  Exec('taskkill', '/F /IM winws.exe', '', SW_HIDE, ewWaitUntilTerminated, RC);
  Exec('taskkill', '/F /IM LauncherZapretByVoron.exe', '', SW_HIDE, ewWaitUntilTerminated, RC);
  Exec('net', 'stop zapret', '', SW_HIDE, ewWaitUntilTerminated, RC);
  Exec('net', 'stop WinDivert', '', SW_HIDE, ewWaitUntilTerminated, RC);
  Exec('net', 'stop WinDivert14', '', SW_HIDE, ewWaitUntilTerminated, RC);
  Sleep(1500);
end;