# Does on a runner what choosing "Dolby Atmos for home theater" in an output's
# Format list does on Windows 11 build 26300: it sets the MAT device format on
# our endpoint 0 (device-format.ps1) without choosing a spatial sound format,
# plays a tone there, and records what Windows says meanwhile
# (spatial-trace.ps1). On that build the renderer then runs without an encoder
# and no data reaches the driver (docs/testing/test-signed-pc.md, 3); this
# shows whether a runner gets there too, and which events name the reason.
#
#   ./tools/ci/format-list-probe.ps1 -SsrLive target/release/ssr-live.exe -OutDir out
#
# Diagnosis only: what Windows refuses is printed, not failed on. CI only: it
# changes audio settings (the format is reset at the end).
param(
    [Parameter(Mandatory)] [string] $SsrLive,
    [Parameter(Mandatory)] [string] $OutDir,
    # `api` chooses home theater through the public API instead (as
    # spatial-format.ps1 does), to see the two ways side by side.
    # `script` runs -Choose for it (client-vm, where the choice is made on
    # Windows' own screens); it gets -OutDir and prints one line of JSON.
    [ValidateSet('mat21', 'mat21-profile4', 'mat20', 'api', 'script')] [string] $Format = 'mat21',
    [string] $Choose = '',
    # Leaves the format as chosen, for a caller who looks at it and resets it.
    [switch] $KeepFormat
)
$ErrorActionPreference = 'Stop'
$SsrLive = (Resolve-Path $SsrLive).Path
if (($Format -eq 'script') -ne [bool]$Choose) { throw '-Format script and -Choose go together' }
# A person's way through the screens takes longer than a call.
$seconds = if ($Choose) { 118 } else { 30 }
$OutDir = (New-Item -ItemType Directory -Force -Path $OutDir).FullName
. (Join-Path $PSScriptRoot 'endpoints.ps1')
$ours = @(Get-SpatialEndpoints | Where-Object { $_.endpoint -eq 0 })
if ($ours.Count -ne 1) { throw "expected one endpoint 0, found $($ours.Count)" }

# SoundPlayer plays on the default device.
foreach ($role in 'console', 'multimedia') {
    & $SsrLive host set-default --role $role --id $ours[0].id 2>&1 | Select-Object -Last 1 | Write-Host
}

# Ten seconds of a quiet 440 Hz tone, 48 kHz, 16 bit, stereo.
$tone = Join-Path $OutDir 'tone.wav'
$frames = 480000
$writer = New-Object IO.BinaryWriter ([IO.File]::Create($tone))
try {
    $writer.Write([Text.Encoding]::ASCII.GetBytes('RIFF')); $writer.Write([int](36 + $frames * 4))
    $writer.Write([Text.Encoding]::ASCII.GetBytes('WAVEfmt ')); $writer.Write([int]16)
    $writer.Write([int16]1); $writer.Write([int16]2); $writer.Write([int]48000); $writer.Write([int]192000)
    $writer.Write([int16]4); $writer.Write([int16]16)
    $writer.Write([Text.Encoding]::ASCII.GetBytes('data')); $writer.Write([int]($frames * 4))
    # One period is 1200 samples over eleven waves.
    $period = New-Object IO.MemoryStream
    $samples = New-Object IO.BinaryWriter $period
    for ($i = 0; $i -lt 1200; $i++) {
        $value = [int16](3000 * [Math]::Sin(2 * [Math]::PI * 440 * $i / 48000))
        $samples.Write($value); $samples.Write($value)
    }
    $bytes = $period.ToArray()
    for ($i = 0; $i -lt $frames / 1200; $i++) { $writer.Write($bytes) }
} finally { $writer.Dispose() }

$recording = Join-Path $OutDir "format-list-$Format.json"
$said = Join-Path $OutDir 'trace.err'
$trace = Start-Process powershell.exe -PassThru -NoNewWindow -RedirectStandardError $said -RedirectStandardOutput (Join-Path $OutDir 'trace.out') `
    -ArgumentList '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $PSScriptRoot 'spatial-trace.ps1'), '-Seconds', "$seconds", '-Out', $recording
$null = $trace.Handle
$limit = (Get-Date).AddSeconds(90)
while (-not (Select-String -LiteralPath $said -SimpleMatch 'recording for' -Quiet -ErrorAction SilentlyContinue)) {
    if ($trace.HasExited -or (Get-Date) -gt $limit) {
        # It reports what went wrong on its output, as its last line of JSON.
        $output = (Get-Content -LiteralPath $said, (Join-Path $OutDir 'trace.out') -ErrorAction SilentlyContinue) -join ' | '
        throw "spatial-trace.ps1 did not start: $output"
    }
    Start-Sleep -Milliseconds 500
}
$dump = Join-Path $OutDir "format-list-$Format.ssrdump"
$ring = Start-Process $SsrLive -PassThru -NoNewWindow -RedirectStandardError (Join-Path $OutDir 'ring.err') -RedirectStandardOutput (Join-Path $OutDir 'ring.out') `
    -ArgumentList 'record', '--out', $dump, '--seconds', "$($seconds - 6)"
$null = $ring.Handle
Start-Sleep -Seconds 2
$broken = @()
$set = if ($Choose) {
    # In time for the tone and what follows it, or not at all.
    $words = Join-Path $OutDir 'choose.out'
    $choice = Start-Process powershell.exe -PassThru -NoNewWindow -RedirectStandardOutput $words `
        -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $Choose, '-OutDir', $OutDir
    if (-not $choice.WaitForExit(90000)) { $choice.Kill(); $broken += 'the choice took longer than 90 s' }
    Get-Content -Raw -ErrorAction SilentlyContinue $words
} elseif ($Format -eq 'api') {
    powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'spatial-format.ps1') -Endpoint 0 -Set DolbyAtmosForHomeTheater
} else {
    & (Join-Path $PSScriptRoot 'device-format.ps1') -Endpoint 0 -Set $Format
}
Write-Host "set ${Format}: $set"
# What Windows refuses is a finding. A screen that could not be worked is not.
if ($Choose) {
    $words = try { "$set" | ConvertFrom-Json } catch { $null }
    if (-not $words) { $broken += 'the choice said nothing' } elseif ($words.error) { $broken += "the choice: $($words.error)" }
}
Start-Sleep -Seconds 3
# In a process of its own: a stream that never starts must not hold this one.
$player = Start-Process powershell.exe -PassThru -NoNewWindow -ArgumentList '-NoProfile', '-NonInteractive', '-Command', "(New-Object Media.SoundPlayer '$tone').PlaySync()"
if (-not $player.WaitForExit(16000)) { Write-Host 'the player did not end; stopping it'; $player.Kill() }
$null = $ring.WaitForExit(1000 * $seconds)
# That nothing reached the driver is a finding too, and the recorder calls it a
# failure. It happens when the player does not go on to another output.
$nothing = Select-String -LiteralPath (Join-Path $OutDir 'ring.err') -SimpleMatch 'no data arrived' -Quiet -ErrorAction SilentlyContinue
if (-not $ring.HasExited) { $ring.Kill(); $broken += 'the recorder did not end' } elseif ($ring.ExitCode -and -not $nothing) { $broken += "the recorder exited $($ring.ExitCode)" }
if (-not $trace.WaitForExit(1000 * ($seconds + 90))) { $trace.Kill(); throw 'spatial-trace.ps1 did not end' }
# The public API's choice is not undone: home theater came with the format, and
# a caller goes on with it (mat-probe.yml).
if (-not $KeepFormat -and $Format -ne 'api') {
    $reset = & (Join-Path $PSScriptRoot 'device-format.ps1') -Endpoint 0 -Reset
    Write-Host "device-format: $reset"
}
Write-Host "ring: $((Get-Content -ErrorAction SilentlyContinue (Join-Path $OutDir 'ring.out'), (Join-Path $OutDir 'ring.err') | Select-Object -Last 4) -join ' | ')"

$result = Get-Content -Raw -LiteralPath $recording | ConvertFrom-Json
if ($result.error) { throw "spatial-trace.ps1: $($result.error)" }
foreach ($when in 'before', 'after') {
    $zero = @($result.spatial.$when.endpoints | Where-Object { $_.ours -eq 0 })[0]
    Write-Host "${when}: active $($zero.active), default $($zero.default), device format $($zero.device_format | ConvertTo-Json -Compress)"
}
Write-Host "formats: $($result.spatial.after.subtypes | ConvertTo-Json -Compress)"
Write-Host '::group::Events by provider and name'
$result.events | Group-Object { "$($_.provider) / $($_.event)" } | Sort-Object Count -Descending |
    ForEach-Object { Write-Host ('{0,6}  {1}' -f $_.Count, $_.Name) }
Write-Host '::endgroup::'
Write-Host '::group::What the service and the renderer say about encoders, formats and failures'
$seen = @{}
foreach ($event in $result.events) {
    $text = "$($event.provider) / $($event.event) $($event.fields | ConvertTo-Json -Compress)"
    if ($text -notmatch 'Encoder|SpatialFormat|Spatial\w*Settings|Asar|Format|0x8[0-9a-fA-F]{7}|Fail|-2\d{9}') { continue }
    $seen[$event.event] = 1 + [int]$seen[$event.event]
    if ($seen[$event.event] -le 12) { Write-Host "$($event.time) $($event.process) $text" }
}
Write-Host '::endgroup::'
if ($env:GITHUB_STEP_SUMMARY) {
    $zero = @($result.spatial.after.endpoints | Where-Object { $_.ours -eq 0 })[0]
    $answer = ($set | ConvertFrom-Json).set
    Add-Content $env:GITHUB_STEP_SUMMARY "## Format list, $Format, build $($result.os_build)`n`nAnswer: $($answer.hresult)$($answer.status); active format after it: $($zero.active)`n"
}
# Last, with everything there is already printed.
if ($broken) { throw ($broken -join '; ') }
