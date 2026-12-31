# Chooses "Dolby Atmos for home theater" in the old Sound control panel
# (mmsys.cpl: the output's Properties > Advanced > Default Format), where
# Dolby Access sends people when its own setup fails. Prints one JSON object:
# what each page offers, the choice, and what the dialog says to it.
#
# The dialogs are plain Win32 ones, which UI Automation shows here as nameless
# panes, so they are worked by their control ids and window messages.
param([Parameter(Mandatory)] [string] $OutDir)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class Win {
    delegate bool Each(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Each each, IntPtr data);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int size);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr window, uint message, IntPtr w, IntPtr l, uint flags, uint wait, out IntPtr result);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr window, uint message, IntPtr w, StringBuilder l, uint flags, uint wait, out IntPtr result);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern IntPtr GetDlgItem(IntPtr dialog, int id);
    [DllImport("user32.dll")] public static extern int GetDlgCtrlID(IntPtr window);
    [DllImport("user32.dll")] public static extern IntPtr GetParent(IntPtr window);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] public static extern bool IsWindowEnabled(IntPtr window);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
    public static List<IntPtr> Top() { var all = new List<IntPtr>(); EnumWindows((w, d) => { if (IsWindowVisible(w)) all.Add(w); return true; }, IntPtr.Zero); return all; }
    public static List<IntPtr> Children(IntPtr parent) { var all = new List<IntPtr>(); EnumChildWindows(parent, (w, d) => { all.Add(w); return true; }, IntPtr.Zero); return all; }
    public static string Class(IntPtr window) { var text = new StringBuilder(256); GetClassName(window, text, 256); return text.ToString(); }
    public static long Send(IntPtr window, uint message, long w, long l) { IntPtr result; SendMessageTimeout(window, message, new IntPtr(w), new IntPtr(l), 2, 5000, out result); return result.ToInt64(); }
    public static string Text(IntPtr window) { return Read(window, 0x000D, 1024); }              // WM_GETTEXT
    public static string Item(IntPtr box, int index) { return Read(box, 0x0148, index); }         // CB_GETLBTEXT
    static string Read(IntPtr window, uint message, long w) { IntPtr result; var text = new StringBuilder(1024); SendMessageTimeout(window, message, new IntPtr(w), text, 2, 5000, out result); return text.ToString(); }
}
'@
# To look at afterwards: the choice does not wait or fail for it.
function Save-Picture([string] $name) {
    for ($try = 1; $try -le 3; $try++) {
        try { $null = (New-Object Net.WebClient).UploadString("http://10.0.2.2:8080/shot/$name", ''); return } catch { Start-Sleep -Milliseconds 300 }
    }
}
function Wait-Dialog([string] $title, [int] $seconds = 20) {
    $limit = (Get-Date).AddSeconds($seconds)
    do {
        foreach ($window in [Win]::Top()) { if ([Win]::Class($window) -eq '#32770' -and [Win]::Text($window) -match $title) { return $window } }
        Start-Sleep -Milliseconds 300
    } while ((Get-Date) -lt $limit)
    throw "no dialog named $title"
}
# The page a property sheet shows: a dialog of its own inside it.
function Get-Page($sheet) { [Win]::Children($sheet) | Where-Object { [Win]::Class($_) -eq '#32770' -and [Win]::GetParent($_) -eq $sheet -and [Win]::IsWindowVisible($_) } | Select-Object -First 1 }
function Get-Boxes($page) { @([Win]::Children($page) | Where-Object { [Win]::Class($_) -eq 'ComboBox' -and [Win]::IsWindowVisible($_) }) }
function Get-Items($box) { $count = [Win]::Send($box, 0x0146, 0, 0); if ($count -gt 0) { 0..($count - 1) | ForEach-Object { [Win]::Item($box, $_) } } }
function Get-Current($box) { $at = [Win]::Send($box, 0x0147, 0, 0); if ($at -ge 0) { [Win]::Item($box, [int]$at) } else { '' } }
function Get-Words($window) { (@([Win]::Children($window) | Where-Object { [Win]::IsWindowVisible($_) } | ForEach-Object { [Win]::Text($_).Trim() } | Where-Object { $_ }) -join ' | ') }

$answer = [ordered]@{ pages = [ordered]@{}; offered = @(); chosen = $null; shown = $null; said = @(); after = $null; error = $null }
try {
    Get-Process SystemSettings, DolbyAccess -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Process control.exe 'mmsys.cpl'
    $sound = Wait-Dialog '^Sound$'
    $null = [Win]::SetForegroundWindow($sound)
    Start-Sleep -Seconds 2
    $page = Get-Page $sound
    $list = [Win]::GetDlgItem($page, 1000)
    # Focus on the list, then its first item. The title of the next dialog says
    # whether it was endpoint 0; if not, the one below it is tried.
    $null = [Win]::PostMessage($sound, 0x0028, $list, [IntPtr]1)          # WM_NEXTDLGCTL
    Start-Sleep -Milliseconds 500
    foreach ($key in 0x23, 0x24) {                                         # END, HOME
        $null = [Win]::PostMessage($list, 0x0100, [IntPtr]$key, [IntPtr]1)
        $null = [Win]::PostMessage($list, 0x0101, [IntPtr]$key, [IntPtr]1)
        Start-Sleep -Milliseconds 400
    }
    Save-Picture 'panel-outputs'
    $properties = [Win]::GetDlgItem($page, 1003)
    if (-not [Win]::IsWindowEnabled($properties)) { throw 'no output is selected in the list' }
    $dialog = $null
    for ($down = 0; $down -lt 8; $down++) {
        $null = [Win]::PostMessage($properties, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)   # BM_CLICK
        $dialog = Wait-Dialog '^.+ Properties$'
        if ([Win]::Text($dialog) -match '^Spatial SoftReceiver Properties$') { break }
        $null = [Win]::PostMessage($dialog, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)       # WM_CLOSE
        $dialog = $null
        Start-Sleep -Seconds 1
        $null = [Win]::PostMessage($sound, 0x0028, $list, [IntPtr]1)
        Start-Sleep -Milliseconds 400
        $null = [Win]::PostMessage($list, 0x0100, [IntPtr]0x28, [IntPtr]1)                # DOWN
        $null = [Win]::PostMessage($list, 0x0101, [IntPtr]0x28, [IntPtr]1)
        Start-Sleep -Milliseconds 400
    }
    if (-not $dialog) { throw 'the list has no Spatial SoftReceiver' }
    Start-Sleep -Seconds 1
    # General, Supported Formats, Levels, Advanced, Spatial sound on build
    # 26300. The pages have no title of their own, so the one with sample
    # rates to choose from is Advanced. Stop there: a page that has been open
    # is applied with the others, and only this one is in question.
    $advanced = $null
    $last = [IntPtr]::Zero
    for ($index = 0; $index -lt 8; $index++) {
        $null = [Win]::Send($dialog, 0x0465, $index, 0)                    # PSM_SETCURSEL
        Start-Sleep -Milliseconds 700
        $page = Get-Page $dialog
        if ($page -eq $last) { break }
        $last = $page
        $answer.pages["$index"] = @(Get-Boxes $page | ForEach-Object { "[$(Get-Current $_)] of " + ((Get-Items $_) -join '; ') })
        Save-Picture "panel-page-$index"
        if ("$($answer.pages["$index"])" -match '\d Hz') { $advanced = $index; break }
    }
    if ($null -eq $advanced) { throw 'the output has no Advanced page' }
    $null = [Win]::Send($dialog, 0x0465, $advanced, 0)
    Start-Sleep -Milliseconds 700
    $page = Get-Page $dialog
    $box = (Get-Boxes $page)[0]
    $answer.offered = @(Get-Items $box)
    $at = [array]::FindIndex([string[]]$answer.offered, [Predicate[string]] { param($one) $one -match 'home theater' })
    if ($at -lt 0) { throw 'home theater is not in the list' }
    # With the arrow keys, from the one above it: a selection set from outside
    # does not tell the page that a person has changed something.
    $null = [Win]::Send($box, 0x014E, $at - 1, 0)                          # CB_SETCURSEL
    $null = [Win]::PostMessage($dialog, 0x0028, $box, [IntPtr]1)
    Start-Sleep -Milliseconds 400
    $null = [Win]::PostMessage($box, 0x0100, [IntPtr]0x28, [IntPtr]1)      # DOWN
    $null = [Win]::PostMessage($box, 0x0101, [IntPtr]0x28, [IntPtr]1)
    Start-Sleep -Milliseconds 1000
    $answer.chosen = Get-Current $box
    Save-Picture 'panel-reached'
    $known = [Win]::Top()
    $apply = [Win]::GetDlgItem($dialog, 12321)
    if (-not [Win]::IsWindowEnabled($apply)) {
        # What a list closed by a click says: CBN_SELENDOK, then CBN_SELCHANGE.
        foreach ($code in 9, 1) { $null = [Win]::Send([Win]::GetParent($box), 0x0111, ($code -shl 16) -bor [Win]::GetDlgCtrlID($box), $box.ToInt64()) }
        Start-Sleep -Milliseconds 700
    }
    if (-not [Win]::IsWindowEnabled($apply)) { throw 'Apply is not enabled after the choice' }
    $null = [Win]::PostMessage($apply, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)
    Start-Sleep -Seconds 4
    Save-Picture 'panel-applied'
    # A question or a refusal comes as a window of its own.
    $answer.said = @([Win]::Top() | Where-Object { $_ -notin $known } | ForEach-Object { "$([Win]::Text($_)): $(Get-Words $_)" })
    $answer.shown = Get-Current $box
    $answer.after = "Apply enabled: $([Win]::IsWindowEnabled($apply))"
} catch { $answer.error = "$($_.Exception.Message) (line $($_.InvocationInfo.ScriptLineNumber))"; Save-Picture 'panel-error' }
ConvertTo-Json -InputObject $answer -Compress -Depth 4
