[CmdletBinding()]
param(
    [ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [string]$Compiler,
    [switch]$Studio,
    [switch]$GameIntegration
)
$ErrorActionPreference = 'Stop'
function Write-SetupChecksum([string]$Path) {
    $setup = Get-Item -LiteralPath $Path
    $hash = (Get-FileHash $setup.FullName).Hash.ToLowerInvariant()
    "$hash  $($setup.Name)" | Set-Content "$($setup.FullName).sha256" -Encoding ASCII
    Write-Host "Built $($setup.FullName) ($($setup.Length) bytes)"
}
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $name = if ($Studio) { 'RGB Nexus Studio' } else { 'RGB Nexus' }
    $manifestPath = if ($Studio) { 'studio/Cargo.toml' } else { 'Cargo.toml' }
    if (!$Version) {
        $manifest = Get-Content $manifestPath -Raw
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
    if ($Studio) {
        & cargo test --release --locked --bin bridge
        if ($LASTEXITCODE) { throw 'Bridge tests failed' }
        & cargo build --release --locked --bin bridge --target-dir target
        if ($LASTEXITCODE) { throw 'Bridge build failed' }
        & cargo test --release --locked --manifest-path $manifestPath --target-dir studio/target
        if ($LASTEXITCODE) { throw 'Studio tests failed' }
        & cargo build --release --locked --manifest-path $manifestPath --bin nexus-studio --target-dir studio/target
        if ($LASTEXITCODE) { throw 'Studio build failed' }
        $binary = 'studio/target/release/nexus-studio.exe'
        $check = Start-Process $binary -ArgumentList '--self-test' -Wait -PassThru
        if ($check.ExitCode) { throw 'Studio self-test failed' }
    } else {
        & cargo test --release --locked
        if ($LASTEXITCODE) { throw 'Rust tests failed' }
        & cargo build --release --locked --bin studio --bin bridge
        if ($LASTEXITCODE) { throw 'Rust build failed' }
        & "$PWD\service\build.ps1"
        $binary = 'target/release/studio.exe'
    }
    $items = @{"$name.exe"=$binary; 'RGB Bridge.exe'='target/release/bridge.exe'; 'OUTPUTS.md'='docs/OUTPUTS.md'}
    foreach ($row in (Get-Content assets/catalogs/lightscripts.json -Raw -Encoding UTF8 | ConvertFrom-Json).effects) {
        if ($row.local) {
            if ((Get-FileHash -LiteralPath "assets\$($row.local)").Hash -ne $row.sha256) {
                throw "Bundled effect missing or changed: $($row.local)"
            }
            $items["assets/$($row.local)"] = "assets/$($row.local)"
        }
    }
    $dist = New-Item -ItemType Directory -Force dist
    $base = Join-Path $dist.FullName "$($name.Replace(' ','-'))-$Version-windows-x64"
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    Add-Type -AssemblyName System.IO.Compression
    $portable = "$base-portable.zip"
    $tmp = "$portable.$([guid]::NewGuid()).tmp"
    $zip = [IO.Compression.ZipFile]::Open($tmp, [IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($item in $items.GetEnumerator()) {
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,(Join-Path $PWD $item.Value),$item.Key.Replace('\','/'))
        }
        [void]$zip.CreateEntry('portable.flag')
    } finally { $zip.Dispose() }
    Move-Item -LiteralPath $tmp -Destination $portable -Force
    "$((Get-FileHash $portable).Hash.ToLowerInvariant())  $(Split-Path $portable -Leaf)" | Set-Content "$portable.sha256" -Encoding ASCII
    Write-Host "Built $portable"
    if ($Studio) {
        # Install exactly the portable payload. Do not register or replace the native broker or tasks.
        $stage = Join-Path $PWD "target/packaging/studio-$([guid]::NewGuid())"
        try {
            [IO.Compression.ZipFile]::ExtractToDirectory($portable, $stage)
            & $Compiler /Qp "/DAppVersion=$Version" "/DStudioPayload=$stage" "$PSScriptRoot\Studio.iss"
        } finally {
            if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
        }
    } else {
        & $Compiler /Qp "/DAppVersion=$Version" "$PSScriptRoot\RgbHub.iss"
    }
    if ($LASTEXITCODE) { throw 'Installer compilation failed' }
    Write-SetupChecksum "$base-setup.exe"
    if ($Studio -and $GameIntegration) {
        & "$PWD\service\build.ps1"
        & $Compiler /Qp "/DAppVersion=$Version" /DStudioGames "$PSScriptRoot\RgbHub.iss"
        if ($LASTEXITCODE) { throw 'Studio game installer compilation failed' }
        Write-SetupChecksum "$base-game-setup.exe"
    }
} finally {
    Pop-Location
}
