[CmdletBinding()]
param(
    [ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [string]$Compiler
)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    if (!$Version) {
        $manifest = Get-Content Cargo.toml -Raw
        if ($manifest -notmatch '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"') { throw 'Missing package version' }
        $Version = $Matches[1]
    }
    if (!$Compiler) {
        $tools = New-Item -ItemType Directory -Force target/packaging
        $exe = Join-Path $tools.FullName 'inno.exe'
        $dest = Join-Path $tools.FullName 'inno'
        $url = 'https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe'
        if (!(Test-Path $exe)) { Invoke-WebRequest $url -UseBasicParsing -OutFile $exe }
        if ((Get-FileHash $exe).Hash -ne '8A5A6711C3766A6E5FB74F280BA0E3551E719CE94538D901FDBD1F8F9920B3F0') {
            throw 'Unexpected Inno Setup checksum'
        }
        $argsInno = '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /CURRENTUSER /PORTABLE=1 /DIR="{0}"' -f $dest
        $process = Start-Process $exe -ArgumentList $argsInno -WindowStyle Hidden -Wait -PassThru
        if ($process.ExitCode) { throw 'Compiler extraction failed' }
        $Compiler = Join-Path $dest 'ISCC.exe'
    }
    & cargo test --release --locked
    if ($LASTEXITCODE) { throw 'Rust tests failed' }
    & cargo build --release --locked --bin studio --bin bridge
    if ($LASTEXITCODE) { throw 'Rust build failed' }
    & "$PWD\service\build.ps1"
    foreach ($row in (Get-Content assets/catalogs/lightscripts.json -Raw -Encoding UTF8 | ConvertFrom-Json).effects) {
        if ($row.local -and (Get-FileHash -LiteralPath "assets\$($row.local)").Hash -ne $row.sha256) {
            throw "Bundled effect missing or changed: $($row.local)"
        }
    }
    & $Compiler /Qp "/DAppVersion=$Version" "$PSScriptRoot\RgbHub.iss"
    if ($LASTEXITCODE) { throw 'Installer compilation failed' }
    $setup = Get-Item "dist\RGB-Nexus-$Version-windows-x64-setup.exe"
    $hash = (Get-FileHash $setup.FullName).Hash.ToLowerInvariant()
    "$hash  $($setup.Name)" | Set-Content "$($setup.FullName).sha256" -Encoding ASCII
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    Add-Type -AssemblyName System.IO.Compression
    $portable = Join-Path $PWD "dist\RGB-Nexus-$Version-windows-x64-portable.zip"
    $tmp = "$portable.$([guid]::NewGuid()).tmp"
    $zip = [IO.Compression.ZipFile]::Open($tmp, [IO.Compression.ZipArchiveMode]::Create)
    try {
        $items = @{'RGB Nexus.exe'='target/release/studio.exe'; 'RGB Bridge.exe'='target/release/bridge.exe'; 'OUTPUTS.md'='docs/OUTPUTS.md'}
        foreach ($row in (Get-Content assets/catalogs/lightscripts.json -Raw -Encoding UTF8 | ConvertFrom-Json).effects) {
            if ($row.local) { $items["assets/$($row.local)"] = "assets/$($row.local)" }
        }
        foreach ($item in $items.GetEnumerator()) {
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,(Join-Path $PWD $item.Value),$item.Key.Replace('\','/'))
        }
        [void]$zip.CreateEntry('portable.flag')
    } finally { $zip.Dispose() }
    Move-Item -LiteralPath $tmp -Destination $portable -Force
    "$((Get-FileHash $portable).Hash.ToLowerInvariant())  $(Split-Path $portable -Leaf)" | Set-Content "$portable.sha256" -Encoding ASCII
    Write-Host "Built $portable"
    Write-Host "Built $($setup.FullName) ($($setup.Length) bytes)"
} finally {
    Pop-Location
}
