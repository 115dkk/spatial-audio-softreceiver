# Experiment (not for merging): does Dolby Access call our output capable of
# home theater when the output shares its container with an HDMI monitor?
#   endpoint 0  a virtual HDMI monitor that takes Dolby Atmos
#   endpoint 1  a virtual HDMI monitor with stereo speakers
#   endpoint 2  no monitor, as today
param([Parameter(Mandatory)] [string] $Kit, [Parameter(Mandatory)] [string] $Idd, [Parameter(Mandatory)] [string] $OutDir)
$ErrorActionPreference = 'Stop'
$ci = Split-Path $PSScriptRoot
$null = New-Item -ItemType Directory -Force $OutDir
. (Join-Path $ci 'endpoints.ps1')
& (Join-Path $Kit 'install.ps1') -AllowWithoutTestSigning -SkipExclusivePolicy *> $null
Write-Host "install.ps1 exited $LASTEXITCODE"
. (Join-Path $ci 'package-identities.ps1')
if (-not ('RootDevice' -as [type])) { Add-Type -TypeDefinition (Get-Content -Raw (Join-Path $Kit 'RootDevice.cs')) }

foreach ($store in 'Root', 'TrustedPublisher') { $null = Import-Certificate -FilePath (Join-Path $Idd 'experiment.cer') -CertStoreLocation "Cert:\LocalMachine\$store" }
& pnputil /add-driver (Join-Path $Idd 'IddSampleDriver.inf') | Write-Host
$null = [RootDevice]::Install((Join-Path $Idd 'IddSampleDriver.inf'), 'Root\IddSampleDriver')
Start-Sleep -Seconds 12
Get-PnpDevice -Class Display, Monitor -PresentOnly | Format-Table Status, Problem, InstanceId, FriendlyName -AutoSize | Out-String -Width 200 | Write-Host
powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'monitor-edid.ps1') | ForEach-Object { Write-Host $_.Substring(0, [Math]::Min(170, $_.Length)) }
$monitors = @(Get-PnpDevice -Class Monitor -PresentOnly | ForEach-Object {
    [pscustomobject]@{ id = $_.InstanceId; container = [guid](Get-PnpDeviceProperty -InstanceId $_.InstanceId -KeyName 'DEVPKEY_Device_ContainerId').Data } })
$monitors | ForEach-Object { Write-Host "monitor $($_.id) container $($_.container)" }
$atmos = @($monitors | Where-Object id -Match '\\DEL')[0]
$stereo = @($monitors | Where-Object id -Match '\\LEN')[0]
if (-not $atmos -or -not $stereo) { throw 'the virtual monitors did not come up' }

$parameters = "HKLM:\SYSTEM\CurrentControlSet\Services\$($SpatialPackage.Service)\Parameters"
Set-ItemProperty $parameters 'JackContainer0' $atmos.container.ToByteArray() -Type Binary
Set-ItemProperty $parameters 'JackContainer1' $stereo.container.ToByteArray() -Type Binary
$device = (Get-PnpDevice | Where-Object { $_.HardwareID -contains $SpatialPackage.HardwareId } | Select-Object -First 1).InstanceId
& pnputil /remove-device $device | Out-Null
Start-Sleep -Seconds 3
$null = [RootDevice]::Install((Join-Path $Kit 'spatialsoftreceiver.inf'), $SpatialPackage.HardwareId)
Start-Sleep -Seconds 15
$want = @{ 0 = $atmos.container; 1 = $stereo.container }
foreach ($one in @(Get-SpatialEndpoints | Sort-Object endpoint)) {
    $node = (Get-PnpDeviceProperty -InstanceId "SWD\MMDEVAPI\$($one.id)" -KeyName 'DEVPKEY_Device_ContainerId').Data
    Write-Host "endpoint $($one.endpoint) $($one.id) container $node"
    if ($want[$one.endpoint] -and [guid]$node -ne $want[$one.endpoint]) { throw "endpoint $($one.endpoint) did not take its monitor's container" }
}

winget install --id 9N0866FS04W8 --source msstore --accept-source-agreements --accept-package-agreements --silent --disable-interactivity | Select-Object -Last 1 | Write-Host
$format = Join-Path $ci 'spatial-format.ps1'
$answers = {
    powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'dolby-answers.ps1') -Out (Join-Path $OutDir 'answers.json') | Out-Null
    Get-Content -Raw (Join-Path $OutDir 'answers.json') | ConvertFrom-Json
}
# Reading the formats makes Windows ask. Only then is anything chosen: a
# request before the first answer goes through whatever it will be.
& (Join-Path $ci 'ks-trace.ps1') -Start -Label first
& (Join-Path $ci 'property-reads.ps1') -Start -Label first -MaxMB 400
$limit = (Get-Date).AddSeconds(90)
do {
    powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $format -All | Out-Null
    Start-Sleep -Seconds 5
    $told = @(Get-Content "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*\LocalCache\appservice_*.log" -ErrorAction SilentlyContinue | Select-String 'MediaCodecName: DolbyAtmosForHomeTheater').Count
} while ($told -lt 3 -and (Get-Date) -lt $limit)
& (Join-Path $ci 'property-reads.ps1') -End -Label first
Get-Process | Where-Object { $_.ProcessName -match 'Dolby|TaskHost|RuntimeBroker|dllhost|svchost|powershell|audiodg' } | ForEach-Object { "$($_.Id)=$($_.ProcessName)" } | Join-String -Separator ' ' | Write-Host
Write-Host '=== KS requests to our filters'
& (Join-Path $ci 'ks-trace.ps1') -Stop -Label first
Write-Host '=== registry reads'
& (Join-Path $ci 'property-reads.ps1') -Stop -Label first -Lines 2500 -Paths 'ROOT\\MEDIA|HardwareID|Enumerator|^Windows\.|\\Windows\.(Media|Devices|Graphics|Gaming|System|UI|Foundation|Application|Services|Storage|Security)|MMDevices|SWD\\MMDEVAPI|DISPLAY|EDID|DeviceContainers|Monitor|HDMI|Hdmi'
Write-Host '=== end of the traces'
$report = & $answers
$rows = foreach ($one in @(Get-SpatialEndpoints | Sort-Object endpoint)) {
    $mine = $report.outputs | Where-Object { $one.id.EndsWith($_.id) }
    [pscustomobject]@{ endpoint = $one.endpoint; monitor = $mine.monitor; answer = $mine.answers.DolbyAtmosForHomeTheater }
}
foreach ($row in $rows) { Write-Host "ANSWER endpoint $($row.endpoint): capable $($row.answer.capable) (true $($row.answer.said_true), false $($row.answer.said_false)), monitor in its container $($row.monitor)" }
Get-Content (Join-Path $OutDir 'answers.json') | Write-Host
# The control first.
foreach ($endpoint in 2, 1, 0) {
    $said = powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $format -Endpoint $endpoint -Set DolbyAtmosForHomeTheater | ConvertFrom-Json
    Write-Host "SET endpoint ${endpoint}: $($said.set.status), active $($said.active)"
}
Start-Sleep -Seconds 10
$report = & $answers
foreach ($one in $report.outputs) { Write-Host "AFTER $($one.name): capable $($one.answers.DolbyAtmosForHomeTheater.capable), active $($one.active_format)" }
Get-Content "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*\LocalCache\appservice_*.log" | Select-String 'HomeTheater|AudioRendererId:|IsAudioRendererCapable:' | Select-Object -Last 60 |
    ForEach-Object { Write-Host "DA $($_.Line.Trim() -replace '[A-Za-z0-9+/=_-]{48,}', '(long text)')" }
