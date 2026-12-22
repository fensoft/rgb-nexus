#Requires -RunAsAdministrator
$ErrorActionPreference = 'Stop'
if (![Environment]::Is64BitProcess) { throw 'Use 64-bit PowerShell' }
$dir = Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'RgbHubChroma'
if (!(Test-Path "$dir\installation.json")) { throw 'Installation record not found' }
$record = Get-Content "$dir\installation.json" -Raw -Encoding UTF8 | ConvertFrom-Json
$service = Get-CimInstance Win32_Service -Filter "Name='RgbHubChroma'"
if ($service -and $service.PathName -ne $record.Binary) { throw 'Unexpected service image; refusing removal' }
foreach ($task in 'RgbHubStudio','RgbHubBridge') {
    if (Get-ScheduledTask -TaskPath '\' -TaskName $task -ErrorAction SilentlyContinue) {
        Stop-ScheduledTask -TaskPath '\' -TaskName $task
        Unregister-ScheduledTask -TaskPath '\' -TaskName $task -Confirm:$false
    }
}
if ($service) {
    Stop-Service RgbHubChroma
    & sc.exe delete RgbHubChroma
    if ($LASTEXITCODE) { throw 'Service removal failed' }
}
$apps = 'HKLM:\SOFTWARE\WOW6432Node\Razer Chroma SDK\Apps'
if ($record.Enable -ne 1 -and (Get-Item $apps).GetValue('Enable') -eq 1) {
    if ($null -eq $record.Enable) { Remove-ItemProperty $apps Enable }
    else { Set-ItemProperty $apps Enable -Value ([int]$record.Enable) }
}
if ((Get-Item -LiteralPath $dir).LinkType -or (Split-Path $dir -Leaf) -ne 'RgbHubChroma') { throw 'Unexpected installation directory' }
Remove-Item -LiteralPath $dir -Force -Recurse
