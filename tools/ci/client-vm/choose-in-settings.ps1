# Chooses "Dolby Atmos for home theater" for the default output in Windows
# Settings (System > Sound > the output > Format), as a person does on build
# 26300. Prints one JSON object: the choices offered, the one made, and what
# the list shows afterwards. The page as text goes next to the recording.
param([Parameter(Mandatory)] [string] $OutDir)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'ui.ps1')
$answer = [ordered]@{ offered = @(); chosen = $null; shown = $null; error = $null }
try {
    Start-Process 'ms-settings:sound-defaultoutputproperties'
    $window = Wait-Window '^Settings$'
    $list = Wait-Ui $window 'format' 'ComboBox'
    Start-Sleep -Seconds 2
    Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir 'settings-before.txt')
    Save-Picture 'settings-before'
    if (-not $list) { throw 'the page has no Format list' }
    $expand = $list.GetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern)
    $list.SetFocus()
    $expand.Expand()
    Start-Sleep -Seconds 2
    Save-Picture 'settings-list'
    # From the first to the last with the arrow keys, which choose nothing until
    # Enter is pressed.
    Press-Key '{HOME}'
    $offered = New-Object Collections.Generic.List[string]
    for ($step = 0; $step -lt 40; $step++) {
        $name = Get-FocusedName
        # The last one stays when there is nothing below it.
        if ($offered.Count -and $name -eq $offered[$offered.Count - 1]) { break }
        $offered.Add($name)
        if ($name -match 'home theater') { break }
        Press-Key '{DOWN}'
    }
    $answer.offered = $offered.ToArray()
    Save-Picture 'settings-reached'
    if ($offered[$offered.Count - 1] -notmatch 'home theater') { throw 'home theater is not in the list' }
    Press-Key '{ENTER}'
    $answer.chosen = $offered[$offered.Count - 1]
    # The page as it is at once: a message about a format that cannot be set
    # goes away by itself.
    Save-Picture 'settings-chosen'
    Start-Sleep -Seconds 4
    $answer.shown = @($list.GetCurrentPattern([Windows.Automation.SelectionPattern]::Pattern).Current.GetSelection() | ForEach-Object { $_.Current.Name }) -join ', '
    Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir 'settings-after.txt')
    Save-Picture 'settings-after'
} catch {
    $answer.error = $_.Exception.Message
    Press-Key '{ESC}'
}
ConvertTo-Json -InputObject $answer -Compress
