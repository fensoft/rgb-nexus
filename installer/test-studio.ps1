# Run on a clean Windows CI worker: this exercises both Inno Setup and its uninstaller.
$ErrorActionPreference = 'Stop'
$dist = Join-Path $PSScriptRoot '..\dist'
$setup = Get-Item "$dist\RGB-Nexus-Studio-*-windows-x64-setup.exe"
$games = Get-Item "$dist\RGB-Nexus-Studio-*-windows-x64-game-setup.exe"
$zip = Get-Item "$dist\RGB-Nexus-Studio-*-windows-x64-portable.zip"
foreach ($artifact in $setup, $zip, $games) {
    $digest = (Get-FileHash -LiteralPath $artifact.FullName).Hash
    if ((Get-Content -LiteralPath "$($artifact.FullName).sha256") -ne "$digest  $($artifact.Name)") {
        throw "Invalid checksum: $artifact"
    }
}
if ((Get-FileHash $games).Hash -eq (Get-FileHash $setup).Hash) {
    throw 'Expected a separate machine-wide installer with game support'
}

# Verify the privileged installer refuses to target the native application's directory.
# Run the read-only preflight, not the installer: a CI build must not provision the SDK.
$preflight = @('-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'RemoteSigned', '-File', "$PSScriptRoot\upgrade.ps1", 'check')
& powershell.exe @preflight -StudioGames -AppPath "$env:ProgramFiles\RGB Nexus"
if ($LASTEXITCODE -ne 1) { throw 'Studio preflight accepted native directory' }
& powershell.exe @preflight -AppPath "$env:ProgramFiles\RGB Nexus Studio Games"
if ($LASTEXITCODE -ne 1) { throw 'Native preflight accepted Studio directory' }
& powershell.exe @preflight -StudioGames -AppPath "$env:ProgramFiles\RGB Nexus Studio Games"
if ($LASTEXITCODE -ne 0) { throw 'Studio preflight failed on clean runner' }

$work = Join-Path $env:RUNNER_TEMP "Studio smoke $([guid]::NewGuid())"
$portable = Join-Path $work 'Portable'
$installed = Join-Path $work 'Installed'
Expand-Archive -LiteralPath $zip.FullName -DestinationPath $portable
$flags = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
$install = Start-Process $setup.FullName -ArgumentList "$flags /DIR=`"$installed`"" -Wait -PassThru
if ($install.ExitCode) { throw "Setup failed: $($install.ExitCode)" }
try {
    foreach ($name in 'RGB Nexus Studio.exe', 'RGB Bridge.exe', 'assets\AudioSpectrum.html', 'OUTPUTS.md', 'portable.flag') {
        $fromZip = Get-FileHash -LiteralPath (Join-Path $portable $name)
        $fromSetup = Get-FileHash -LiteralPath (Join-Path $installed $name)
        if ($fromZip.Hash -ne $fromSetup.Hash) { throw "Setup and ZIP differ: $name" }
    }
    foreach ($dir in $portable, $installed) {
        $app = Join-Path $dir 'RGB Nexus Studio.exe'
        $check = Start-Process $app -ArgumentList '--self-test' -WorkingDirectory $dir -Wait -PassThru
        if ($check.ExitCode) { throw "Self-test failed: $app ($($check.ExitCode))" }
    }
} finally {
    $uninstall = Start-Process "$installed\unins000.exe" -ArgumentList $flags -Wait -PassThru
    if ($uninstall.ExitCode -or (Test-Path "$installed\RGB Nexus Studio.exe")) { throw 'Uninstall failed' }
}
