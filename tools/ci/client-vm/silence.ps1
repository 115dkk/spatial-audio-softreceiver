# Leaves our endpoint 0 as choosing "Dolby Atmos for home theater" in the
# Format list does (ADR 0051): the format changed, spatial sound off. Says how
# it was done. The list is worked by hand only when Windows refuses the format
# itself: build 26300 takes MAT 2.1 Profile 4, as the list does, and refuses
# MAT 2.1 without it (0x88890008).
param([Parameter(Mandatory)] [string] $SsrLive, [Parameter(Mandatory)] [string] $OutDir)
$ErrorActionPreference = 'Stop'
$ci = $PSScriptRoot
function Test-Silent { [bool]@((& $SsrLive host formats | ConvertFrom-Json).endpoints | Where-Object { $_.endpoint -eq 0 })[0].silent }
$first = & (Join-Path $ci 'device-format.ps1') -Endpoint 0 -Set mat21-profile4 -Plain
Start-Sleep -Seconds 3
if (Test-Silent) { return 'set as the device format' }
$second = & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $ci 'choose-in-settings.ps1') -OutDir $OutDir
Get-Process SystemSettings -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Seconds 2
if (Test-Silent) { return 'chosen in the Format list' }
throw "the format could not be made silent: $first; $second"
