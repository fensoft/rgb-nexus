#ifndef AppVersion
  #error AppVersion must be supplied by build.ps1
#endif
#ifndef StudioPayload
  #error StudioPayload must be supplied by build.ps1
#endif

[Setup]
AppId=RgbHub.SlintStudio
AppName=RGB Nexus Studio
AppVersion={#AppVersion}
VersionInfoVersion={#AppVersion}
DefaultDirName={localappdata}\Programs\RGB Nexus Studio
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
SetupIconFile=..\assets\windows\studio.ico
UninstallDisplayIcon={app}\RGB Nexus Studio.exe
OutputDir=..\dist
OutputBaseFilename=RGB-Nexus-Studio-{#AppVersion}-windows-x64-setup
Compression=lzma2/normal
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
SetupMutex=RgbHub.SlintStudio.Setup

[Files]
Source: "{#StudioPayload}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{userprograms}\RGB Nexus Studio"; Filename: "{app}\RGB Nexus Studio.exe"; WorkingDir: "{app}"

[Code]
#include "LegacyBridge.iss"
