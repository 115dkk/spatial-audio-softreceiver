# What looking at our endpoints costs the audio service, in processor cycles
# (never merged). -What calls: each call by itself, 200 times. -What apps: the
# released app and the one of the pull request, half a minute each, settled.
param(
    [Parameter(Mandatory)] [ValidateSet('calls', 'apps')] [string] $What,
    [Parameter(Mandatory)] [ValidateSet('normal', 'home theater')] [string] $State,
    [string] $Old, [string] $New)
$ErrorActionPreference = 'Stop'
$ci = Split-Path $PSScriptRoot
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
public static class Cpu {
    [DllImport("kernel32")] static extern IntPtr OpenProcess(uint a, bool i, int p);
    [DllImport("kernel32")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32")] static extern bool QueryProcessCycleTime(IntPtr h, out ulong c);
    public static double Cycles(int pid) {
        IntPtr h = OpenProcess(0x1000, false, pid); if (h == IntPtr.Zero) return -1;
        ulong c; bool ok = QueryProcessCycleTime(h, out c); CloseHandle(h); return ok ? (double)c : -1;
    }
}
'@
$look = {
    param([int] $service, $stop)
    $first = @{}; $last = @{}; $start = $true
    do {
        foreach ($process in Get-Process) {
            if ($process.Id -ne $service -and $process.Name -notmatch '^(backgroundTaskHost|Dolby.*|audiodg|ssr_sys.*|spatial-softreceiver)$') { continue }
            $used = [Cpu]::Cycles($process.Id); if ($used -lt 0) { continue }
            $key = "$($process.Name -replace '^ssr_sys.*|^spatial-soft.*', 'caller') $($process.Id)"
            if (-not $first.ContainsKey($key)) { $first[$key] = if ($start) { $used } else { 0.0 } }
            $last[$key] = $used
        }
        $start = $false
    } until ($stop.WaitOne(250))
    $sums = @{}
    foreach ($key in $last.Keys) { $sums[($key -split ' ')[0]] += $last[$key] - $first[$key] }
    $sums
}
$service = (Get-CimInstance Win32_Service -Filter "Name='Audiosrv'").ProcessId
$mhz = (Get-CimInstance Win32_Processor | Select-Object -First 1).MaxClockSpeed
function Measure-Cycles([scriptblock] $work) {
    $stop = New-Object Threading.ManualResetEvent $false
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $job = Start-ThreadJob $look -ArgumentList $service, $stop
    try { $null = & $work } finally { $null = $stop.Set() }
    $sums = $job | Wait-Job | Receive-Job
    Remove-Job $job
    [pscustomobject]@{ sums = $sums; seconds = $clock.Elapsed.TotalSeconds }
}
function Show([string] $label, $seen, [double] $calls) {
    $parts = foreach ($name in 'svchost', 'audiodg', 'backgroundTaskHost', 'caller') {
        $ms = [double]$seen.sums[$name] / $mhz / 1000
        if ($calls) { '{0} {1:N3} ms a call' -f $name, ($ms / $calls) } else { '{0} {1:N2} %' -f $name, ($ms / 10 / $seen.seconds) }
    }
    'RESULT {0} | {1} | {2:N0} s | {3}' -f $State, $label, $seen.seconds, ($parts -join ', ')
}
"build $([Environment]::OSVersion.Version), $mhz MHz, audio service $service"
if ($State -eq 'home theater') {
    winget install --id 9N0866FS04W8 --source msstore --accept-source-agreements --accept-package-agreements --silent --disable-interactivity | Select-Object -Last 1
    $said = powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'spatial-format.ps1') -Endpoint 0 -Set DolbyAtmosForHomeTheater | ConvertFrom-Json
    "endpoint 0: $($said.set.status), active $($said.active)"
    if ($said.active -ne 'DolbyAtmosForHomeTheater') { throw 'home theater is not on' }
    Start-Sleep -Seconds 20
}
Show 'nothing at all' (Measure-Cycles { Start-Sleep -Seconds 10 })
if ($What -eq 'calls') {
    foreach ($phase in 'nothing', 'our devices', 'all rows', 'format of a kept device', 'device by id and its format', 'spatial sound', 'spatial sound, kept', 'nothing') {
        $env:SSR_COST = $phase
        $seen = Measure-Cycles { $script:out = cargo test --locked --release -q -p ssr-sys --lib -- --ignored --exact host::tests::cost --nocapture 2>&1; if ($LASTEXITCODE) { throw ($script:out -join "`n") } }
        Show $phase $seen 200
        if (-not $told) { $told = $script:out -match 'COST'; $told }
    }
} else {
    $folder = (New-Item -ItemType Directory -Force (Join-Path $env:LOCALAPPDATA 'Spatial SoftReceiver')).FullName
    $settings = @{ version = 1; settings = @{ language = 'en'; skin = 'standard'; output = @{ id = '{0.0.0.00000000}.{11111111-2222-3333-4444-555555555555}'; name = 'Speakers' } } }
    foreach ($which in 'released', 'this branch', 'released', 'this branch') {
        [IO.File]::WriteAllText((Join-Path $folder 'settings.json'), (ConvertTo-Json $settings -Depth 5), (New-Object Text.UTF8Encoding($false)))
        $app = if ($which -eq 'released') { $Old } else { $New }
        $begin = Measure-Cycles { $null = Start-Process $app -WorkingDirectory (Split-Path $app) -PassThru; Start-Sleep -Seconds 15 }
        Show "$which, its first 15 s" $begin
        Show "$which, afterwards" (Measure-Cycles { Start-Sleep -Seconds 30 })
        "alive: $(@(Get-Process spatial-softreceiver -ErrorAction SilentlyContinue).Count)"
        foreach ($name in 'ssr-guard', 'spatial-softreceiver') { Get-Process $name -ErrorAction SilentlyContinue | Stop-Process -Force }
        Start-Sleep -Seconds 2
    }
    Get-Content (Join-Path $folder 'app.log') -Tail 12 -ErrorAction SilentlyContinue
}
