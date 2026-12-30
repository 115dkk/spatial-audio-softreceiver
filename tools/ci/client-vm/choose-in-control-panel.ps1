# Chooses "Dolby Atmos for home theater" in the old Sound control panel
# (mmsys.cpl: the output's Properties > Advanced > Default Format), where
# Dolby Access sends people when its own setup fails. Prints one JSON object;
# the dialog as text goes next to the recording.
param([Parameter(Mandatory)] [string] $OutDir)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'ui.ps1')
$answer = [ordered]@{ offered = @(); chosen = $null; shown = $null; said = @(); spatial = @(); error = $null }
$script:page = 0
function Save-Page($window, [string] $name) {
    Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir "panel-$name.txt")
    Save-Picture "panel-$name"
}
function Get-Value($box) {
    $pattern = $null
    if ($box.TryGetCurrentPattern([Windows.Automation.ValuePattern]::Pattern, [ref] $pattern)) { return $pattern.Current.Value }
    @($box.GetCurrentPattern([Windows.Automation.SelectionPattern]::Pattern).Current.GetSelection() | ForEach-Object { $_.Current.Name }) -join ', '
}
# From the first to the last with the arrow keys. A closed box takes each one
# as it goes, but nothing is applied before the Apply button.
function Read-Box($box, [string] $until) {
    $box.SetFocus()
    Press-Key '{HOME}'
    $seen = New-Object Collections.Generic.List[string]
    for ($step = 0; $step -lt 60; $step++) {
        $now = Get-Value $box
        if ($seen.Count -and $now -eq $seen[$seen.Count - 1]) { break }
        $seen.Add($now)
        if ($until -and $now -match $until) { break }
        Press-Key '{DOWN}' 120
    }
    , $seen.ToArray()
}
try {
    Get-Process SystemSettings, DolbyAccess -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Process control.exe 'mmsys.cpl'
    $sound = Wait-Window '^Sound$'
    Start-Sleep -Seconds 2
    Save-Page $sound 'outputs'
    # The three outputs share the beginning of their names.
    $output = Find-Ui $sound '^Spatial SoftReceiver(?! Music| PASS)' 'ListItem' | Select-Object -First 1
    if (-not $output) { throw 'our endpoint 0 is not in the list' }
    $null = Use-Ui $output
    $null = Use-Ui (Wait-Ui $sound '^Properties$' 'Button')
    $dialog = Wait-Window 'Spatial SoftReceiver.*Properties'
    Start-Sleep -Seconds 1
    $tab = Find-Ui $dialog '^Spatial sound$' 'TabItem' | Select-Object -First 1
    if ($tab) {
        $null = Use-Ui $tab; Start-Sleep -Seconds 2
        Save-Page $dialog 'spatial'
        $box = Find-Ui $dialog '.' 'ComboBox' | Select-Object -First 1
        if ($box) { $answer.spatial = Read-Box $box ''; $box.SetFocus(); Press-Key '{HOME}' }
    }
    $null = Use-Ui (Wait-Ui $dialog '^Advanced$' 'TabItem')
    Start-Sleep -Seconds 2
    Save-Page $dialog 'advanced'
    $box = Find-Ui $dialog '.' 'ComboBox' | Select-Object -First 1
    if (-not $box) { throw 'the Advanced tab has no format list' }
    $answer.offered = Read-Box $box 'home theater'
    Save-Page $dialog 'reached'
    if ($answer.offered[-1] -notmatch 'home theater') { throw 'home theater is not in the list' }
    $answer.chosen = $answer.offered[-1]
    $apply = Find-Ui $dialog '^Apply$' 'Button' | Select-Object -First 1
    $null = Use-Ui $apply
    Start-Sleep -Seconds 3
    Save-Picture 'panel-applied'
    # A refusal comes as a message of its own.
    foreach ($window in $Automation::RootElement.FindAll($Children, $Everything)) {
        if ($window.Current.ClassName -eq '#32770' -and $window.Current.Name -notmatch '^Sound$|Properties$') {
            $answer.said += (Get-UiTree $window) -join ' | '
        }
    }
    foreach ($message in Find-Ui $dialog '.' 'Window') { $answer.said += (Get-UiTree $message) -join ' | ' }
    $answer.shown = Get-Value $box
    if ($tab) {
        $null = Use-Ui $tab; Start-Sleep -Seconds 1
        Save-Page $dialog 'after'
    }
} catch { $answer.error = $_.Exception.Message; Save-Picture 'panel-error' }
ConvertTo-Json -InputObject $answer -Compress
Get-Process rundll32 -ErrorAction SilentlyContinue | Stop-Process -Force
