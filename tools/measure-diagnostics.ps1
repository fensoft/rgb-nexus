# Passive Windows baseline. CPU is expressed as a percentage of one logical core.
param(
    [Parameter(Mandatory)][ValidateSet("solid","animated","audio","hidden","absent")] [string]$Scenario,
    [ValidateRange(1,86400)] [int]$Seconds = 600,
    [string]$Studio = "RGB Nexus Studio",
    [string]$Bridge = "RGB Bridge"
)
$ErrorActionPreference = 'Stop'
$processes = @(foreach ($name in $Studio,$Bridge) {
    $match = @(Get-Process -Name $name)
    if ($match.Count -ne 1) { throw "Expected one process named $name" }
    $match[0]
})
function Get-HubSample {
    Invoke-RestMethod -Uri 'http://127.0.0.1:54235/rgbhub/status' -TimeoutSec 3
}
$first = Get-HubSample
$cpu = @($processes | ForEach-Object { $_.CPU })
$clock = [Diagnostics.Stopwatch]::StartNew()
$samples = @(do {
    Start-Sleep -Milliseconds ([Math]::Max(1,[Math]::Min(5000,1000*$Seconds-$clock.ElapsedMilliseconds)))
    foreach ($p in $processes) {
        $p.Refresh()
        if ($p.HasExited) { throw "Process exited: $($p.Id)" }
        [pscustomobject]@{ Id=$p.Id; MiB=$p.WorkingSet64/1MB; Visible=$p.MainWindowHandle -ne 0 }
    }
} while ($clock.Elapsed.TotalSeconds -lt $Seconds))
$elapsed = $clock.Elapsed.TotalSeconds
$last = Get-HubSample
$studioRate = $null
if ($null -ne $first.studioFrames -and $null -ne $last.studioFrames) {
    $studioRate = [Math]::Round(($last.studioFrames-$first.studioFrames)/$elapsed,2)
}
$rates = @(foreach ($device in $last.diagnostics) {
    $prior = $first.diagnostics | Where-Object instance -eq $device.instance
    if ($null -ne $prior.writes -and $null -ne $device.writes) {
        [pscustomobject]@{
            id=$device.id; instance=$device.instance
            writeFPS=[Math]::Round(($device.writes-$prior.writes)/$elapsed,2)
            errors=$device.errors-$prior.errors; replaced=$device.replaced-$prior.replaced
            reconnects=$device.reconnects-$prior.reconnects
        }
    }
})
$stats = for ($i=0; $i -lt $processes.Count; $i++) {
    $p = $processes[$i]
    $rows = @($samples | Where-Object Id -eq $p.Id)
    $rss = $rows | Measure-Object MiB -Average -Maximum
    [pscustomobject]@{
        process=$p.ProcessName; cpuCorePercent=[Math]::Round(100*($p.CPU-$cpu[$i])/$elapsed,3)
        meanMiB=[Math]::Round($rss.Average,2); peakMiB=[Math]::Round($rss.Maximum,2)
        visibleSamples=@($rows | Where-Object Visible).Count; samples=$rows.Count
    }
}
[pscustomobject]@{
    scenario=$Scenario; seconds=[Math]::Round($elapsed,2); os=[Environment]::OSVersion.VersionString
    cpu=(Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0').ProcessorNameString
    cores=[Environment]::ProcessorCount; processes=$stats; initialOutputs=$first.outputs; finalOutputs=$last.outputs
    initialSource=$first.active; finalSource=$last.active; errors=$last.failures-$first.failures
    aggregateWritesPerSecond=[Math]::Round(($last.delivered-$first.delivered)/$elapsed,2)
    studioReceivedFPS=$studioRate; deviceRates=$rates; finalSnapshot=$last.diagnostics
} | ConvertTo-Json -Depth 6
