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
    $expand.Expand()
    Start-Sleep -Seconds 2
    Save-Picture 'settings-list'
    # The open list hangs off the window, not off the box it belongs to; the
    # page's own navigation has list items too.
    $items = @()
    for ($try = 0; $try -lt 5 -and $items.Count -lt 2; $try++) {
        Start-Sleep -Seconds 1
        try { $items = @(Find-Ui $window '\d Hz|theater|Dolby|DTS' 'ListItem') } catch { $answer.error = $_.Exception.Message }
    }
    if ($items) { $answer.error = $null }
    Get-UiTree $list | Set-Content -Encoding UTF8 (Join-Path $OutDir 'settings-list.txt')
    $answer.offered = @($items | ForEach-Object { $_.Current.Name })
    $item = $items | Where-Object { $_.Current.Name -match 'home theater' } | Select-Object -First 1
    if (-not $item) { $expand.Collapse(); throw 'home theater is not in the list' }
    $answer.chosen = "$($item.Current.Name): $(Use-Ui $item)"
    Start-Sleep -Seconds 4
    $answer.shown = @($list.GetCurrentPattern([Windows.Automation.SelectionPattern]::Pattern).Current.GetSelection() | ForEach-Object { $_.Current.Name }) -join ', '
    Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir 'settings-after.txt')
    Save-Picture 'settings-after'
} catch {
    $answer.error = $_.Exception.Message
    try { $expand.Collapse() } catch { }
}
ConvertTo-Json -InputObject $answer -Compress
