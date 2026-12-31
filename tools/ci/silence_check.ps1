# The app's word on an output that no sound comes through, and its way back
# (ADR 0051), on each of our endpoints: the format that Windows 11 26H2's
# Format list leaves is set, `ssr-live host formats` must call the endpoint
# silent, `ssr-live host restore-format` must bring back exactly the format it
# had, and nothing may be called silent before or after. The whole of it, with
# the app and its button, is client-vm.yml's. CI only: it changes audio settings.
#
#   ./tools/ci/silence_check.ps1 -SsrLive target/release/ssr-live.exe -MustTake
#
# Server 2022 refuses the format; without -MustTake that is only said.
param(
    [Parameter(Mandatory)] [string] $SsrLive,
    [switch] $MustTake,
    [string] $Summary = ''
)
$ErrorActionPreference = 'Stop'
$SsrLive = (Resolve-Path $SsrLive).Path
$tool = Join-Path $PSScriptRoot 'device-format.ps1'
function Get-Row([int] $endpoint) {
    $rows = @((& $SsrLive host formats | ConvertFrom-Json).endpoints | Where-Object { $_.endpoint -eq $endpoint -and $_.state -eq 'active' })
    if ($LASTEXITCODE -or $rows.Count -ne 1) { throw "ssr-live host formats: $($rows.Count) active endpoint $endpoint, exit $LASTEXITCODE" }
    [pscustomobject]@{ silent = [bool]$rows[0].silent; format = $rows[0].device_format | ConvertTo-Json -Compress }
}
$problems = @()
$report = foreach ($endpoint in 0, 1, 2) {
    $first = Get-Row $endpoint
    if ($first.silent) { $problems += "endpoint ${endpoint} is called silent before anything was changed" }
    try {
        $set = (& $tool -Endpoint $endpoint -Set mat21-profile4 -Plain | ConvertFrom-Json).set
        $taken = $set.hresult -eq '0x00000000'
        Start-Sleep -Seconds 1
        $changed = Get-Row $endpoint
        if ($taken) {
            if (-not $changed.silent) { $problems += "endpoint ${endpoint}: the encoded format is on, spatial sound is off, and it is not called silent" }
        } elseif ($MustTake) {
            $problems += "endpoint ${endpoint}: Windows refused the format ($($set.hresult))"
        } elseif ($changed.silent) {
            $problems += "endpoint ${endpoint} is called silent after a refused format"
        }
        & $SsrLive host restore-format --endpoint $endpoint | Out-Null
        if ($LASTEXITCODE) { $problems += "endpoint ${endpoint}: restore-format exited $LASTEXITCODE" }
        $after = Get-Row $endpoint
        if ($after.silent) { $problems += "endpoint ${endpoint} is still silent after restore-format" }
        if ($after.format -ne $first.format) { $problems += "endpoint ${endpoint}: $($after.format) after restore-format, $($first.format) before" }
    } finally { $null = & $tool -Endpoint $endpoint -Reset }
    [ordered]@{ endpoint = $endpoint; taken = $taken; hresult = $set.hresult; first = $first; changed = $changed; after = $after }
}
$result = ConvertTo-Json -InputObject ([ordered]@{ endpoints = @($report); problems = $problems }) -Depth 5
$result
if ($Summary) { Set-Content -LiteralPath $Summary -Value $result -Encoding UTF8 }
if ($problems) {
    $problems | ForEach-Object { Write-Host "::error::$_" }
    exit 1
}
