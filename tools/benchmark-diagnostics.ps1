# Isolated release tests. No production pipes, profile changes, or physical outputs.
[CmdletBinding(DefaultParameterSetName='Scenario')]
param(
    [ValidateRange(1,3600)] [int]$Seconds = 600,
    [switch]$Concurrent,
    [Parameter(ParameterSetName='Scenario')]
    [ValidateSet('solid','animated','audio','hidden','absent')]
    [string[]]$Scenarios = @('solid','animated','audio','hidden','absent'),
    [Parameter(Mandatory,ParameterSetName='Effect')]
    [ValidatePattern('^[a-z0-9-]+$')]
    [string[]]$Effects
)
$ErrorActionPreference = 'Stop'
$casesToRun = if ($Effects) {
    $Effects | ForEach-Object { "effect-$($_.ToLowerInvariant())" }
} else { $Scenarios }
if (!('NexusBenchCycles' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class NexusBenchCycles {
    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool QueryProcessCycleTime(IntPtr process, out ulong cycles);
    public static ulong Read(IntPtr process) {
        ulong cycles;
        if (!QueryProcessCycleTime(process, out cycles))
            throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
        return cycles;
    }
}
'@
}
function Measure-StudioBatch([string[]]$Cases) {
    $folder = New-Item -ItemType Directory -Path "target/bench-$([guid]::NewGuid())"
    $runs = foreach ($scenario in $Cases) {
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
            [pscustomobject]@{
                id=$p.Id; cpu=$p.TotalProcessorTime.TotalSeconds; mib=$p.WorkingSet64/1MB
                cycles=[NexusBenchCycles]::Read($p.Handle); time=$timer.Elapsed.TotalSeconds
            }
        }
    })
    foreach ($run in $runs) {
        $p = $run.studio
        if (!$p.WaitForExit(20000)) { throw "Timeout: $($run.path).studio" }
        $log = Get-Content "$($run.path).studio" -Raw
        if ($log -notmatch '1 passed') { throw "Test failed: $($run.path).studio (see .err)" }
        $rows = @($samples | Where-Object id -eq $p.Id)
        $elapsed = $rows[-1].time - $rows[0].time
        $result = [ordered]@{scenario=$run.name; seconds=[Math]::Round($elapsed,4)}
        $result.cycles = $rows[-1].cycles - $rows[0].cycles
        $result.cyclesPerSecond = [Math]::Round($result.cycles / $elapsed)
        $result.peakSampleMiB = [Math]::Round(($rows | Measure-Object mib -Maximum).Maximum,2)
        $result["studioCPU"] = [Math]::Round(100*($rows[-1].cpu-$rows[0].cpu)/$elapsed,3)
        $result["studioMiB"] = [Math]::Round(($rows | Measure-Object mib -Average).Average,2)
        if ($log -match 'FPS ([\d.]+) ([\d.]+)') { $result.renderFPS=$Matches[1]; $result.sentFPS=$Matches[2] }
        if ($log -match 'WRITES (\d+)') { $result.writeFPS=[Math]::Round([double]$Matches[1]/$Seconds,2) }
        [pscustomobject]$result
    }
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
    if ($Concurrent) {
        Measure-StudioBatch $casesToRun
    } else {
        foreach ($scenario in $casesToRun) { Measure-StudioBatch $scenario }
    }
} finally {
    $env:RGB_BENCH,$env:RGB_SECONDS = $previous
    Pop-Location
}
