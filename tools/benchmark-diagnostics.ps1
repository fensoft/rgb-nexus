# Isolated release tests. No production pipes, profile changes, or physical outputs.
param(
    [ValidateRange(1,3600)] [int]$Seconds = 600,
    [switch]$Concurrent,
    [ValidateSet('solid','animated','audio','hidden','absent')]
    [string[]]$Scenarios = @('solid','animated','audio','hidden','absent')
)
$ErrorActionPreference = 'Stop'
if (!$Concurrent -and $Scenarios.Count -gt 1) {
    foreach ($scenario in $Scenarios) {
        & $PSCommandPath -Seconds $Seconds -Scenarios $scenario
    }
    return
}
$previous = @($env:RGB_BENCH,$env:RGB_SECONDS)
$root = (Resolve-Path "$PSScriptRoot/..").Path
Push-Location $root
try {
    $bin = @{}
    cargo test --locked --release -p nexus-studio --no-run --message-format=json |
        ForEach-Object {
            $msg = $_ | ConvertFrom-Json
            if ($msg.reason -eq 'compiler-message') { Write-Verbose $msg.message.rendered }
            if ($msg.executable -and $msg.profile.test) { $bin[$msg.target.name] = $msg.executable }
        }
    if ($LASTEXITCODE -ne 0) { throw 'Test build failed. Run cargo test --release -p nexus-studio for details.' }
    $folder = New-Item -ItemType Directory -Path "target/bench-$([guid]::NewGuid())"
    $runs = foreach ($scenario in $Scenarios) {
        $env:RGB_BENCH = $scenario
        $env:RGB_SECONDS = $Seconds
        $path = Join-Path $folder.FullName $scenario
        $studio = Start-Process -FilePath $bin['nexus-studio'] -ArgumentList 'benchmark_studio --ignored --nocapture' -WindowStyle Hidden -PassThru -RedirectStandardOutput "$path.studio" -RedirectStandardError "$path.studio.err"
        [pscustomobject]@{name=$scenario; path=$path; studio=$studio}
    }
    Start-Sleep -Seconds 4
    $samples = @(for ($n=0; $n -le $Seconds; $n++) {
        if ($n -gt 0) { Start-Sleep -Milliseconds ([Math]::Max(1,1000*$n-$timer.ElapsedMilliseconds)) }
        else { $timer = [Diagnostics.Stopwatch]::StartNew() }
        foreach ($run in $runs) {
            $p = $run.studio
            $p.Refresh()
            if ($p.HasExited) { throw "Early exit: $($run.path).studio (see .err)" }
            [pscustomobject]@{ id=$p.Id; cpu=$p.TotalProcessorTime.TotalSeconds; mib=$p.WorkingSet64/1MB }
        }
    })
    $elapsed = $timer.Elapsed.TotalSeconds
    foreach ($run in $runs) {
        $result = [ordered]@{scenario=$run.name; seconds=[Math]::Round($elapsed,2)}
        $p = $run.studio
        if (!$p.WaitForExit(20000)) { throw "Timeout: $($run.path).studio" }
        $log = Get-Content "$($run.path).studio" -Raw
        if ($log -notmatch '1 passed') { throw "Test failed: $($run.path).studio (see .err)" }
        $rows = @($samples | Where-Object id -eq $p.Id)
        $result["studioCPU"] = [Math]::Round(100*($rows[-1].cpu-$rows[0].cpu)/$elapsed,3)
        $result["studioMiB"] = [Math]::Round(($rows | Measure-Object mib -Average).Average,2)
        if ($log -match 'FPS ([\d.]+) ([\d.]+)') { $result.renderFPS=$Matches[1]; $result.sentFPS=$Matches[2] }
        if ($log -match 'WRITES (\d+)') { $result.writeFPS=[Math]::Round([double]$Matches[1]/$Seconds,2) }
        [pscustomobject]$result
    }
} finally {
    $env:RGB_BENCH,$env:RGB_SECONDS = $previous
    Pop-Location
}
