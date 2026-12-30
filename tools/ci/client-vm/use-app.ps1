# Starts the app as a person does, in one skin, and presses what it offers for
# an output that no sound comes through (ADR 0051). Prints one JSON object:
# what the screen says about it, and whether the button was there. The window
# as text goes to -OutDir. Windows PowerShell 5.1 (ui.ps1).
#
# The settings name the output, so the app starts where the setup has ended.
param(
    [Parameter(Mandatory)] [string] $App,
    [Parameter(Mandatory)] [string] $OutDir,
    [Parameter(Mandatory)] [ValidateSet('standard', 'pedal', 'console', 'playground')] [string] $Skin,
    # The output the engine would play to: its MMDevice id and name.
    [Parameter(Mandatory)] [string] $OutputId,
    [Parameter(Mandatory)] [string] $OutputName,
    # Only looks: whether the button is there.
    [switch] $Look
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'ui.ps1')
[Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
$answer = [ordered]@{ skin = $Skin; said = @(); offered = $false; pressed = $null; gone = $null; error = $null }
$button = '^Restore the format$'
$state = Join-Path $env:LOCALAPPDATA 'Spatial SoftReceiver'
try {
    $null = New-Item -ItemType Directory -Force $state
    $settings = @{ version = 1; settings = @{ language = 'en'; skin = $Skin; output = @{ id = $OutputId; name = $OutputName } } }
    [IO.File]::WriteAllText((Join-Path $state 'settings.json'), (ConvertTo-Json $settings -Depth 5), (New-Object Text.UTF8Encoding($false)))
    Start-Process $App -WorkingDirectory (Split-Path $App)
    $window = Wait-Window '^Spatial SoftReceiver$' 60
    # The app asks about the formats every two seconds.
    $restore = Wait-Ui $window $button 'Button' $(if ($Look) { 12 } else { 30 })
    Start-Sleep -Seconds 1
    Save-Picture "app-$Skin$(if ($Look) { '-look' })"
    Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir "app-$Skin$(if ($Look) { '-look' }).txt")
    $answer.said = @(Find-Ui $window 'no sound arrives|Dolby' | ForEach-Object { $_.Current.Name } | Select-Object -Unique)
    $answer.offered = [bool]$restore
    if ($restore -and -not $Look) {
        $answer.pressed = Use-Ui $restore
        $limit = (Get-Date).AddSeconds(15)
        do {
            Start-Sleep -Milliseconds 500
            $answer.gone = -not @(Find-Ui $window $button 'Button').Count
        } while (-not $answer.gone -and (Get-Date) -lt $limit)
        Save-Picture "app-$Skin-after"
    }
} catch {
    $answer.error = $_.Exception.Message
    Save-Picture "app-$Skin-error"
} finally {
    # The guard first: it starts the app again.
    foreach ($name in 'ssr-guard', 'spatial-softreceiver') {
        Get-Process $name -ErrorAction SilentlyContinue | Stop-Process -Force
    }
}
ConvertTo-Json -InputObject $answer -Compress
