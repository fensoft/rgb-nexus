#ifndef AppVersion
  #error AppVersion must be supplied by build.ps1
#endif

[Setup]
AppId=RgbHub.Desktop
AppName=RGB Nexus
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\RGB Nexus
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
OutputBaseFilename=RGB-Nexus-{#AppVersion}-windows-x64-setup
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
Source: "..\service\out\*"; DestDir: "{autopf}\RgbHubChroma"; Flags: recursesubdirs ignoreversion uninsneveruninstall; Check: Upgrading
Source: "..\target\release\studio.exe"; DestDir: "{app}"; DestName: "RGB Nexus.exe"; Flags: ignoreversion
Source: "..\target\release\bridge.exe"; DestDir: "{app}"; DestName: "RGB Bridge.exe"; Flags: ignoreversion
Source: "..\assets\AudioSpectrum.html"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\service\chroma.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\service\out\*"; DestDir: "{app}\service\out"; Flags: recursesubdirs ignoreversion deleteafterinstall; Check: FreshInstall
Source: "..\service\uninstall.ps1"; DestDir: "{app}\service"; Flags: ignoreversion
; Run only once, after all files have been extracted, while rollback is possible.
Source: "..\service\install.ps1"; DestDir: "{app}\service"; Flags: ignoreversion; AfterInstall: InstallBroker

[Icons]
Name: "{commonprograms}\RGB Nexus"; Filename: "{app}\RGB Nexus.exe"; WorkingDir: "{app}"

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
begin
  Result := -1;
  if ExecAndLogOutput(ExpandConstant('{sysnative}\WindowsPowerShell\v1.0\powershell.exe'),
      '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
      ExpandConstant('{tmp}\upgrade.ps1') + '" '  + Mode + ' -AppFolder "' + ExtractFileName(ExpandConstant('{app}')) + '"', ExpandConstant('{tmp}'),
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
    Result := 'Could not verify or stop RGB Nexus. See the RGB Nexus prepare entry in the Setup Log in %TEMP%.';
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
