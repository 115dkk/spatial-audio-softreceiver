# Experiment (not for merging): everything read and asked while Dolby Access
# answers about our endpoints for the first time.
param([Parameter(Mandatory)] [string] $Kit)
$ErrorActionPreference = 'Stop'
$ci = Split-Path $PSScriptRoot
. (Join-Path $ci 'endpoints.ps1')
& (Join-Path $Kit 'install.ps1') -AllowWithoutTestSigning -SkipExclusivePolicy *> $null
Write-Host "install.ps1 exited $LASTEXITCODE"
. (Join-Path $ci 'package-identities.ps1')
$monitors = @(Get-PnpDevice -Class Monitor -PresentOnly -ErrorAction SilentlyContinue | ForEach-Object {
    [pscustomobject]@{ id = $_.InstanceId; container = [guid](Get-PnpDeviceProperty -InstanceId $_.InstanceId -KeyName 'DEVPKEY_Device_ContainerId').Data } })
$monitors | ForEach-Object { Write-Host "monitor $($_.id) container $($_.container)" }
# The monitor says that it takes Dolby Atmos over HDMI: its own first block,
# and an extension with E-AC-3 JOC and MAT with objects (EDID_OVERRIDE).
$key = "HKLM:\SYSTEM\CurrentControlSet\Enum\$($monitors[0].id)\Device Parameters"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'monitor-edid.ps1') | ForEach-Object { Write-Host "before: $_" }
$own = [byte[]](Get-ItemProperty $key).EDID
Write-Host "registry EDID $($own.Length) bytes"
$first = [byte[]]$own[0..127]; $first[126] = 1; $first[127] = 0
$first[127] = (256 - (($first | Measure-Object -Sum).Sum % 256)) % 256
$extension = [Convert]::FromHexString('02031b402c0f7f07150750570603675403835f000065030c00100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000ef')
$null = New-Item -Force "$key\EDID_OVERRIDE"
Set-ItemProperty "$key\EDID_OVERRIDE" '0' $first -Type Binary
Set-ItemProperty "$key\EDID_OVERRIDE" '1' ([byte[]]$extension) -Type Binary
& pnputil /restart-device $monitors[0].id | Select-Object -Last 2 | Write-Host
Start-Sleep -Seconds 5
$now = @(powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'monitor-edid.ps1'))
$now | ForEach-Object { Write-Host "after: $_" }
$edidTook = "$now" -match 'edid 256 bytes'
$parameters = "HKLM:\SYSTEM\CurrentControlSet\Services\$($SpatialPackage.Service)\Parameters"
Set-ItemProperty $parameters 'JackContainer0' $monitors[0].container.ToByteArray() -Type Binary
Set-ItemProperty $parameters 'JackContainer1' ([guid]'5a1b7d3e-2c4f-4b7a-9d11-6e0f8c2a9b57').ToByteArray() -Type Binary
$device = (Get-PnpDevice | Where-Object { $_.HardwareID -contains $SpatialPackage.HardwareId } | Select-Object -First 1).InstanceId
& pnputil /remove-device $device | Out-Null
Write-Host "remove-device exited $LASTEXITCODE"
Start-Sleep -Seconds 3
if (-not ('RootDevice' -as [type])) { Add-Type -TypeDefinition (Get-Content -Raw (Join-Path $Kit 'RootDevice.cs')) }
$null = [RootDevice]::Install((Join-Path $Kit 'spatialsoftreceiver.inf'), $SpatialPackage.HardwareId)
Start-Sleep -Seconds 15
Get-ItemProperty $parameters | Select-Object JackContainer* | ConvertTo-Json -Compress | Write-Host
foreach ($one in @(Get-SpatialEndpoints | Sort-Object endpoint)) {
    $p = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render\$($one.id.Substring($one.id.LastIndexOf('{')))\Properties"
    $stored = $p.'{8c7ed206-3f8a-4827-b3ab-ae9e1faefc6c},2'
    $node = (Get-PnpDeviceProperty -InstanceId "SWD\MMDEVAPI\$($one.id)" -KeyName 'DEVPKEY_Device_ContainerId' -ErrorAction SilentlyContinue).Data
    if ($one.endpoint -eq 0) { $took = $node -and ([guid]$node) -eq $monitors[0].container }
    Write-Host "endpoint $($one.endpoint) $($one.id) stored container $([guid][byte[]]$stored[8..23]) device container $node"
}
if (-not $edidTook) { Write-Host 'NOTE: DisplayMonitor does not show the new EDID' }
if (-not $took) { throw 'endpoint 0 did not take the monitor''s container: nothing to compare' }
winget install --id 9N0866FS04W8 --source msstore --accept-source-agreements --accept-package-agreements --silent --disable-interactivity | Select-Object -Last 1 | Write-Host
$answers = { @(Get-Content "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*\LocalCache\appservice_*.log" -ErrorAction SilentlyContinue | Select-String 'IsAudioRendererCapable:').Count }
Write-Host "answers before the trace: $(& $answers)"
& (Join-Path $ci 'ks-trace.ps1') -Start -Label first
& (Join-Path $ci 'property-reads.ps1') -Start -Label first -MaxMB 400
$said = powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'spatial-format.ps1') -Endpoint 0 -Set DolbyAtmosForHomeTheater | ConvertFrom-Json
Write-Host "endpoint 0: $($said.set.status), active $($said.active)"
$limit = (Get-Date).AddSeconds(60)
while ((& $answers) -lt 4 -and (Get-Date) -lt $limit) { Start-Sleep -Seconds 1 }
Start-Sleep -Seconds 3
Write-Host "answers at the end of the trace: $(& $answers)"
& (Join-Path $ci 'property-reads.ps1') -End -Label first
Get-Process | Where-Object { $_.ProcessName -match 'Dolby|TaskHost|RuntimeBroker|dllhost|svchost' } | Select-Object Id, ProcessName | ForEach-Object { "$($_.Id)=$($_.ProcessName)" } | Join-String -Separator ' ' | Write-Host
Write-Host '::group::KS requests to our filters'
& (Join-Path $ci 'ks-trace.ps1') -Stop -Label first
Write-Host '::endgroup::'
& (Join-Path $ci 'property-reads.ps1') -Stop -Label first -Lines 2500 -Paths '^Windows\.|\\Windows\.(Media|Devices|Graphics|Gaming|System|UI|Foundation|Application|Services|Storage|Security)|MMDevices|SWD\\MMDEVAPI|DISPLAY|EDID|DeviceContainers|Monitor|HDMI|Hdmi'
Get-Content "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*\LocalCache\appservice_*.log" | Select-String 'AudioRendererId:|MediaCodecName:|IsAudioRendererCapable:' | ForEach-Object { Write-Host "DA $($_.Line.Trim())" }
