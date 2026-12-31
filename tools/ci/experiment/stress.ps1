# The change that came right before a virtual machine froze, over and over
# (never merged): endpoint 0 to MAT and back, with a tone playing, the state
# read and the driver's ring opened in between. Says where it is as it goes, so
# a runner that stops tells how far it came.
param([Parameter(Mandatory)] [string] $SsrLive, [int] $Times = 200)
$ErrorActionPreference = 'Stop'
$ci = Split-Path $PSScriptRoot
. (Join-Path $ci 'endpoints.ps1')
$SsrLive = (Resolve-Path $SsrLive).Path
$out = (New-Item -ItemType Directory -Force (Join-Path $env:RUNNER_TEMP 'stress')).FullName
$id = @(Get-SpatialEndpoints | Where-Object { $_.endpoint -eq 0 })[0].id
foreach ($role in 'console', 'multimedia') { & $SsrLive host set-default --role $role --id $id 2>&1 | Select-Object -Last 1 }
# Five seconds of a tone, played again by a program of its own whenever it ends.
$tone = Join-Path $out 'tone.wav'
$rate = 48000; $frames = $rate * 5
$writer = New-Object IO.BinaryWriter ([IO.File]::Create($tone))
$writer.Write([Text.Encoding]::ASCII.GetBytes('RIFF')); $writer.Write([int](36 + $frames * 4)); $writer.Write([Text.Encoding]::ASCII.GetBytes('WAVEfmt '))
$writer.Write([int]16); $writer.Write([int16]1); $writer.Write([int16]2); $writer.Write([int]$rate); $writer.Write([int]($rate * 4)); $writer.Write([int16]4); $writer.Write([int16]16)
$writer.Write([Text.Encoding]::ASCII.GetBytes('data')); $writer.Write([int]($frames * 4))
for ($i = 0; $i -lt $frames; $i++) { $v = [int16](3000 * [Math]::Sin(2 * [Math]::PI * 440 * $i / $rate)); $writer.Write($v); $writer.Write($v) }
$writer.Dispose()
$player = Start-Process powershell.exe -PassThru -NoNewWindow -ArgumentList '-NoProfile', '-NonInteractive', '-Command', "while (`$true) { try { (New-Object Media.SoundPlayer '$tone').PlaySync() } catch { Start-Sleep -Milliseconds 200 } }"
$clock = [Diagnostics.Stopwatch]::StartNew()
$slowest = 0; $silent = 0; $data = 0; $failed = @()
for ($n = 1; $n -le $Times; $n++) {
    $one = [Diagnostics.Stopwatch]::StartNew()
    $null = & (Join-Path $ci 'device-format.ps1') -Endpoint 0 -Set mat21-profile4 -Plain
    $row = @((& $SsrLive host formats | ConvertFrom-Json).endpoints | Where-Object { $_.endpoint -eq 0 })[0]
    if ($row.silent) { $silent++ }
    & $SsrLive host restore-format --endpoint 0 *> (Join-Path $out 'restore.txt')
    if ($LASTEXITCODE) { $failed += "$n`: $(Get-Content -Raw (Join-Path $out 'restore.txt'))" }
    & $SsrLive record --out (Join-Path $out 'r.ssrdump') --seconds 1 *> (Join-Path $out 'record.txt')
    if (-not $LASTEXITCODE) { $data++ }
    $slowest = [Math]::Max($slowest, $one.Elapsed.TotalSeconds)
    if ($n % 10 -eq 0) { Write-Host ('{0} times in {1:N0} s; silent {2}, sound back within a second {3}, restore failed {4}, slowest {5:N1} s' -f $n, $clock.Elapsed.TotalSeconds, $silent, $data, $failed.Count, $slowest) }
}
Stop-Process -Id $player.Id -Force
Get-WinEvent -FilterHashtable @{ LogName = 'System'; Level = 1, 2; StartTime = (Get-Date).AddMinutes(-30) } -ErrorAction SilentlyContinue | Select-Object -First 10 TimeCreated, ProviderName, Id | Format-Table | Out-String | Write-Host
if ($failed) { throw "restore-format failed: $($failed[0..2] -join '; ')" }
if (-not $silent) { throw 'the format never became the silent one: nothing was tested' }
