# Experiment (not for merging): which formats must an endpoint announce for
# Dolby Access to say it can do home theater? -Masks sets CodecMask0..2 before
# Dolby Access is ever asked, so no earlier answer is in a cache.
param([Parameter(Mandatory)] [string] $Kit, [Parameter(Mandatory)] [string[]] $Masks)
$ErrorActionPreference = 'Stop'
$ci = Split-Path $PSScriptRoot
. (Join-Path $ci 'endpoints.ps1'); . (Join-Path $ci 'package-identities.ps1')
& (Join-Path $Kit 'install.ps1') -AllowWithoutTestSigning -SkipExclusivePolicy *> $null
Write-Host "install.ps1 exited $LASTEXITCODE"
$parameters = "HKLM:\SYSTEM\CurrentControlSet\Services\$($SpatialPackage.Service)\Parameters"
for ($i = 0; $i -lt 3; $i++) { Set-ItemProperty $parameters "CodecMask$i" ([int64]$Masks[$i]) -Type QWord }
$device = (Get-PnpDevice | Where-Object { $_.HardwareID -contains $SpatialPackage.HardwareId } | Select-Object -First 1).InstanceId
& pnputil /restart-device $device | Out-Null
Write-Host "restart-device exited $LASTEXITCODE"
Start-Sleep -Seconds 15
$render = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render'
function Show-Announced([string] $when) {
    foreach ($one in @(Get-SpatialEndpoints | Sort-Object endpoint)) {
        $p = Get-ItemProperty "$render\$($one.id.Substring($one.id.LastIndexOf('{')))\Properties"
        $list = $p.'{b3f8fa53-0004-438e-9003-51a46e139bfc},5'
        $n = [BitConverter]::ToUInt32($list, 16)
        $formats = for ($k = 0; $k -lt $n; $k++) { '{0:x4}/{1:x4}' -f [BitConverter]::ToUInt32($list, 20 + 16 * $k), [BitConverter]::ToUInt16($list, 24 + 16 * $k) }
        # The home theater entry, wherever it stands: its last 34 bytes begin
        # with the licence and end with the subformat it would send.
        $entry = 'none'
        foreach ($pid_ in 2..8) {
            $e = $p."{a45429a4-aa63-4480-b7f8-3f2552daee93},$pid_"
            if ($e -and [BitConverter]::ToString($e).Replace('-', '') -match '5D7389A23EFA354E9D7DB6F896ACB2E7(.{8}).{8}.{8}.{8}.{8}(.{8})(.{8})(.{8})') {
                $entry = "licence $($Matches[1]) rate $($Matches[2]) mask $($Matches[3]) subformat $($Matches[4])"
            }
        }
        Write-Host "$when endpoint $($one.endpoint) mask $($Masks[$one.endpoint]): announces $($formats -join ' '); home theater: $entry"
    }
}
Show-Announced 'before Dolby Access'
if (-not (Get-Command winget -ErrorAction SilentlyContinue)) { throw 'no winget' }
winget install --id 9N0866FS04W8 --source msstore --accept-source-agreements --accept-package-agreements --silent --disable-interactivity | Select-Object -Last 2 | Write-Host
$ids = @{}
foreach ($one in @(Get-SpatialEndpoints)) { $ids[[int]$one.endpoint] = $one.id }
foreach ($round in 1, 2) {
    foreach ($i in 0..2) {
        $said = powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'spatial-format.ps1') -Endpoint $i -Set DolbyAtmosForHomeTheater | ConvertFrom-Json
        $line = "round $round endpoint $i mask $($Masks[$i]): $($said.set.status), active $($said.active), supported $($said.formats.DolbyAtmosForHomeTheater) $($said.error)"
        Write-Host $line
        if ($round -eq 2) { Add-Content $env:GITHUB_STEP_SUMMARY "- $line" }
    }
    Start-Sleep -Seconds 40
}
Show-Announced 'after'
$log = Get-ChildItem "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*\LocalCache\appservice_*.log" -ErrorAction SilentlyContinue | Select-Object -First 1
if ($log) {
    $text = Get-Content -Raw $log.FullName
    foreach ($m in [regex]::Matches($text, 'AudioRendererId: \S*?\.(\{[0-9a-f-]{36}\})\S*\s+MediaCodecName: DolbyAtmosForHomeTheater\s+Sku: (\w+)[\s\S]*?IsAudioRendererCapable: (\w+)')) {
        $which = ($ids.GetEnumerator() | Where-Object { $_.Value.EndsWith($m.Groups[1].Value) } | Select-Object -First 1).Key
        Write-Host "Dolby Access: endpoint $which licence $($m.Groups[2].Value) capable $($m.Groups[3].Value)"
        Add-Content $env:GITHUB_STEP_SUMMARY "- Dolby Access: endpoint $which mask $($Masks[$which]) capable $($m.Groups[3].Value)"
    }
} else { Write-Host 'Dolby Access wrote no app service log' }
