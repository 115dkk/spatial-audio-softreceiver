# Runs the app's smoke test (`cargo run -p spatial-softreceiver -- --smoke N`,
# ADR 0001) and prints what WebView2 looks like when the app is still there
# after -DumpAfter seconds, and again when the test failed. The test is the
# app's own: this script ends with cargo's exit code and changes nothing about
# when it passes. CI only.
#
#   ./tools/ci/app-smoke.ps1 -Build release -Features spatial-softreceiver/updater
#
# A smoke that passes has its snapshot request 0.1 to 0.6 s after the window
# is up. Between 2026-10-29 and 2026-12-03 three windows-2022 jobs out of 76
# got none in 90 s (and none of 161 on the other Windows images), and the log
# held nothing but that sentence: no runtime version, no process list, no app
# log. What is printed here is what could tell why the next time: whether the
# app had a WebView2 browser process under it while it waited, which runtime
# was installed and whether Edge Update was at work.
param(
    [ValidateSet('debug', 'release')] [string] $Build = 'debug',
    [string] $Features = '',
    # The app's own limit (`--smoke N`).
    [int] $Seconds = 90,
    # The app is called stuck when it is still running this long after it
    # appeared.
    [int] $DumpAfter = 20
)
$ErrorActionPreference = 'Continue'
$AppName = 'spatial-softreceiver'
# The WebView2 Runtime's id with Edge Update.
$RuntimeClient = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'

# Nothing printed here may change the test's result.
function Show([string] $title, [scriptblock] $body) {
    Write-Host "::group::$title"
    try { & $body } catch { Write-Host "  (could not be read: $($_.Exception.Message))" }
    Write-Host '::endgroup::'
}

function Show-Runtime {
    foreach ($root in 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate', 'HKLM:\SOFTWARE\Microsoft\EdgeUpdate', 'HKCU:\Software\Microsoft\EdgeUpdate') {
        $client = Get-ItemProperty -LiteralPath "$root\Clients\$RuntimeClient" -ErrorAction SilentlyContinue
        if ($client) { Write-Host "  ${root}: WebView2 Runtime pv=$($client.pv) name=$($client.name)" }
        else { Write-Host "  ${root}: no WebView2 Runtime client" }
    }
    foreach ($folder in "${env:ProgramFiles(x86)}\Microsoft\EdgeWebView\Application", "$env:ProgramFiles\Microsoft\EdgeWebView\Application",
        "${env:ProgramFiles(x86)}\Microsoft\EdgeUpdate") {
        if (-not (Test-Path -LiteralPath $folder)) { Write-Host "  ${folder}: not there"; continue }
        Write-Host "  ${folder}:"
        Get-ChildItem -LiteralPath $folder -ErrorAction SilentlyContinue | Sort-Object LastWriteTimeUtc | ForEach-Object {
            Write-Host ('    {0:yyyy-MM-dd HH:mm:ss}Z  {1}' -f $_.LastWriteTimeUtc, $_.Name)
        }
    }
    Write-Host "  WEBVIEW2_BROWSER_EXECUTABLE_FOLDER=$env:WEBVIEW2_BROWSER_EXECUTABLE_FOLDER"
}

# The app's descendants, and every WebView2, Edge and Edge Update process
# whoever started it.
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
        $mine = [bool]$under[[int]$p.ProcessId]
        if (-not $mine -and $p.Name -notmatch 'msedgewebview2|MicrosoftEdgeUpdate|msedge|^setup\.exe$|elevation_service') { continue }
        $line = [string]$p.CommandLine
        if ($line.Length -gt 260) { $line = $line.Substring(0, 260) + ' ...' }
        $started = if ($p.CreationDate) { $p.CreationDate.ToUniversalTime().ToString('HH:mm:ss') } else { '?' }
        Write-Host ("  {0} {1,6} parent {2,6} started {3}Z {4} | {5}" -f $(if ($mine) { 'app' } else { '   ' }), $p.ProcessId, $p.ParentProcessId, $started, $p.Name, $line)
        $shown++
    }
    if (-not $shown) { Write-Host '  no such process' }
    $app = Get-Process -Id $root -ErrorAction SilentlyContinue
    if ($app) {
        Write-Host "  the app: responding=$($app.Responding) window handle=$($app.MainWindowHandle) title='$($app.MainWindowTitle)' threads=$($app.Threads.Count)"
    }
}

function Show-AppLog {
    $log = Join-Path $env:LOCALAPPDATA 'Spatial SoftReceiver\app.log'
    if (-not (Test-Path -LiteralPath $log)) { Write-Host "  no $log"; return }
    Get-Content -LiteralPath $log -Tail 40 -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "  $_" }
}

function Show-Aftermath {
    $data = Join-Path $env:LOCALAPPDATA 'io.github.115dkk.spatial-softreceiver\EBWebView'
    if (Test-Path -LiteralPath $data) {
        $reports = @(Get-ChildItem -LiteralPath (Join-Path $data 'Crashpad\reports') -ErrorAction SilentlyContinue)
        Write-Host "  WebView2 user data folder: there, $($reports.Count) crash reports"
    } else {
        Write-Host "  WebView2 user data folder: not there ($data)"
    }
    $updateLog = Join-Path $env:ProgramData 'Microsoft\EdgeUpdate\Log\MicrosoftEdgeUpdate.log'
    if (Test-Path -LiteralPath $updateLog) {
        Write-Host "  Edge Update's log, the last lines ($('{0:yyyy-MM-dd HH:mm:ss}Z' -f (Get-Item -LiteralPath $updateLog).LastWriteTimeUtc)):"
        Get-Content -LiteralPath $updateLog -Tail 25 -ErrorAction SilentlyContinue | ForEach-Object {
            $text = [string]$_
            if ($text.Length -gt 300) { $text = $text.Substring(0, 300) + ' ...' }
            Write-Host "    $text"
        }
    } else {
        Write-Host "  no Edge Update log at $updateLog"
    }
    foreach ($task in Get-ScheduledTask -TaskName 'MicrosoftEdgeUpdate*' -ErrorAction SilentlyContinue) {
        $info = $task | Get-ScheduledTaskInfo -ErrorAction SilentlyContinue
        Write-Host "  task $($task.TaskName): $($task.State), last run $($info.LastRunTime), result $($info.LastTaskResult)"
    }
    foreach ($service in Get-Service -Name 'edgeupdate*' -ErrorAction SilentlyContinue) {
        Write-Host "  service $($service.Name): $($service.Status), $($service.StartType)"
    }
    Write-Host '  Application log, the last 15 minutes (errors, warnings and anything naming WebView2, Edge or the app):'
    $events = Get-WinEvent -FilterHashtable @{ LogName = 'Application'; StartTime = (Get-Date).AddMinutes(-15) } -ErrorAction SilentlyContinue |
        Where-Object { $_.Level -in 1, 2, 3 -or $_.Message -match 'webview|msedge|EdgeUpdate|spatial-softreceiver' } | Select-Object -First 15
    foreach ($entry in $events) {
        $text = ([string]$entry.Message -replace '\s+', ' ')
        if ($text.Length -gt 300) { $text = $text.Substring(0, 300) + ' ...' }
        Write-Host ('    {0:HH:mm:ss}Z {1} id {2}: {3}' -f $entry.TimeCreated.ToUniversalTime(), $entry.ProviderName, $entry.Id, $text)
    }
    if (-not $events) { Write-Host '    none' }
}

Show 'WebView2 runtime before the smoke' { Show-Runtime }

$arguments = @('run', '--locked', '-p', $AppName)
if ($Build -eq 'release') { $arguments += '--release' }
if ($Features) { $arguments += @('--features', $Features) }
$arguments += @('--', '--smoke', "$Seconds")
Write-Host "cargo $($arguments -join ' ')"
$cargo = Start-Process -FilePath 'cargo' -ArgumentList $arguments -NoNewWindow -PassThru
# Without the handle the exit code is lost once the process is gone.
$null = $cargo.Handle

# cargo builds first; the clock for "stuck" starts when the app is there.
$seen = $null
$dumped = $false
while (-not $cargo.WaitForExit(500)) {
    $app = Get-Process -Name $AppName -ErrorAction SilentlyContinue | Select-Object -First 1
    if (-not $app) { continue }
    if (-not $seen) { $seen = Get-Date; continue }
    if (-not $dumped -and ((Get-Date) - $seen).TotalSeconds -ge $DumpAfter) {
        $dumped = $true
        $id = $app.Id
        Show "The app is still running $DumpAfter s after it appeared: its processes and WebView2's" { Show-Processes $id }
        Show 'WebView2 runtime while the app waits' { Show-Runtime }
        Show 'app.log while the app waits' { Show-AppLog }
    }
}
$cargo.WaitForExit()
$code = $cargo.ExitCode
if ($code -ne 0) {
    Show 'WebView2 runtime after the failed smoke' { Show-Runtime }
    Show 'After the failed smoke: user data folder, Edge Update, Application log' { Show-Aftermath }
    Show 'app.log after the failed smoke' { Show-AppLog }
}
# A pwsh step reports any failure of this script as exit code 1 (pwsh -Command
# does that to codes other than 0); cargo's own line above has the real one.
exit $code
