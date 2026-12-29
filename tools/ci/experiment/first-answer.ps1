# Experiment (not for merging): everything read and asked while Dolby Access
# answers about our endpoints for the first time.
param([Parameter(Mandatory)] [string] $Kit)
$ErrorActionPreference = 'Stop'
$ci = Split-Path $PSScriptRoot
. (Join-Path $ci 'endpoints.ps1')
& (Join-Path $Kit 'install.ps1') -AllowWithoutTestSigning -SkipExclusivePolicy *> $null
Write-Host "install.ps1 exited $LASTEXITCODE"
Start-Sleep -Seconds 10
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
& (Join-Path $ci 'property-reads.ps1') -Stop -Label first -Lines 1500 -Paths 'MMDevices|SWD\\MMDEVAPI|Enum\\ROOT\\MEDIA|Enum\\DISPLAY|DeviceContainers|e6327cad|Dolby\.|Atmos'
Get-Content "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*\LocalCache\appservice_*.log" | Select-String 'AudioRendererId:|MediaCodecName:|IsAudioRendererCapable:' | ForEach-Object { Write-Host "DA $($_.Line.Trim())" }
