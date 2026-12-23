#ifndef AppVersion
  #error AppVersion must be supplied by build.ps1
#endif
#ifdef StudioGames
  #define ProductName "RGB Nexus Studio Games"
  #define ProductId "RgbHub.SlintStudio.Games"
  #define OutputName "RGB-Nexus-Studio-" + AppVersion + "-windows-x64-game-setup"
  #define StudioBinary "..\studio\target\release\nexus-studio.exe"
  #define EditionArgs " -StudioGames"
#else
  #define ProductName "RGB Nexus"
  #define ProductId "RgbHub.Desktop"
  #define OutputName "RGB-Nexus-" + AppVersion + "-windows-x64-setup"
  #define StudioBinary "..\target\release\studio.exe"
  #define EditionArgs ""
#endif

[Setup]
AppId={#ProductId}
AppName={#ProductName}
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\{#ProductName}
DisableDirPage=yes
UsePreviousAppDir=yes
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\assets\windows\studio.ico
UninstallDisplayIcon={app}\RGB Nexus.exe
OutputDir=..\dist
OutputBaseFilename={#OutputName}
Compression=lzma2/normal
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
SetupLogging=yes
SetupMutex=RgbHub.Desktop.Setup

[Files]
Source: "..\docs\OUTPUTS.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "upgrade.ps1"; Flags: dontcopy
Source: "upgrade.ps1"; DestDir: "{app}\service"; Flags: ignoreversion
Source: "..\service\out\*"; DestDir: "{autopf}\RgbHubChroma"; Flags: recursesubdirs ignoreversion uninsneveruninstall; Check: Upgrading
; The broker schedules the same filenames in the selected edition's own directory.
Source: "{#StudioBinary}"; DestDir: "{app}"; DestName: "RGB Nexus.exe"; Flags: ignoreversion
Source: "..\target\release\bridge.exe"; DestDir: "{app}"; DestName: "RGB Bridge.exe"; Flags: ignoreversion
Source: "..\assets\AudioSpectrum.html"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\service\chroma.ps1"; DestDir: "{app}\service"; Flags: ignoreversion
Source: "..\service\out\*"; DestDir: "{app}\service\out"; Flags: recursesubdirs ignoreversion deleteafterinstall; Check: FreshInstall
Source: "..\service\uninstall.ps1"; DestDir: "{app}\service"; Flags: ignoreversion
; Run only once, after all files have been extracted, while rollback is possible.
Source: "..\service\install.ps1"; DestDir: "{app}\service"; Flags: ignoreversion; AfterInstall: InstallBroker

[Icons]
Name: "{commonprograms}\{#ProductName}"; Filename: "{app}\RGB Nexus.exe"; WorkingDir: "{app}"

[Code]
var
  Existing, Stopped: Boolean;

function Upgrading: Boolean;
begin
  Result := Existing;
end;

function FreshInstall: Boolean;
begin
  Result := not Existing;
end;

function UpgradeStep(Mode: String): Integer;
var
  Code: Integer;
  ScriptDir: String;
begin
  Result := -1;
  if IsUninstaller then ScriptDir := ExpandConstant('{app}\service')
  else ScriptDir := ExpandConstant('{tmp}');
  if ExecAndLogOutput(ExpandConstant('{sysnative}\WindowsPowerShell\v1.0\powershell.exe'),
      '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
      ScriptDir + '\upgrade.ps1" ' + Mode + '{#EditionArgs} -AppPath "' + ExpandConstant('{app}') + '"', ScriptDir,
      SW_HIDE, ewWaitUntilTerminated, Code, nil) then Result := Code;
  Log(Format('RGB Nexus %s: %d', [Mode, Result]));
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  if Stopped then Exit;
  ExtractTemporaryFile('upgrade.ps1');
  Code := UpgradeStep('prepare');
  Existing := Code = 10;
  Stopped := Existing;
  if (Code <> 0) and not Existing then
    Result := 'Cannot verify ownership of the RGB Nexus broker. Only one edition with game integration can be installed. For side-by-side use, choose the per-user Studio installer.';
end;

procedure DeinitializeSetup;
begin
  if Stopped then UpgradeStep('resume');
end;

function RunBrokerScript(Name: String): Boolean;
var
  Code: Integer;
  Params: String;
begin
  Params := '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
    ExpandConstant('{app}\service\') + Name + '.ps1"';
  Result := Exec(ExpandConstant('{sysnative}\WindowsPowerShell\v1.0\powershell.exe'),
    Params, ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
end;

procedure InstallBroker;
begin
  if Existing then begin
    if UpgradeStep('finish') <> 0 then
      RaiseException('RGB Nexus upgrade failed. Restoring the previous installation.');
    Stopped := False;
  end else if not RunBrokerScript('install') then
    RaiseException('RGB Nexus service setup failed. Check your internet connection, Razer SDK signature and existing RGB Nexus tasks.');
end;

function InitializeUninstall: Boolean;
begin
  Result := UpgradeStep('check') = 10;
  if not Result then
    SuppressibleMsgBox('Cannot verify that the broker and tasks belong to this edition. Nothing was removed.', mbError, MB_OK, IDOK);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if Step = usUninstall then
    if not RunBrokerScript('uninstall') then
      RaiseException('Could not remove the RGB Nexus service. Check the installation record and service permissions.');
end;


procedure CurStepChanged(Step: TSetupStep);
begin
  if (Step = ssDone) and Existing and (ExtractFileName(ExpandConstant('{app}')) = 'RGB Hub') then begin
    DeleteFile(ExpandConstant('{commonprograms}\RGB Hub.lnk'));
    DeleteFile(ExpandConstant('{app}\RGB Hub.exe'));
  end;
end;
