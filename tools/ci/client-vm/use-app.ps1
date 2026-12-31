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
    [switch] $Look,
    # Turns the engine on first, takes the sound away under it, and plays this
    # WAV file once the format is back.
    [string] $Tone = ''
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'ui.ps1')
[Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
$answer = [ordered]@{ skin = $Skin; said = @(); offered = $false; pressed = $null; gone = $null; silenced = $null; running = $null; windows = 0; error = $null }
# A control of the app, and the window it is in, looked for from the top each
# time: once (2026-12-31) a window found as the app started had no controls for
# 30 s, while the screen showed them all. `windows` counts what it took.
function Wait-App([string] $pattern, [int] $seconds) {
    $limit = (Get-Date).AddSeconds($seconds)
    $last = $null
    do {
        $script:window = Wait-Window '^Spatial SoftReceiver$' 60
        $handle = $script:window.Current.NativeWindowHandle
        if ($handle -ne $last) { $last = $handle; $answer.windows++ }
        $found = @(Find-Ui $script:window $pattern 'Button')
        if ($found) { return $found[0] }
        Start-Sleep -Milliseconds 500
    } while ((Get-Date) -lt $limit)
}
$as = "$Skin$(if ($Look) { '-look' } elseif ($Tone) { '-engine' })"
$button = '^Restore the format$'
$state = Join-Path $env:LOCALAPPDATA 'Spatial SoftReceiver'
try {
    $null = New-Item -ItemType Directory -Force $state
    $settings = @{ version = 1; settings = @{ language = 'en'; skin = $Skin; output = @{ id = $OutputId; name = $OutputName } } }
    [IO.File]::WriteAllText((Join-Path $state 'settings.json'), (ConvertTo-Json $settings -Depth 5), (New-Object Text.UTF8Encoding($false)))
    Start-Process $App -WorkingDirectory (Split-Path $App)
    $window = $null
    if ($Tone) {
        $on = Wait-App '^Turn on$' 30
        if (-not $on) { throw 'the app has no button to turn it on' }
        $null = Use-Ui $on
        if (-not (Wait-App '^Turn off$' 40)) { throw 'the app did not turn on' }
        $answer.silenced = & (Join-Path $PSScriptRoot 'silence.ps1') -SsrLive (Join-Path (Split-Path $App) 'ssr-live.exe') -OutDir $OutDir
    }
    # The app asks about the formats every two seconds.
    $restore = Wait-App $button 30
    Start-Sleep -Seconds 1
    Save-Picture "app-$as"
    Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir "app-$as.txt")
    $answer.said = @(Find-Ui $window 'no sound arrives|Dolby' | ForEach-Object { $_.Current.Name } | Select-Object -Unique)
    $answer.offered = [bool]$restore
    if ($restore -and -not $Look) {
        $answer.pressed = Use-Ui $restore
        $limit = (Get-Date).AddSeconds(15)
        do {
            Start-Sleep -Milliseconds 500
            $answer.gone = -not @(Find-Ui $window $button 'Button').Count
        } while (-not $answer.gone -and (Get-Date) -lt $limit)
        Save-Picture "app-$as-after"
    }
    if ($Tone) {
        $player = Start-Process powershell.exe -PassThru -WindowStyle Hidden -ArgumentList '-NoProfile', '-NonInteractive', '-Command', "(New-Object Media.SoundPlayer '$Tone').PlaySync()"
        Start-Sleep -Seconds 6
        Save-Picture "app-$as-tone"
        Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir "app-$as-tone.txt")
        if (-not $player.WaitForExit(16000)) { $player.Kill() }
        # Off again, so that the default outputs go back.
        $off = Wait-Ui $window '^Turn off$' 'Button' 5
        $answer.running = [bool]$off
        if ($off) { $null = Use-Ui $off; $null = Wait-Ui $window '^Turn on$' 'Button' 20 }
    }
} catch {
    $answer.error = $_.Exception.Message
    Save-Picture "app-$as-error"
    if ($window) { Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir "app-$as-error.txt") }
} finally {
    # The guard first: it starts the app again.
    foreach ($name in 'ssr-guard', 'spatial-softreceiver') {
        Get-Process $name -ErrorAction SilentlyContinue | Stop-Process -Force
    }
}
ConvertTo-Json -InputObject $answer -Compress
