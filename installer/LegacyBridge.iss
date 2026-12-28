// Only retire the old helper in this product's previously registered directory.
// Keep it available until a successful install so rollback can restart it.
var
  LegacyBridge: String;

function PreviousBridge: String;
var
  Location: String;
begin
  Result := '';
  if RegQueryStringValue(HKA,
      'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#SetupSetting("AppId")}_is1',
      'InstallLocation', Location) and
      (CompareText(AddBackslash(Location), AddBackslash(ExpandConstant('{app}'))) = 0) then
    Result := ExpandConstant('{app}\RGB Bridge.exe');
end;

procedure RegisterExtraCloseApplicationsResources;
var
  Path: String;
begin
  Path := PreviousBridge;
  if Path <> '' then RegisterExtraCloseApplicationsResource(Path);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then LegacyBridge := PreviousBridge;
  if (CurStep = ssDone) and (LegacyBridge <> '') and FileExists(LegacyBridge) then
    if not DeleteFile(LegacyBridge) then Log('Could not remove legacy RGB Bridge: ' + LegacyBridge);
end;
