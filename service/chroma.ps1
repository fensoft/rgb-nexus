param([switch]$Cleanup,[switch]$CheckDownload)
$ErrorActionPreference = 'Stop'
if (![Environment]::Is64BitProcess) { throw '64-bit PowerShell required' }
$target = "$env:windir\System32\RzChromaSDK64.dll"
$hash = '7AB56EA40C67450F81772CD35C3DAE8E36FC2CA43110A2D8294DCAC4B2E364E7'
function Assert-RazerSignature($file) {
    $sig = Get-AuthenticodeSignature -LiteralPath $file
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch '^CN=Razer USA Ltd\.,') {
        throw "Invalid Razer signature: $file"
    }
}
if ($Cleanup) {
    Assert-RazerSignature $target
    if ((Get-Service RgbHubChroma).Status -ne 'Running') { throw 'RGB Nexus broker not running' }
    $names = @{
        'Razer Chroma SDK Diagnostic Service'='RzDiagnosticService.exe'
        'Razer Chroma SDK Server'='RzSDKServer.exe'
        'Razer Chroma SDK Service'='RzSDKService.exe'
    }
    $backup = Join-Path $env:ProgramFiles ("RgbHubChroma\backup-" + (Get-Date -Format yyyyMMdd-HHmmss))
    $remove = @()
    foreach ($name in $names.Keys) {
        $svc = Get-Service -Name $name -ErrorAction SilentlyContinue
        if (!$svc) { continue }
        $key = "SYSTEM\CurrentControlSet\Services\$name"
        $path = (Get-ItemProperty "HKLM:\$key").ImagePath.Trim('"')
        if ($path -ne "${env:ProgramFiles(x86)}\Razer Chroma SDK\bin\$($names[$name])" -or
            $svc.Status -ne 'Stopped' -or $svc.DependentServices.Count) { throw "Conflict: $name" }
        [IO.Directory]::CreateDirectory($backup) | Out-Null
        reg.exe export "HKLM\$key" "$backup\$name.reg" /y
        if ($LASTEXITCODE) { throw "Backup failed: $name" }
        $remove += $name
    }
    foreach ($name in $remove) {
        sc.exe delete $name
        if ($LASTEXITCODE) { throw "Removal failed: $name" }
    }
    return
}
if (!$CheckDownload -and (Test-Path -LiteralPath $target)) {
    Assert-RazerSignature $target
    return
}
$file = Join-Path ([IO.Path]::GetTempPath()) ("rgbhub-" + [guid]::NewGuid() + ".dll")
try {
    $url = 'https://github.com/A1mAssist/OpenSynapse/releases/download/chroma-sdk-4.1.0.10151444/RzChromaSDK64.dll'
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile $file -TimeoutSec 60
    if ((Get-FileHash $file).Hash -ne $hash) { throw 'Unexpected SDK digest' }
    Assert-RazerSignature $file
    if ($CheckDownload) { return }
    # Validate the exact bytes again across the elevation boundary; never replace an existing DLL.
    $install = {
        $ErrorActionPreference = 'Stop'
        $bytes = [IO.File]::ReadAllBytes($source)
        $digest = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($bytes)).Replace('-','')
        if ($digest -ne '7AB56EA40C67450F81772CD35C3DAE8E36FC2CA43110A2D8294DCAC4B2E364E7') { throw 'Digest mismatch' }
        $dest = "$env:windir\System32\RzChromaSDK64.dll"
        $stream = [IO.File]::Open($dest,'CreateNew','Write','None')
        try { $stream.Write($bytes,0,$bytes.Length) } finally { $stream.Dispose() }
    }
    $code = '$source=''' + $file.Replace("'","''") + ''';' + $install.ToString()
    $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($code))
    $child = Start-Process "$PSHOME\powershell.exe" -Verb RunAs -WindowStyle Hidden -ArgumentList "-NoProfile -NonInteractive -EncodedCommand $encoded" -Wait -PassThru
    if ($child.ExitCode) { throw 'SDK installation failed' }
    Assert-RazerSignature $target
} finally {
    if (Test-Path -LiteralPath $file) { Remove-Item -LiteralPath $file }
}
