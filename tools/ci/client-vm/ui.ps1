# UI Automation for the choices a person makes on the screen. Dot-sourced by
# choose-in-*.ps1. Windows PowerShell 5.1.
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$Automation = [Windows.Automation.AutomationElement]
$Everything = [Windows.Automation.Condition]::TrueCondition
$Descendants = [Windows.Automation.TreeScope]::Descendants
$Children = [Windows.Automation.TreeScope]::Children

# A top-level window by its name.
function Wait-Window([string] $pattern, [int] $seconds = 40) {
    $limit = (Get-Date).AddSeconds($seconds)
    do {
        foreach ($window in $Automation::RootElement.FindAll($Children, $Everything)) {
            if ($window.Current.Name -match $pattern) { return $window }
        }
        Start-Sleep -Milliseconds 500
    } while ((Get-Date) -lt $limit)
    $names = foreach ($window in $Automation::RootElement.FindAll($Children, $Everything)) { "'$($window.Current.Name)' ($($window.Current.ClassName))" }
    throw "no window named $pattern; there are $($names -join ', ')"
}
function Find-Ui($from, [string] $pattern, [string] $type = '.') {
    # Asked for by type where it is one type: a page read whole can take
    # longer than UI Automation waits.
    $kind = try { [Windows.Automation.ControlType]::$type } catch { $null }
    $which = if ($kind) { New-Object Windows.Automation.PropertyCondition($Automation::ControlTypeProperty, $kind) } else { $Everything }
    foreach ($element in $from.FindAll($Descendants, $which)) {
        try {
            $now = $element.Current
            if (($now.Name -match $pattern -or $now.AutomationId -match $pattern) -and $now.ControlType.ProgrammaticName -match $type) { $element }
        } catch [Windows.Automation.ElementNotAvailableException] { continue }
    }
}
function Wait-Ui($from, [string] $pattern, [string] $type = '.', [int] $seconds = 20) {
    $limit = (Get-Date).AddSeconds($seconds)
    do {
        $found = @(Find-Ui $from $pattern $type)
        if ($found) { return $found[0] }
        Start-Sleep -Milliseconds 500
    } while ((Get-Date) -lt $limit)
}
# The whole tree as text: what to look for when a page has changed.
function Get-UiTree($element, [int] $depth = 0) {
    $now = $element.Current
    $value = $null
    if ($element.TryGetCurrentPattern([Windows.Automation.SelectionPattern]::Pattern, [ref] $value)) {
        $chosen = @($value.Current.GetSelection() | ForEach-Object { $_.Current.Name }) -join ', '
    } elseif ($element.TryGetCurrentPattern([Windows.Automation.TogglePattern]::Pattern, [ref] $value)) {
        $chosen = $value.Current.ToggleState
    } else { $chosen = '' }
    ('  ' * $depth) + ($now.ControlType.ProgrammaticName -replace '^ControlType\.', '') + " '$($now.Name)' #$($now.AutomationId)" + $(if ($chosen) { " = $chosen" }) + $(if (-not $now.IsEnabled) { ' (disabled)' })
    if ($depth -gt 40) { return }
    foreach ($child in $element.FindAll($Children, $Everything)) {
        try { Get-UiTree $child ($depth + 1) } catch [Windows.Automation.ElementNotAvailableException] { continue }
    }
}
# Presses, selects or expands an element, whichever it can.
function Use-Ui($element) {
    $pattern = $null
    foreach ($kind in 'ScrollItemPattern', 'SelectionItemPattern', 'InvokePattern', 'TogglePattern', 'ExpandCollapsePattern') {
        if (-not $element.TryGetCurrentPattern(([type]"Windows.Automation.$kind")::Pattern, [ref] $pattern)) { continue }
        switch ($kind) {
            'ScrollItemPattern' { $pattern.ScrollIntoView() }
            'SelectionItemPattern' { $pattern.Select(); return 'selected' }
            'InvokePattern' { $pattern.Invoke(); return 'pressed' }
            'TogglePattern' { $pattern.Toggle(); return 'switched' }
            'ExpandCollapsePattern' { $pattern.Expand(); return 'expanded' }
        }
    }
    throw "nothing can be done with '$($element.Current.Name)'"
}
# One key to the window in front, and the name of what it has reached. Reading
# an open list whole made UI Automation time out again and again (14 minutes on
# 2026-12-29); asking for the focused element answers at once.
Add-Type -AssemblyName System.Windows.Forms
function Press-Key([string] $key, [int] $wait = 250) {
    [Windows.Forms.SendKeys]::SendWait($key)
    Start-Sleep -Milliseconds $wait
}
function Get-FocusedName {
    for ($try = 0; $try -lt 5; $try++) {
        try { return $Automation::FocusedElement.Current.Name } catch { Start-Sleep -Milliseconds 200 }
    }
}
# To look at afterwards: the choice does not wait or fail for it.
function Save-Picture([string] $name) {
    for ($try = 1; $try -le 3; $try++) {
        try { $null = (New-Object Net.WebClient).UploadString("http://10.0.2.2:8080/shot/$name", ''); return } catch { Start-Sleep -Milliseconds 300 }
    }
}
