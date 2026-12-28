#Requires -RunAsAdministrator
param(
    [ValidateSet('check','prepare','finish','resume')][string]$Mode,
    [Parameter(Mandatory=$true)][string]$AppPath
)
$ErrorActionPreference='Stop'
$root=[Environment]::GetFolderPath('ProgramFiles')
$dir=Join-Path $root 'RgbHubChroma'
$app = Join-Path $root 'RGB Nexus Studio Games'
$names=@('RgbHubBridge','RgbHubStudio')
$files=@{RgbHubBridge='RGB Bridge.exe'; RgbHubStudio='RGB Nexus.exe'}
function Start-Hub([switch]$StudioOnly) {
    Start-Service RgbHubChroma
    Start-Sleep 2
    if ((Get-Service RgbHubChroma).Status -ne 'Running') { throw 'Broker failed to start' }
    if ($legacy -and !$StudioOnly) { Start-ScheduledTask -TaskPath '\' -TaskName RgbHubBridge }
    Start-ScheduledTask -TaskPath '\' -TaskName RgbHubStudio
}
function Stop-Hub {
    Stop-ScheduledTask -TaskPath '\' -TaskName RgbHubStudio
    if ($legacy) { Stop-ScheduledTask -TaskPath '\' -TaskName RgbHubBridge }
    Stop-Service RgbHubChroma
    Start-Sleep 1
}
try {
    # Check the installer AND existing task destinations before stopping anything.
    if ($AppPath -ne $app) { throw 'Unexpected Studio Games installation directory' }
    foreach ($path in $app,$dir) {
        if ((Test-Path -LiteralPath $path) -and (Get-Item -LiteralPath $path).LinkType) { throw 'Unexpected installation link' }
    }
    $service=Get-CimInstance Win32_Service -Filter "Name='RgbHubChroma'"
    $tasks=@(Get-ScheduledTask -TaskPath '\' | Where-Object TaskName -In $names | Sort-Object TaskName)
    if (!$service -and !$tasks.Count -and !(Test-Path $dir)) {
        if ($Mode -notin 'prepare','check') { throw 'No existing installation' }
        if ((Test-Path -LiteralPath $app) -and (Get-ChildItem -LiteralPath $app -Force)) {
            throw 'Unexpected files in the Studio Games directory'
        }
        exit 0
    }
    $user=[Security.Principal.WindowsIdentity]::GetCurrent()
    $binary='"{0}\dotnet.exe" "{0}\RgbHubChroma.dll" {1}' -f $dir,$user.User.Value
    $record=Get-Content -LiteralPath "$dir\installation.json" -Raw | ConvertFrom-Json
    if ($record.Binary -ne $binary -or $service.PathName -ne $binary -or
        $service.StartName -ne 'NT AUTHORITY\LocalService' -or $tasks.TaskName -notcontains 'RgbHubStudio' -or $tasks.Count -gt 2) { throw 'Unrecognized broker or task registration' }
    $legacy = $tasks.TaskName -contains 'RgbHubBridge'
    foreach ($t in $tasks) {
        $owner=$t.Principal.UserId
        if ($owner -notlike 'S-1-*') { $owner=([Security.Principal.NTAccount]::new($owner)).Translate([Security.Principal.SecurityIdentifier]).Value }
        if ($owner -ne $user.User.Value -or $t.Principal.RunLevel -ne 'Limited' -or
            @($t.Actions).Count -ne 1 -or (Split-Path $t.Actions.Execute -Leaf) -ne $files[$t.TaskName]) { throw 'Unexpected task owner or action' }
        if ((Split-Path $t.Actions.Execute -Parent) -ne $app) { throw 'Broker belongs to another installation' }
        if ($t.TaskName -eq 'RgbHubStudio') { $original = $t.Actions[0] }
    }
    switch ($Mode) {
        'check' { exit 10 }
        'prepare' {
            try { Stop-Hub } catch { Start-Hub; throw }
            exit 10
        }
        'resume' { Start-Hub }
        'finish' {
            try {
                $action = New-ScheduledTaskAction -Execute (Join-Path $app 'RGB Nexus.exe') -WorkingDirectory $app -Argument '--tray'
                Set-ScheduledTask -TaskPath '\' -TaskName RgbHubStudio -Action $action | Out-Null
                Start-Hub -StudioOnly
                # Last fallible operation: until this succeeds, rollback can
                # restart both verified tasks with their original executables.
                if ($legacy) {
                    Unregister-ScheduledTask -TaskPath '\' -TaskName RgbHubBridge -Confirm:$false
                }
            } catch {
                $failure=$_
                Stop-Hub
                Set-ScheduledTask -TaskPath '\' -TaskName RgbHubStudio -Action $original | Out-Null
                throw $failure
            }
        }
    }
} catch {
    Write-Error $_ -ErrorAction Continue
    exit 1
}
exit 0
