#Requires -RunAsAdministrator
param(
    [ValidateSet('check','prepare','finish','resume')][string]$Mode,
    [ValidateSet("RGB Hub","RGB Nexus")][string]$AppFolder="RGB Nexus",
    [string]$AppPath,
    [switch]$StudioGames
)
$ErrorActionPreference='Stop'
$root=[Environment]::GetFolderPath('ProgramFiles')
$dir=Join-Path $root 'RgbHubChroma'
$app = if ($AppPath) { $AppPath } else { Join-Path $root $AppFolder }
$allowedDirs = if ($StudioGames) { "$root\RGB Nexus Studio Games" } else { "$root\RGB Hub", "$root\RGB Nexus" }
$names=@('RgbHubBridge','RgbHubStudio')
$files=@('RGB Bridge.exe','RGB Nexus.exe')
function Start-Hub {
    Start-Service RgbHubChroma
    Start-Sleep 2
    if ((Get-Service RgbHubChroma).Status -ne 'Running') { throw 'Broker failed to start' }
    foreach ($name in $names) { Start-ScheduledTask -TaskPath '\' -TaskName $name }
}
function Stop-Hub {
    foreach ($name in 'RgbHubStudio','RgbHubBridge') { Stop-ScheduledTask -TaskPath '\' -TaskName $name }
    Stop-Service RgbHubChroma
    Start-Sleep 1
}
try {
    # Both full editions use the same service, pipes and scheduled task names.
    # Check the installer AND existing task destinations before stopping anything.
    if ($app -notin $allowedDirs) { throw 'Unexpected installation directory for this edition' }
    foreach ($path in $app,$dir) {
        if ((Test-Path -LiteralPath $path) -and (Get-Item -LiteralPath $path).LinkType) { throw 'Unexpected installation link' }
    }
    $service=Get-CimInstance Win32_Service -Filter "Name='RgbHubChroma'"
    $tasks=@(Get-ScheduledTask -TaskPath '\' | Where-Object TaskName -In $names | Sort-Object TaskName)
    if (!$service -and !$tasks.Count -and !(Test-Path $dir)) {
        if ($Mode -notin 'prepare','check') { throw 'No existing installation' }
        if ($StudioGames -and (Test-Path -LiteralPath $app) -and (Get-ChildItem -LiteralPath $app -Force)) {
            throw 'Unexpected files in the Studio Games directory'
        }
        exit 0
    }
    $user=[Security.Principal.WindowsIdentity]::GetCurrent()
    $binary='"{0}\dotnet.exe" "{0}\RgbHubChroma.dll" {1}' -f $dir,$user.User.Value
    $record=Get-Content -LiteralPath "$dir\installation.json" -Raw | ConvertFrom-Json
    if ($record.Binary -ne $binary -or $service.PathName -ne $binary -or
        $service.StartName -ne 'NT AUTHORITY\LocalService' -or $tasks.Count -ne 2) { throw 'Unrecognized broker or task registration' }
    $original=@()
    for ($i=0;$i -lt 2;$i++) {
        $t=$tasks[$i]
        $owner=$t.Principal.UserId
        if ($owner -notlike 'S-1-*') { $owner=([Security.Principal.NTAccount]::new($owner)).Translate([Security.Principal.SecurityIdentifier]).Value }
        $allowedNames=@($files[$i])
        if ($i -eq 1 -and !$StudioGames) { $allowedNames+='RGB Hub.exe' }
        if ($owner -ne $user.User.Value -or $t.Principal.RunLevel -ne 'Limited' -or
            @($t.Actions).Count -ne 1 -or (Split-Path $t.Actions.Execute -Leaf) -notin $allowedNames) { throw 'Unexpected task owner or action' }
        if ((Split-Path $t.Actions.Execute -Parent) -notin $allowedDirs) { throw 'Broker belongs to another edition' }
        $original+=$t.Actions[0]
    }
    if ((Split-Path $original[0].Execute) -ne (Split-Path $original[1].Execute)) { throw 'Inconsistent RGB Nexus task paths' }
    switch ($Mode) {
        'check' { exit 10 }
        'prepare' {
            try { Stop-Hub } catch { Start-Hub; throw }
            exit 10
        }
        'resume' { Start-Hub }
        'finish' {
            try {
                for ($i=0;$i -lt 2;$i++) {
                    $params=@{Execute=(Join-Path $app $files[$i]);WorkingDirectory=$app}
                    if ($i -eq 1) { $params.Argument='--tray' }
                    Set-ScheduledTask -TaskPath '\' -TaskName $names[$i] -Action (New-ScheduledTaskAction @params) | Out-Null
                }
                Start-Hub
            } catch {
                $failure=$_
                Stop-Hub
                for ($i=0;$i -lt 2;$i++) {
                    Set-ScheduledTask -TaskPath '\' -TaskName $names[$i] -Action $original[$i] | Out-Null
                }
                throw $failure
            }
        }
    }
} catch {
    Write-Error $_ -ErrorAction Continue
    exit 1
}
exit 0
