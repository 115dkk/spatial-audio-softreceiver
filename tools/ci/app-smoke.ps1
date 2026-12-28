# Runs the app's smoke test (`cargo run -p spatial-softreceiver -- --smoke N`,
# ADR 0001, 0048) and takes a picture of its window. The test is the app's own:
# it passes once the window has drawn the screen, and this script ends with
# cargo's exit code and changes nothing about when it passes. CI only.
#
#   ./tools/ci/app-smoke.ps1 -Build release -Features spatial-softreceiver/updater -Pictures out
#
# The runners are the only Windows this app is seen on before a release, so the
# picture is kept from a smoke that passes too: SSR_SMOKE_HOLD keeps the window
# up for a few seconds after it has passed. When the app is still there after
# -DumpAfter seconds, or the test failed, the script prints what could tell
# why: the app's processes, the display adapters (the runners have no GPU, so
# Direct3D draws with WARP), its log and Windows' own.
param(
    [ValidateSet('debug', 'release')] [string] $Build = 'debug',
    [string] $Features = '',
    # The app's own limit (`--smoke N`).
    [int] $Seconds = 90,
    # How long the window stays after the smoke has passed.
    [int] $Hold = 10,
    # The app is called stuck when it is still running this long after it
    # appeared.
    [int] $DumpAfter = 30,
    # A folder for the pictures of the window and of the whole screen. None
    # are taken without it. The screen's picture shows whatever is on the
    # desktop, so this is for runners.
    [string] $Pictures = '',
    # Windows' text size in percent (Settings > Accessibility > Text size) for
    # this run. The app's log must name it, and then the size it goes back to
    # while the window is open. 0 leaves the setting alone.
    [ValidateRange(0, 225)] [int] $TextSize = 0
)
$ErrorActionPreference = 'Continue'
$AppName = 'spatial-softreceiver'

# Nothing printed here may change the test's result.
function Show([string] $title, [scriptblock] $body) {
    Write-Host "::group::$title"
    try { & $body } catch { Write-Host "  (could not be read: $($_.Exception.Message))" }
    Write-Host '::endgroup::'
}

function Show-Display {
    foreach ($adapter in Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue) {
        Write-Host "  $($adapter.Name), driver $($adapter.DriverVersion), $($adapter.CurrentHorizontalResolution)x$($adapter.CurrentVerticalResolution)"
    }
}

# The app and its descendants.
function Show-Processes([int] $root) {
    $all = @(Get-CimInstance Win32_Process -ErrorAction SilentlyContinue)
    $under = @{ $root = $true }
    do {
        $grew = $false
        foreach ($p in $all) {
            if ($under[[int]$p.ParentProcessId] -and -not $under[[int]$p.ProcessId]) { $under[[int]$p.ProcessId] = $true; $grew = $true }
        }
    } while ($grew)
    $shown = 0
    foreach ($p in $all | Sort-Object CreationDate) {
        if (-not $under[[int]$p.ProcessId]) { continue }
        $line = [string]$p.CommandLine
        if ($line.Length -gt 260) { $line = $line.Substring(0, 260) + ' ...' }
        $started = if ($p.CreationDate) { $p.CreationDate.ToUniversalTime().ToString('HH:mm:ss') } else { '?' }
        Write-Host ("  {0,6} parent {1,6} started {2}Z {3} | {4}" -f $p.ProcessId, $p.ParentProcessId, $started, $p.Name, $line)
        $shown++
    }
    if (-not $shown) { Write-Host '  no such process' }
    $app = Get-Process -Id $root -ErrorAction SilentlyContinue
    if ($app) {
        Write-Host "  the app: responding=$($app.Responding) window handle=$($app.MainWindowHandle) title='$($app.MainWindowTitle)' threads=$($app.Threads.Count)"
    }
}

# Compiling this takes seconds, in which the app would be gone: call it before
# the app starts.
function Initialize-Pictures {
    Add-Type -AssemblyName System.Drawing
    Add-Type -Namespace SsrSmoke -Name Native -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out RECT rect);
[DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);
[DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
[StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
'@
}

# PrintWindow asks the window to draw itself (2: also what the GPU composes,
# which is where the app draws); the screen copy is there in case that comes
# back black.
function Save-Pictures([int] $root, [string] $folder) {
    $null = New-Item -ItemType Directory -Force -Path $folder
    $window = (Get-Process -Id $root).MainWindowHandle
    if ($window -eq [IntPtr]::Zero) {
        Write-Host '  the app has no window to take a picture of'
    } else {
        $rect = New-Object SsrSmoke.Native+RECT
        $null = [SsrSmoke.Native]::GetWindowRect($window, [ref]$rect)
        $width = [Math]::Max(1, $rect.Right - $rect.Left)
        $height = [Math]::Max(1, $rect.Bottom - $rect.Top)
        $bitmap = New-Object System.Drawing.Bitmap $width, $height
        $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
        $dc = $graphics.GetHdc()
        $printed = [SsrSmoke.Native]::PrintWindow($window, $dc, 2)
        $graphics.ReleaseHdc($dc)
        $graphics.Dispose()
        $file = Join-Path $folder 'window.png'
        $bitmap.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
        $bitmap.Dispose()
        Write-Host "  window ${width}x${height} at ($($rect.Left), $($rect.Top)), PrintWindow=$printed -> $file"
    }
    $width = [SsrSmoke.Native]::GetSystemMetrics(0)
    $height = [SsrSmoke.Native]::GetSystemMetrics(1)
    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen(0, 0, 0, 0, $bitmap.Size)
    $graphics.Dispose()
    $file = Join-Path $folder 'screen.png'
    $bitmap.Save($file, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
    Write-Host "  screen ${width}x${height} -> $file"
}

function Show-AppLog {
    $log = Join-Path $env:LOCALAPPDATA 'Spatial SoftReceiver\app.log'
    if (-not (Test-Path -LiteralPath $log)) { Write-Host "  no $log"; return }
    Get-Content -LiteralPath $log -Tail 40 -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "  $_" }
}

function Show-Aftermath {
    Write-Host '  Application log, the last 15 minutes (errors, warnings and anything naming the app):'
    $events = Get-WinEvent -FilterHashtable @{ LogName = 'Application'; StartTime = (Get-Date).AddMinutes(-15) } -ErrorAction SilentlyContinue |
        Where-Object { $_.Level -in 1, 2, 3 -or $_.Message -match 'spatial-softreceiver' } | Select-Object -First 15
    foreach ($entry in $events) {
        $text = ([string]$entry.Message -replace '\s+', ' ')
        if ($text.Length -gt 300) { $text = $text.Substring(0, 300) + ' ...' }
        Write-Host ('    {0:HH:mm:ss}Z {1} id {2}: {3}' -f $entry.TimeCreated.ToUniversalTime(), $entry.ProviderName, $entry.Id, $text)
    }
    if (-not $events) { Write-Host '    none' }
}

# The value behind the slider in Windows' settings, and the message that goes
# round when a setting has changed.
$TextSizeKey = 'HKCU:\Software\Microsoft\Accessibility'
function Set-TextSize([int] $percent) {
    $null = New-Item -Path $TextSizeKey -Force -ErrorAction SilentlyContinue
    Set-ItemProperty -Path $TextSizeKey -Name TextScaleFactor -Value $percent -Type DWord
}

# How often the app's log named this size.
function Measure-TextSize([int] $percent) {
    $log = Join-Path $env:LOCALAPPDATA 'Spatial SoftReceiver\app.log'
    @(Select-String -LiteralPath $log -SimpleMatch "the text size of Windows is $percent %" -ErrorAction SilentlyContinue).Count
}

Show 'Display adapters' { Show-Display }
if ($Pictures) { Show 'What takes the pictures' { Initialize-Pictures } }

$arguments = @('run', '--locked', '-p', $AppName)
if ($Build -eq 'release') { $arguments += '--release' }
if ($Features) { $arguments += @('--features', $Features) }
$arguments += @('--', '--smoke', "$Seconds")
Write-Host "cargo $($arguments -join ' ')"
$env:SSR_SMOKE_HOLD = "$Hold"
if ($TextSize) {
    $before = (Measure-TextSize $TextSize), (Measure-TextSize 100)
    Set-TextSize $TextSize
}
$cargo = Start-Process -FilePath 'cargo' -ArgumentList $arguments -NoNewWindow -PassThru
# Without the handle the exit code is lost once the process is gone.
$null = $cargo.Handle

# cargo builds first; the clocks start when the app is there.
$seen = $null
$pictured = $false
$dumped = $false
while (-not $cargo.WaitForExit(500)) {
    $app = Get-Process -Name $AppName -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $app) { continue }
    if (-not $seen) { $seen = Get-Date; continue }
    $age = ((Get-Date) - $seen).TotalSeconds
    if ($Pictures -and -not $pictured -and $age -ge 3 -and $app.MainWindowHandle -ne [IntPtr]::Zero) {
        $pictured = $true
        $id = $app.Id
        Show 'Pictures of the window' { Save-Pictures $id $Pictures }
        if ($TextSize) { Set-TextSize 100 }
    }
    if (-not $dumped -and $age -ge $DumpAfter) {
        $dumped = $true
        $id = $app.Id
        Show "The app is still running $DumpAfter s after it appeared: its processes" { Show-Processes $id }
        Show 'app.log while the app waits' { Show-AppLog }
        if ($Pictures) { Show 'Pictures of the waiting app' { Save-Pictures $id (Join-Path $Pictures 'waiting') } }
    }
}
$cargo.WaitForExit()
$code = $cargo.ExitCode
if ($code -eq 0) {
    Show 'app.log of the smoke that passed' { Show-AppLog }
} else {
    Show 'After the failed smoke: Application log' { Show-Aftermath }
    Show 'app.log after the failed smoke' { Show-AppLog }
}
if ($TextSize) {
    Set-TextSize 100
    $told = (Measure-TextSize $TextSize) - $before[0]
    $changed = (Measure-TextSize 100) - $before[1]
    Write-Host "app-smoke: the app started at $TextSize % ($told times in its log) and followed the change to 100 % ($changed times)"
    if ($code -eq 0 -and (-not $told -or -not $changed)) {
        Write-Host '::error::the app does not follow the text size of Windows'
        $code = 1
    }
}
# A pwsh step reports any failure of this script as exit code 1 (pwsh -Command
# does that to codes other than 0); cargo's own line above has the real one.
exit $code
