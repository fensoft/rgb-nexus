#Requires -RunAsAdministrator
$native = (Resolve-Path "$PSScriptRoot\..").Path
$ErrorActionPreference = 'Stop'
if (![Environment]::Is64BitProcess) { throw 'Use 64-bit PowerShell' }
$dir = Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'RgbHubChroma'
$user = [Security.Principal.WindowsIdentity]::GetCurrent()
$apps = 'HKLM:\SOFTWARE\WOW6432Node\Razer Chroma SDK\Apps'
$tasks = @('RgbHubBridge','RgbHubStudio')
if ((Test-Path $dir) -or (Get-Service RgbHubChroma -ErrorAction SilentlyContinue) -or
    (Get-ScheduledTask -TaskPath '\' | Where-Object TaskName -In $tasks)) {
    throw 'Existing installation or name conflict. Uninstall RGB Nexus first.'
}
& "$PSScriptRoot\chroma.ps1"
if (!(Test-Path $apps)) { New-Item -Path $apps -Force | Out-Null }
foreach ($file in "$PSScriptRoot\out\RgbHubChroma.dll","$env:windir\System32\RzChromaSDK64.dll",
    "$native\RGB Nexus.exe","$native\RGB Bridge.exe") {
    if (!(Test-Path -LiteralPath $file -PathType Leaf)) { throw "Missing $file" }
}
$previous = (Get-Item $apps).GetValue('Enable')
if ($null -ne $previous -and $previous -isnot [int]) { throw 'Unexpected Chroma Enable registry value type' }
$binary = '"{0}\dotnet.exe" "{0}\RgbHubChroma.dll" {1}' -f $dir,$user.User.Value
New-Item $dir -ItemType Directory | Out-Null
try {
    @{ Enable=$previous; Binary=$binary } | ConvertTo-Json | Set-Content "$dir\installation.json" -Encoding UTF8
    Copy-Item "$PSScriptRoot\out\*" $dir -Force -Recurse
    if ($previous -ne 1) { New-ItemProperty $apps Enable -Value 1 -PropertyType DWord -Force | Out-Null }
    $credential = [pscredential]::new('NT AUTHORITY\LocalService',[securestring]::new())
    New-Service -Name RgbHubChroma -BinaryPathName $binary -Credential $credential -StartupType Automatic -DisplayName 'RGB Nexus Chroma' | Out-Null
    & sc.exe privs RgbHubChroma SeChangeNotifyPrivilege/SeCreateGlobalPrivilege
    if ($LASTEXITCODE) { throw 'Cannot restrict service privileges' }
    & sc.exe failure RgbHubChroma reset= 86400 actions= restart/5000/restart/15000/restart/60000
    if ($LASTEXITCODE) { throw 'Cannot configure service recovery' }
    $principal = New-ScheduledTaskPrincipal -UserId $user.Name -LogonType Interactive -RunLevel Limited
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $user.Name
    $settings = New-ScheduledTaskSettingsSet -ExecutionTimeLimit ([timespan]::Zero) -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew -RestartCount 10 -RestartInterval (New-TimeSpan -Minutes 1)
    foreach ($task in $tasks) {
        $app = $task.Substring(6)
        $action = if ($app -eq "Studio") { New-ScheduledTaskAction -Execute "$native\RGB Nexus.exe" -Argument "--tray" -WorkingDirectory $native } else { New-ScheduledTaskAction -Execute "$native\RGB Bridge.exe" -WorkingDirectory $native }
        Register-ScheduledTask -TaskPath '\' -TaskName $task -Principal $principal -Action $action -Trigger $trigger -Settings $settings | Out-Null
    }
    Start-Service RgbHubChroma
    Start-Sleep -Seconds 2
    if ((Get-Service RgbHubChroma).Status -ne 'Running') { throw 'Broker failed to stay running; check the LocalService log' }
    foreach ($task in $tasks) { Start-ScheduledTask -TaskName $task -TaskPath '\' }
} catch {
    $failure = $_
    & "$PSScriptRoot\uninstall.ps1"
    throw $failure
}
