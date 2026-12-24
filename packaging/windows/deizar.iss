; ------------------------------------------------------------------------------
;+ Authors: 	Ran# <ran.hash@proton.me>
;+ Created: 	2026/12/02 09:11:29.644537
;+ Revised: 	2026/12/24 23:33:52.654552
; ------------------------------------------------------------------------------

; Deizar installer: for all users, into Program Files with administrator rights. The dialog, or /CURRENTUSER,
; installs for this user alone instead, into %LOCALAPPDATA%\Programs\Deizar. An update keeps the mode the copy has.
; Built by build-installer.ps1, which passes /DAppVersion, /DNumericVersion, /DSourceExe,
; /DOutputDir and /DOutputName (the asset name from deizar-asset-name, the one place it is made).

#ifndef AppVersion
  #error AppVersion must be passed: /DAppVersion=X.Y.Z
#endif
#ifndef SourceExe
  #error SourceExe must be passed: /DSourceExe=path\to\deizar.exe
#endif
#ifndef OutputDir
  #error OutputDir must be passed: /DOutputDir=folder
#endif
#ifndef OutputName
  #error OutputName must be passed: /DOutputName=<asset name without .exe>
#endif
; Windows' file version takes only numbers: X.Y.Z without a pre-release suffix.
#ifndef NumericVersion
  #define NumericVersion AppVersion
#endif
; Must equal RUNNING_MUTEX in crates/platform/desktop/src/running_mark.rs; the mutex checked is
; this name, a colon and the install folder (folder_mutex_name there).
#define RunningMutex "deizar-running"
#define AppDisplayName "Deizar"

[Setup]
; Never change: a newer installer upgrades in place, and the app updates this record
; (crates/model/update/src/registration.rs checks the two agree). Inno reads "{{" as one "{".
AppId={{0B2047EA-90ED-41CA-B1E4-A82223F4491A}
AppName={#AppDisplayName}
AppVersion={#AppVersion}
; The plain name: "Deizar version X" would go stale after an in-app update.
AppVerName={#AppDisplayName}
AppPublisher=Breren
AppPublisherURL=https://github.com/Ran-n/deizar
AppSupportURL=https://github.com/Ran-n/deizar/issues
AppUpdatesURL=https://github.com/Ran-n/deizar/releases
; {autopf} is %LOCALAPPDATA%\Programs for a per-user install and Program Files for an all-users one.
DefaultDirName={autopf}\{#AppDisplayName}
DisableProgramGroupPage=yes
DisableDirPage=auto
; For all users, and the dialog says so first. "dialog" has to stay: without it Setup ignores
; UsePreviousPrivileges, which keeps an existing install in its own mode and folder. A per-user copy updating
; itself would then become a second, all-users one.
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
UsePreviousPrivileges=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile=..\..\assets\logo.ico
UninstallDisplayIcon={app}\deizar.exe
UninstallDisplayName={#AppDisplayName}
LicenseFile=..\..\LICENSE
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
; Setup closes a running copy itself (Restart Manager, forced: the window of a running copy is
; not always one Restart Manager asks). RestartApplications=no: Setup never starts the app except
; the [Run] entry below and, for an update, the reopening in [Code].
CloseApplications=force
RestartApplications=no
VersionInfoVersion={#NumericVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Tasks]
; off by default: the desktop shortcut is opt-in
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; The same binary as the portable release, under the plain name.
Source: "{#SourceExe}"; DestDir: "{app}"; DestName: "deizar.exe"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppDisplayName}"; Filename: "{app}\deizar.exe"
Name: "{autodesktop}\{#AppDisplayName}"; Filename: "{app}\deizar.exe"; Tasks: desktopicon

[Run]
; A normal install offers to open the app at the end; a silent one never does. runasoriginaluser:
; an all-users install runs with administrator rights, and the app must not inherit them.
Filename: "{app}\deizar.exe"; Description: "{cm:LaunchProgram,Deizar}"; Flags: nowait postinstall skipifsilent runasoriginaluser

[UninstallDelete]
; What an in-app update set aside, or left from an interrupted one (crates/platform/desktop/src/swap.rs
; and replace.rs): the old program until the next restart, a staged copy, and the write probe.
Type: files; Name: "{app}\deizar.exe.old"
Type: files; Name: "{app}\deizar.exe.new"
Type: files; Name: "{app}\deizar.exe.probe"
; What an administrator's update keeps here (crates/model/update/src/install/setup.rs, reason.rs): the setup it ran,
; which goes at the next restart, its log, its process id, its temporary folder, and why such a run refused.
Type: files; Name: "{app}\deizar-update-setup*"
Type: files; Name: "{app}\deizar-setup.pid"
Type: files; Name: "{app}\deizar-update.reason"
Type: filesandordirs; Name: "{app}\deizar-update-temp"

; Uninstalling removes only what was installed. Settings and logs stay in the user's data folder,
; %APPDATA%\Breren\deizar, which the uninstaller never touches.

[CustomMessages]
english.StillRunning=Deizar is running, here or in another person's session. Quit it, then click OK to go on, or Cancel to stop.
spanish.StillRunning=Deizar está en marcha, aquí o en la sesión de otra persona. Ciérralo y pulsa Aceptar para seguir, o Cancelar para parar.
english.Elsewhere=Deizar is open in another person's session on this computer. Close it there, then try again.
spanish.Elsewhere=Deizar está abierto en la sesión de otra persona en este ordenador. Ciérralo allí y vuelve a intentarlo.

[Code]
// The running mark of a copy in this folder, as the app names it (folder_mutex_name in
// crates/platform/desktop/src/running_mark.rs): a copy running anywhere else doesn't count.
function RunningName(const Folder: String): String;
var
  Path: String;
begin
  Path := Lowercase(Folder);
  StringChangeEx(Path, '\', '/', True);
  // CheckForMutexes takes a comma-separated list.
  StringChangeEx(Path, ',', ';', True);
  while (Length(Path) > 0) and (Path[Length(Path)] = '/') do
    Delete(Path, Length(Path), 1);
  Result := '{#RunningMutex}:' + Path;
end;

// Whether a copy in this folder is open in any session of this computer: the app also holds its mark as Global\,
// since the plain one is seen only in the session of the person who opened it.
function RunningAnywhere(const Folder: String): Boolean;
begin
  Result := CheckForMutexes(RunningName(Folder) + ',Global\' + RunningName(Folder));
end;

// Whether the app's shortcut in Folder (the Start menu's or the desktop's) is spelled as the
// current name. Windows keeps the spelling of a file written over, so Setup renames it.
procedure MatchShortcutName(const Folder: String);
var
  Found: TFindRec;
  OldName: String;
begin
  if not FindFirst(AddBackslash(Folder) + '{#AppDisplayName}.lnk', Found) then
    Exit;
  OldName := Found.Name;
  FindClose(Found);
  // Pascal Script compares strings with case.
  if (OldName <> '{#AppDisplayName}.lnk') and
    not RenameFile(AddBackslash(Folder) + OldName, AddBackslash(Folder) + '{#AppDisplayName}.lnk') then
    Log('A shortcut''s name could not be corrected: ' + OldName);
end;

// The app's own update runs Setup with these (crates/model/update/src/install/setup.rs): /WAITQUIT=<seconds>
// waits for the closing copy to end, /PENDING=<note> names the note to delete when Setup finishes (an administrator's
// update keeps its own, beside the program), and /DIR is the folder the installed copy is in. A reinstall passes none of them.
function SwitchValue(const Name: String): String;
begin
  Result := ExpandConstant('{param:' + Name + '|}');
end;

// Whether Setup may delete Note. One run by an administrator only deletes in the program's own folder: the update
// folder is the user's, and any program of theirs could make a link of it that leads the delete elsewhere. The app
// clears the note there by itself.
function IsOursToDelete(const Note: String): Boolean;
begin
  Result := (Note <> '') and
    (not IsAdmin or (CompareText(ExtractFileDir(Note), RemoveBackslashUnlessRoot(SwitchValue('DIR'))) = 0));
end;

procedure DeleteNote();
var
  Note: String;
begin
  Note := SwitchValue('PENDING');
  if IsOursToDelete(Note) and FileExists(Note) and not DeleteFile(Note) then
    Log('The update''s note could not be deleted: ' + Note);
end;

// Setup closes a running copy itself (CloseApplications), but a copy closing to update is waited for:
// it ends on its own and keeps its last settings. Past the wait, Setup stops before changing anything.
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Seconds, Waited: Integer;
  Folder: String;
begin
  Result := '';
  Folder := ExpandConstant('{app}');
  Seconds := StrToIntDef(SwitchValue('WAITQUIT'), 0);
  Waited := 0;
  while (Waited < Seconds * 4) and CheckForMutexes(RunningName(Folder)) do
  begin
    Sleep(250);
    Waited := Waited + 1;
  end;
  if (Seconds > 0) and CheckForMutexes(RunningName(Folder)) then
  begin
    Result := 'The running copy did not close within ' + IntToStr(Seconds) + ' seconds.';
    Exit;
  end;
  // A closing copy lets go of both its marks within a moment of each other.
  Waited := 0;
  while (Seconds > 0) and (Waited < 20) and RunningAnywhere(Folder) do
  begin
    Sleep(250);
    Waited := Waited + 1;
  end;
  // Setup can close a copy of this session, not one of another person's.
  if RunningAnywhere(Folder) and not CheckForMutexes(RunningName(Folder)) then
    Result := CustomMessage('Elsewhere');
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    MatchShortcutName(ExpandConstant('{autoprograms}'));
    MatchShortcutName(ExpandConstant('{autodesktop}'));
  end
  else if CurStep = ssDone then
    // The note goes only when the install finished: a failed or stopped update leaves it for the app.
    DeleteNote();
end;

// Whose session this is, asked of Windows. Setup is a 32-bit program, so an address fits a Longint.
function WTSQuerySessionInformation(Server: Longint; Session, What: DWORD; var Text: Longint; var Bytes: DWORD): BOOL;
  external 'WTSQuerySessionInformationW@wtsapi32.dll stdcall delayload setuponly';
procedure WTSFreeMemory(Text: Longint);
  external 'WTSFreeMemory@wtsapi32.dll stdcall delayload setuponly';
function CopyText(Into: String; From: Longint; Size: Integer): Longint;
  external 'lstrcpynW@kernel32.dll stdcall setuponly';
function SetEnvironmentVariable(Name, Value: String): BOOL;
  external 'SetEnvironmentVariableW@kernel32.dll stdcall setuponly';

// The session's user (What = 5) or the user's domain (What = 7); empty when Windows doesn't say.
function SessionText(What: DWORD): String;
var
  Text: Longint;
  Bytes: DWORD;
begin
  Result := '';
  if not WTSQuerySessionInformation(0, $FFFFFFFF, What, Text, Bytes) then
    Exit;
  SetLength(Result, Bytes div 2);
  if Length(Result) > 0 then
    CopyText(Result, Text, Length(Result));
  WTSFreeMemory(Text);
  if Pos(#0, Result) > 0 then
    SetLength(Result, Pos(#0, Result) - 1);
end;

// Whether this Setup runs as the person whose session it is in. It doesn't when Windows asked for an administrator's
// password: the app would then open as that administrator, with their rights, on somebody else's desktop.
function IsSessionUser(): Boolean;
begin
  try
    Result := (CompareText(SessionText(5), GetUserNameString) = 0) and
      (CompareText(SessionText(7), GetEnv('USERDOMAIN')) = 0);
  except
    Log('Whose session this is could not be told: ' + GetExceptionMessage);
    Result := False;
  end;
end;

// After the app's own update, finished or not, the app comes back on its own, as a window (Deizar has no
// tray). Nothing reopens after a plain install or reinstall. A copy still running (Setup stopped before
// it closed) is left alone: this program has no single-instance lock, so a second copy would show twice.
procedure DeinitializeSetup();
var
  Folder, ProgramPath: String;
  Code: Integer;
begin
  if SwitchValue('PENDING') = '' then
    Exit;
  // An administrator's: the app that opens next must not take this Setup, in its last moments, for one at work.
  if IsAdmin then
    DeleteNote();
  Folder := SwitchValue('DIR');
  if Folder = '' then
  begin
    Log('The app could not be reopened: no install folder was given.');
    Exit;
  end;
  if CheckForMutexes(RunningName(Folder)) then
  begin
    Log('The app is still running, so it is not reopened.');
    Exit;
  end;
  ProgramPath := AddBackslash(Folder) + 'deizar.exe';
  if not FileExists(ProgramPath) then
  begin
    Log('The app could not be reopened: ' + ProgramPath + ' is missing.');
    Exit;
  end;
  // An all-users setup runs elevated: the app is started through Explorer, which starts it with the
  // user's own rights. Explorer doesn't pass on this setup's environment, so a per-user setup starts
  // the app directly, as the environment it was given (the installer test's scratch settings) needs.
  if IsAdminInstallMode then
  begin
    if not IsSessionUser() then
    begin
      Log('The app is not reopened: this setup runs as another account than the session''s.');
      Exit;
    end;
    // The temporary folder this Setup was given is an administrator's: the app must not take it over, should
    // Explorer not be running yet.
    SetEnvironmentVariable('TMP', ExpandConstant('{localappdata}\Temp'));
    SetEnvironmentVariable('TEMP', ExpandConstant('{localappdata}\Temp'));
    if not Exec(ExpandConstant('{win}\explorer.exe'), '"' + ProgramPath + '"', '', SW_SHOWNORMAL, ewNoWait, Code) then
      Log('The app could not be reopened: ' + SysErrorMessage(Code));
  end
  else if not Exec(ProgramPath, '', '', SW_SHOWNORMAL, ewNoWait, Code) then
    Log('The app could not be reopened: ' + SysErrorMessage(Code));
end;

// Uninstall can't remove a running program, and Restart Manager only helps Setup: ask the user to quit
// first. A silent uninstall stops (exit code 1) rather than leave half the files behind.
function InitializeUninstall(): Boolean;
begin
  Result := True;
  while RunningAnywhere(ExpandConstant('{app}')) do
  begin
    if SuppressibleMsgBox(CustomMessage('StillRunning'), mbError, MB_OKCANCEL, IDCANCEL) = IDCANCEL then
    begin
      Result := False;
      Exit;
    end;
  end;
end;
