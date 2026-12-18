# Native Windows measurement. No reads of unrelated processes.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --offline --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Release build failed' }
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = Join-Path $PSScriptRoot 'target\release\aarvak-procedure-probe.exe'
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.EnvironmentVariables.Clear()
    $start.EnvironmentVariables['SystemRoot'] = $env:SystemRoot
    $process = [Diagnostics.Process]::Start($start)
    try {
        $result = $process.StandardOutput.ReadToEndAsync()
        $peak = 0
        while (-not $process.WaitForExit(5)) {
            $process.Refresh()
            if (-not $process.HasExited) {
                $peak = [Math]::Max([long]$peak, $process.PeakWorkingSet64)
            }
        }
        if ($process.ExitCode -ne 0) { throw 'Report verification failed' }
        $result.GetAwaiter().GetResult()
        if ($peak -gt 0) {
            "Sampled peak working set in bytes $peak"
        } else {
            "Peak working set unavailable (no samples)"
        }
    } finally {
        $process.Dispose()
    }
} finally {
    Pop-Location
}
