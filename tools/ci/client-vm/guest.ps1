# What the installed Windows does in the machine of client-vm.yml: it turns
# test signing on, installs the driver test kit and Dolby Access, and chooses
# "Dolby Atmos for home theater" on our endpoint 0 in each way a person can,
# recording what Windows says meanwhile (format-list-probe.ps1). After each it
# asks our own programs whether that output still has sound, and the app tells
# it and puts it right (ADR 0051). Everything it finds goes to host.py. A step
# that fails is reported and the next one runs: the point is to see how far
# each way gets.
param([ValidateSet('start', 'work')] [string] $Phase = 'start')
$ErrorActionPreference = 'Stop'
$Url = 'http://10.0.2.2:8080'
$Root = 'C:\ssr'
$Out = (New-Item -ItemType Directory -Force (Join-Path $Root 'out')).FullName
$web = New-Object Net.WebClient
$web.Encoding = [Text.Encoding]::UTF8
$env:SSR_LANG = 'en'
# format-list-probe.ps1 writes to the job's summary when there is one.
$env:GITHUB_STEP_SUMMARY = ''

# The host closes each connection, and a request that meets the close fails.
# Now and then QEMU's network turns one away as well; a run that had done
# everything was lost to that when it said so. Tries for about a minute.
function Ask([scriptblock] $request) {
    for ($try = 1; ; $try++) {
        try { return & $request } catch { if ($try -ge 16) { throw }; Start-Sleep -Milliseconds ([Math]::Min(5000, 300 * $try * $try)) }
    }
}
function Tell([scriptblock] $request) { $null = Ask $request }
function Say([string] $text) { Tell { $web.UploadString("$Url/log", $text) } }
function Send([string] $path, [string] $name = (Split-Path $path -Leaf)) {
    if (Test-Path -LiteralPath $path) { Tell { $web.UploadData("$Url/out/$name", 'PUT', [IO.File]::ReadAllBytes($path)) } }
}
function Save([string] $name, $value) {
    $path = Join-Path $Out $name
    [IO.File]::WriteAllText($path, $(if ($value -is [string]) { $value } else { ConvertTo-Json -InputObject $value -Depth 8 }), (New-Object Text.UTF8Encoding($false)))
    Send $path
}
function Shot([string] $name) { Tell { $web.UploadString("$Url/shot/$name", '') } }
$script:Failed = @()
function Step([string] $name, [scriptblock] $work) {
    Say "== $name"
    $clock = [Diagnostics.Stopwatch]::StartNew()
    # Kept as it comes, so a step that fails still shows what it said before.
    $said = New-Object Collections.Generic.List[object]
    $problem = ''
    try { & $work *>&1 | ForEach-Object { $said.Add($_) } }
    catch {
        $script:Failed += $name
        $problem = "!! ${name}: $($_.Exception.Message)`n$($_.ScriptStackTrace)"
    }
    $text = ($said | Out-String -Width 4000).TrimEnd()
    if ($text) { Say $text }
    if ($problem) { Say $problem }
    Say "-- $name took $([int]$clock.Elapsed.TotalSeconds) s"
}
# Every stored value of our endpoint, so two states can be compared.
function Get-EndpointValues([string] $id) {
    $guid = $id.Substring($id.LastIndexOf('{'))
    $base = "SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render\$guid"
    $values = [ordered]@{}
    $queue = New-Object Collections.Queue
    $queue.Enqueue('')
    while ($queue.Count) {
        $at = $queue.Dequeue()
        $key = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey("$base$at")
        if (-not $key) { continue }
        foreach ($name in $key.GetValueNames() | Sort-Object) {
            $value = $key.GetValue($name, $null, 'DoNotExpandEnvironmentNames')
            $values["$at\$name"] = "$($key.GetValueKind($name)) " + $(if ($value -is [byte[]]) { [BitConverter]::ToString($value).Replace('-', '').ToLowerInvariant() } else { @($value) -join ' | ' })
        }
        foreach ($name in $key.GetSubKeyNames()) { $queue.Enqueue("$at\$name") }
        $key.Close()
    }
    $values
}

if ($Phase -eq 'start') {
    $version = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
    Say "Windows $($version.EditionID) $($version.DisplayVersion), build $($version.CurrentBuild).$($version.UBR)"
    Step 'Test signing, and guest.ps1 again after the restart' {
        # The scripts run in PowerShell 7 on the runners, so they do here.
        Tell { $web.DownloadFile("$Url/pwsh.zip", "$Root\pwsh.zip") }
        Expand-Archive -LiteralPath "$Root\pwsh.zip" -DestinationPath "$Root\pwsh" -Force
        & bcdedit.exe /set testsigning on
        if ($LASTEXITCODE) { throw "bcdedit exited $LASTEXITCODE" }
        & powercfg.exe /change monitor-timeout-ac 0
        & powercfg.exe /change standby-timeout-ac 0
        $user = "$env:COMPUTERNAME\$env:USERNAME"
        $null = Register-ScheduledTask -TaskName 'ssr-guest' -Force `
            -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $user) `
            -Principal (New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Highest) `
            -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)) `
            -Action (New-ScheduledTaskAction -Execute "$Root\pwsh\pwsh.exe" -Argument "-NoProfile -ExecutionPolicy Bypass -File $Root\guest.ps1 -Phase work")
    }
    if ($script:Failed) { Tell { $web.UploadString("$Url/done", 'failed: test signing') }; exit 1 }
    Restart-Computer -Force
    exit 0
}

Unregister-ScheduledTask -TaskName 'ssr-guest' -Confirm:$false
Say 'restarted; the desktop is there'
$kit = Join-Path $Root 'kit'
$ci = Join-Path $Root 'ci'
$tools = Join-Path $Root 'tools'
Step 'Fetch the kit, the tools and the scripts' {
    foreach ($name in 'kit', 'tools', 'ci', 'winget') {
        $zip = Join-Path $Root "$name.zip"
        Tell { $web.DownloadFile("$Url/$name.zip", $zip) }
        Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $Root $name) -Force
    }
    $script:kit = (Get-ChildItem $kit -Recurse -Filter install.ps1 | Select-Object -First 1).DirectoryName
    $script:live = (Get-ChildItem $tools -Recurse -Filter ssr-live.exe | Select-Object -First 1).FullName
    "kit $script:kit`nssr-live $script:live"
}
# Up to v0.34.0 every program we ship needed VCRUNTIME140.dll, which a new
# Windows does not have; no runner showed it, because they all have Visual
# Studio. This machine is where it shows.
Step 'Our tools start on a new Windows' {
    "VCRUNTIME140.dll in System32: $(Test-Path "$env:SystemRoot\System32\vcruntime140.dll")"
    $version = & $script:live --version
    $script:runtimeMissing = $LASTEXITCODE -ne 0
    if ($script:runtimeMissing) { throw ('ssr-live ended with 0x{0:X8}' -f $LASTEXITCODE) }
    $version
}
Step 'Install the test-signed driver (the kit''s install.ps1)' {
    & powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $script:kit 'install.ps1')
    if ($LASTEXITCODE) { throw "install.ps1 exited $LASTEXITCODE" }
}
. (Join-Path $ci 'endpoints.ps1')
$script:zero = $null
Step 'Our endpoint 0' {
    $script:zero = @(Get-SpatialEndpoints | Where-Object { $_.endpoint -eq 0 })[0]
    $script:zero | ConvertTo-Json -Compress
}
function Save-State([string] $label) {
    Save "endpoint0-$label.json" (Get-EndpointValues $script:zero.id)
    $state = & powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'spatial-format.ps1') -All
    Save "spatial-$label.json" ([string]($state -join "`n"))
    $one = @(($state | ConvertFrom-Json).endpoints | Where-Object { $_.ours -eq 0 })[0]
    "${label}: active $($one.active), default $($one.default), device format $($one.device_format | ConvertTo-Json -Compress)"
    "formats Windows cached: $(& (Join-Path $ci 'format-cache.ps1') -MmDeviceId $script:zero.id)"
}
# Whether our programs say that no sound comes through endpoint 0, against what
# a script of its own reads (Save-State). The two must agree, in both
# directions: a warning where home theater works is as wrong as none here.
function Get-Silence {
    $rows = @((& $script:live host formats | ConvertFrom-Json).endpoints | Where-Object { $_.endpoint -eq 0 -and $_.state -eq 'active' })
    if ($LASTEXITCODE -or $rows.Count -ne 1) { throw "ssr-live host formats: $($rows.Count) active endpoint 0, exit $LASTEXITCODE" }
    $rows[0]
}
function Test-Silence([string] $label) {
    $row = Get-Silence
    $state = Get-Content -Raw (Join-Path $Out "spatial-$label.json") | ConvertFrom-Json
    $one = @($state.endpoints | Where-Object { $_.ours -eq 0 })[0]
    $encoded = $one.device_format.subformat -match '0cea-0010-8000-00aa00389b71'
    $expected = $encoded -and $one.spatial_supported -and $one.active -eq 'none'
    "${label}: our programs say silent $($row.silent); device format encoded $encoded, active spatial format $($one.active), spatial sound supported $($one.spatial_supported)"
    if ($row.silent -ne $expected) { throw "silent is $($row.silent), and should be $expected" }
}
# Where each driver was loaded, so that host.py can say what a machine that froze
# was running. Windows 11 24H2 gives the addresses only with the debug privilege.
Step 'Where the drivers are' {
    [Diagnostics.Process]::EnterDebugMode()
    Add-Type -Namespace Win32 -Name Drivers -MemberDefinition @'
[DllImport("psapi", SetLastError = true)] public static extern bool EnumDeviceDrivers([Out] IntPtr[] bases, uint bytes, out uint needed);
[DllImport("psapi", CharSet = CharSet.Unicode)] public static extern uint GetDeviceDriverBaseNameW(IntPtr one, System.Text.StringBuilder name, uint length);
'@
    $bases = New-Object IntPtr[] 2048
    $needed = [uint32]0
    if (-not [Win32.Drivers]::EnumDeviceDrivers($bases, 8 * $bases.Length, [ref] $needed)) { throw 'Windows does not list its drivers' }
    $lines = foreach ($base in $bases[0..($needed / 8 - 1)]) {
        $name = New-Object Text.StringBuilder 260
        $null = [Win32.Drivers]::GetDeviceDriverBaseNameW($base, $name, 260)
        '{0:x} {1}' -f $base.ToInt64(), $name
    }
    Save 'drivers.txt' ($lines -join "`n")
    "$($lines.Count) drivers; $(@($lines -match 'spatialsoftreceiver|ntoskrnl') -join ', ')"
    if (-not ($lines -match '^[1-9a-f][0-9a-f]+ spatialsoftreceiver')) { throw 'our driver is not in the list with an address' }
}
# What of a ten-second tone reaches each of our outputs, in bytes by endpoint.
# By endpoint, because a player that cannot open the default output may go on to
# another one: with endpoint 0 silent the tone arrived at 1, at 2 or at none
# of ours, by machine (2026-12-31). The recorder reports every second, so the last one may be missing.
function Measure-Tone([string] $label) {
    $dump = Join-Path $Out "tone-$label.ssrdump"
    $tone = @(Get-ChildItem $Out -Recurse -Filter tone.wav)[0].FullName
    $ring = Start-Process $script:live -PassThru -NoNewWindow -RedirectStandardError "$dump.err" -RedirectStandardOutput "$dump.out" -ArgumentList 'record', '--out', $dump, '--seconds', '14'
    $null = $ring.Handle
    Start-Sleep -Seconds 2
    # In a process of its own: a stream that never starts must not hold this one.
    $player = Start-Process powershell.exe -PassThru -NoNewWindow -ArgumentList '-NoProfile', '-NonInteractive', '-Command', "(New-Object Media.SoundPlayer '$tone').PlaySync()"
    if (-not $player.WaitForExit(16000)) { $player.Kill() }
    if (-not $ring.WaitForExit(30000)) { $ring.Kill(); throw 'the recorder did not end' }
    # With nothing for any of the endpoints it says so and exits 1.
    if ($ring.ExitCode -and -not (Select-String -LiteralPath "$dump.err" -SimpleMatch 'no data arrived' -Quiet)) { throw "the recorder exited $($ring.ExitCode): $(Get-Content -Raw "$dump.err")" }
    Remove-Item $dump
    $bytes = @{}
    foreach ($line in Get-Content "$dump.err") {
        if ($line -match 'endpoint (\d+): (\d+) payload bytes') { $bytes[[int] $Matches[1]] = [long] $Matches[2] }
    }
    if (-not $bytes.ContainsKey(0)) { throw "the recorder said nothing about endpoint 0: $(Get-Content -Raw "$dump.err")" }
    $bytes
}
Step 'The endpoint as installed' { Save-State 'installed'; Test-Silence 'installed'; Shot 'desktop' }

# The winget on the ISO (1.6) knows only the Store's old certificate and stops
# with 0x8A15005E, so it is brought up to date first.
Step 'winget' {
    "as installed: $(& winget --version)"
    # In Windows PowerShell, whose own Appx module it is.
    & powershell.exe -NoProfile -NonInteractive -Command {
        param($folder)
        $ErrorActionPreference = 'Stop'
        $needs = @(Get-ChildItem (Join-Path $folder 'x64') -File | ForEach-Object FullName)
        Add-AppxPackage -Path (Get-ChildItem $folder -Filter *.msixbundle).FullName -DependencyPath $needs -ForceApplicationShutdown
    } -args (Join-Path $Root 'winget')
    if ($LASTEXITCODE) { throw "Add-AppxPackage failed ($LASTEXITCODE)" }
    $env:PATH += ";$env:LOCALAPPDATA\Microsoft\WindowsApps"
    "now: $(& winget --version)"
}
function Install-Package([string] $id, [string] $source) {
    for ($try = 1; $try -le 3; $try++) {
        & winget install --id $id --source $source --accept-source-agreements --accept-package-agreements --silent --disable-interactivity |
            Where-Object { $_ -match '\w' } | Select-Object -Last 8
        if ($LASTEXITCODE -eq 0) { return }
        '{0}: winget exited 0x{1:X8}' -f $id, $LASTEXITCODE
        Start-Sleep -Seconds 20
    }
    throw "$id was not installed"
}
# So that the rest can be looked at with a release that has the fault.
if ($script:runtimeMissing) {
    Step 'Install the Visual C++ runtime that ssr-live misses' { Install-Package 'Microsoft.VCRedist.2015+.x64' 'winget' }
}
Step 'Endpoint 0 is the default output' {
    foreach ($role in 'console', 'multimedia') { & $script:live host set-default --role $role --id $script:zero.id }
    if ($LASTEXITCODE) { throw ('ssr-live ended with 0x{0:X8}' -f $LASTEXITCODE) }
}
Step 'Install Dolby Access (winget, msstore source)' {
    Install-Package '9N0866FS04W8' 'msstore'
    Get-AppxPackage *Dolby* | Format-Table Name, Version, Status -AutoSize
}

# The app, started as a person starts it (use-app.ps1).
$script:speaker = $null
Step 'The output that the app plays to' {
    $script:speaker = @((& $script:live host show | ConvertFrom-Json).outputs | Where-Object { $null -eq $_.endpoint -and $_.state -eq 'active' })[0]
    if (-not $script:speaker) { throw 'the machine has no output but ours' }
    $script:speaker | ConvertTo-Json -Compress
}
function Use-App([string] $skin, [switch] $look, [string] $tone) {
    # Typed, or one word would be passed letter by letter.
    [string[]] $more = if ($look) { '-Look' } elseif ($tone) { '-Tone', $tone }
    $said = & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $ci 'use-app.ps1') -App (Join-Path (Split-Path $script:live) 'spatial-softreceiver.exe') `
        -OutDir $Out -Skin $skin -OutputId $script:speaker.id -OutputName $script:speaker.name @more
    Get-ChildItem $Out -Filter "app-$skin*.txt" | ForEach-Object { Send $_.FullName }
    if (-not $said) { throw "the app in $skin`: use-app.ps1 said nothing" }
    $answer = $said | ConvertFrom-Json
    if ($answer.error) { throw "the app in $skin`: $($answer.error)" }
    $answer
}
# The app looks at the format every two seconds, and while it is an encoded one
# it asks Windows about spatial sound too, which may ask Dolby Access. What that
# costs them is counted in processor cycles, because the times of a process move
# in steps of 15.6 ms. Dolby Access answers in processes that come and go, so
# they are looked at four times a second, and what one had used when last seen
# still counts after it ended. Every app's background tasks run in a
# backgroundTaskHost, so the package says which are Dolby Access's: a new
# Windows has tasks of its own (1.6 % with nothing running, 2026-12-31).
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class Cpu {
    [DllImport("kernel32")] static extern IntPtr OpenProcess(uint access, bool inherit, int id);
    [DllImport("kernel32")] static extern bool CloseHandle(IntPtr handle);
    [DllImport("kernel32")] static extern bool QueryProcessCycleTime(IntPtr handle, out ulong cycles);
    // -1 when the process is gone. 0x1000 is PROCESS_QUERY_LIMITED_INFORMATION.
    public static double Cycles(int id) {
        IntPtr handle = OpenProcess(0x1000, false, id);
        if (handle == IntPtr.Zero) return -1;
        ulong cycles;
        bool ok = QueryProcessCycleTime(handle, out cycles);
        CloseHandle(handle);
        return ok ? (double)cycles : -1;
    }
    [DllImport("kernel32", CharSet = CharSet.Unicode)] static extern int GetPackageFullName(IntPtr handle, ref uint length, StringBuilder name);
    // Empty for a program that is in no package.
    public static string Package(int id) {
        IntPtr handle = OpenProcess(0x1000, false, id);
        if (handle == IntPtr.Zero) return "";
        uint length = 256;
        var name = new StringBuilder((int)length);
        int error = GetPackageFullName(handle, ref length, name);
        CloseHandle(handle);
        return error == 0 ? name.ToString() : "";
    }
}
'@
$script:lookAtAudio = {
    param([int] $service, $stop)
    $first = @{}; $last = @{}; $names = @{}; $start = $true
    do {
        foreach ($process in Get-Process) {
            if ($process.Id -ne $service -and $process.Name -notmatch 'backgroundTaskHost|Dolby|audiodg') { continue }
            $used = [Cpu]::Cycles($process.Id)
            if ($used -lt 0) { continue }
            $key = "$($process.Name) $($process.Id)"
            if (-not $first.ContainsKey($key)) {
                $first[$key] = if ($start) { $used } else { 0.0 }
                $names[$key] = if ($process.Id -eq $service) { 'audio service' } elseif ($process.Name -eq 'audiodg') { 'audiodg' }
                elseif ("$($process.Name) $([Cpu]::Package($process.Id))" -match 'Dolby') { 'Dolby Access' } else { 'others' }
            }
            $last[$key] = $used
        }
        $start = $false
    } until ($stop.WaitOne(250))
    $sums = @{}
    foreach ($key in $last.Keys) { $sums[$names[$key]] += $last[$key] - $first[$key] }
    $sums
}
function Watch-Audio([string] $label, [scriptblock] $work) {
    $service = (Get-CimInstance Win32_Service -Filter "Name='Audiosrv'").ProcessId
    $hertz = 1e6 * (Get-CimInstance Win32_Processor | Select-Object -First 1).MaxClockSpeed
    $stop = New-Object Threading.ManualResetEvent $false
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $job = Start-ThreadJob $script:lookAtAudio -ArgumentList $service, $stop
    try { $null = & $work } finally { $null = $stop.Set() }
    $seconds = $clock.Elapsed.TotalSeconds
    $sums = $job | Wait-Job | Receive-Job
    Remove-Job $job
    if (-not $sums.ContainsKey('audio service')) { throw 'the processor time of the audio service could not be read' }
    $parts = foreach ($name in $sums.Keys | Sort-Object) { '{0} {1:N3} %' -f $name, (100 * $sums[$name] / $hertz / $seconds) }
    $script:load = 100 * ([double]$sums['audio service'] + [double]$sums['audiodg'] + [double]$sums['Dolby Access']) / $hertz / $seconds
    '{0}: {1:N3} % of one processor over {2:N0} s, without the others ({3})' -f $label, $script:load, $seconds, ($parts -join ', ')
}

# What stays while the app is open, without its start, which has work of its own.
# Use-App has written the app's settings.
function Measure-App {
    Watch-Audio 'nothing running' { Start-Sleep -Seconds 20 }
    $idle = $script:load
    Start-Process (Join-Path (Split-Path $script:live) 'spatial-softreceiver.exe') -WorkingDirectory (Split-Path $script:live)
    try {
        Start-Sleep -Seconds 15
        Watch-Audio 'the app, settled' { Start-Sleep -Seconds 30 }
        if (-not (Get-Process spatial-softreceiver -ErrorAction SilentlyContinue)) { throw 'the app was gone while its cost was measured' }
    } finally {
        # The guard first: it starts the app again.
        foreach ($name in 'ssr-guard', 'spatial-softreceiver') { Get-Process $name -ErrorAction SilentlyContinue | Stop-Process -Force }
    }
    if ($script:load - $idle -gt 2) { throw 'looking at the format costs the audio service more than 2 % of a processor' }
}

# `early` asks before Dolby Access has answered; `person` does what a person
# does, later and by hand. They cannot share a machine: home theater stays on
# once it is, and the app then has nothing left to set up or refuse.
$mode = (Ask { $web.DownloadString("$Url/mode.txt") }).Trim()
Say "mode: $mode"

# Until Dolby Access has answered for an output, Windows lets home theater
# through, and it stays on afterwards (nine of nine on Server 2025,
# 2026-12-29). Reading the formats already makes Windows ask, so this comes
# before anything else does. It is for looking: whether MAT reaches the driver
# on this build at all, and whether this encoder packs it as ADR 0049 says. It
# is no way to turn home theater on.
if ($mode -eq 'early') { Step 'Home theater before Dolby Access has answered' {
    $said = & powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'spatial-format.ps1') -Endpoint 0 -Set DolbyAtmosForHomeTheater
    $said
    $script:early = ($said | ConvertFrom-Json).active -eq 'DolbyAtmosForHomeTheater'
    Save-State 'early'
    # It works here, so nothing may be told.
    Test-Silence 'early'
} }
if ($script:early) {
    Step 'What reaches the driver then' {
        $folder = Join-Path $Out 'early'
        & (Join-Path $ci 'format-list-probe.ps1') -SsrLive $script:live -OutDir $folder -Format api -KeepFormat
        Get-ChildItem $folder -Filter *.json | ForEach-Object { Send $_.FullName "early-$($_.Name)" }
    }
    Step 'The app says nothing while home theater works' {
        Start-Sleep -Seconds 20
        Watch-Audio 'the app from its start' { $script:answer = Use-App 'standard' -look }
        Watch-Audio 'Dolby Access asked outright' { powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'dolby-answers.ps1') }
        Measure-App
        $script:answer | ConvertTo-Json -Compress
        if ($script:answer.offered) { throw 'the app offers to restore the format of working home theater' }
        Test-Silence 'early'
    }
    # The recording stays here: it is the encoder's output (test-signed-pc.md).
    Step 'mat-probe, then mat-analyze' {
        $folder = (New-Item -ItemType Directory -Force (Join-Path $Out 'mat')).FullName
        & $script:live mat-probe --endpoint 0 --seconds 80 --out "$folder\ep0.ssrdump" --truth "$folder\ep0.truth.json" 2>&1 | Select-Object -Last 4
        & ($script:live -replace 'ssr-live', 'ssr-replay') mat-analyze "$folder\ep0.ssrdump" "$folder\ep0.truth.json" 2>&1 | Select-Object -First 75
    }
    Step 'Back to the format Windows gives by itself' {
        & (Join-Path $ci 'device-format.ps1') -Endpoint 0 -Reset
        Start-Sleep -Seconds 3
        Save-State 'reset'
        Test-Silence 'reset'
    }
}

# Windows asks Dolby Access for the licence when somebody asks for the format,
# and the answer comes later (test-signed-pc.md, 3).
Step 'The endpoint with Dolby Access' { Save-State 'dolby'; Start-Sleep -Seconds 45; Save-State 'dolby-later' }

# The ways a person has: the app that owns the format, the control panel the
# app sends them to, and the list in Settings; then the public API.
$ways = [ordered]@{
    'dolby-access' = @{ Format = 'script'; Choose = Join-Path $ci 'choose-in-dolby-access.ps1' }
    'control-panel' = @{ Format = 'script'; Choose = Join-Path $ci 'choose-in-control-panel.ps1' }
    'settings' = @{ Format = 'script'; Choose = Join-Path $ci 'choose-in-settings.ps1' }
    'api' = @{ Format = 'api' }
}
if ($mode -eq 'early') { $ways.Clear() }
foreach ($way in @($ways.Keys)) {
    $arguments = $ways[$way]
    Step "Choose home theater: $way" {
        $folder = Join-Path $Out $way
        try {
            & (Join-Path $ci 'format-list-probe.ps1') -SsrLive $script:live -OutDir $folder @arguments -KeepFormat
        } finally {
            Shot "way-$way"
            Get-ChildItem $folder -Include *.json, *.txt -Recurse | ForEach-Object { Send $_.FullName "$way-$($_.Name)" }
            try { Save-State $way; Test-Silence $way }
            finally { & (Join-Path $ci 'device-format.ps1') -Endpoint 0 -Reset }
        }
    }
}

# What the app is for here (ADR 0051): it says that nothing comes through, and
# its button brings the sound back. The state is the one the Format list leaves.
if ($mode -eq 'person') {
    Step 'No sound comes through, and restore-format brings it back' {
        & (Join-Path $ci 'silence.ps1') -SsrLive $script:live -OutDir $Out
        Save-State 'silent'
        Test-Silence 'silent'
        $without = Measure-Tone 'silent'
        & $script:live host restore-format --endpoint 0
        if ($LASTEXITCODE) { throw "restore-format exited $LASTEXITCODE" }
        Start-Sleep -Seconds 3
        Save-State 'restored'
        Test-Silence 'restored'
        $with = Measure-Tone 'restored'
        foreach ($i in 0..2) { "bytes that arrive at endpoint $i while a tone plays: $($without[$i]) silent, $($with[$i]) restored" }
        # Endpoint 0 comes back as 48 kHz, 7.1, 32 bits: 1536000 bytes a second.
        if ($without[0]) { throw 'the tone arrives although the format is the silent one' }
        if ($with[0] -lt 5 * 1536000) { throw 'the tone does not come back with the format' }
    }
    Step 'The app says nothing while the format is right' {
        $answer = Use-App 'standard' -look
        $answer | ConvertTo-Json -Compress
        if ($answer.offered) { throw 'the app offers to restore a format that is right' }
    }
    foreach ($skin in 'standard', 'pedal', 'console', 'playground') {
        Step "The app tells it and puts it right ($skin)" {
            & (Join-Path $ci 'silence.ps1') -SsrLive $script:live -OutDir $Out
            $answer = Use-App $skin
            $answer | ConvertTo-Json -Compress
            if (-not $answer.offered) { throw 'the app did not offer to restore the format' }
            if (-not $answer.gone) { throw 'the button was pressed and is still there' }
            if ((Get-Silence).silent) { throw 'the format is still the silent one' }
        }
    }
    Step 'What the app costs while the format stays the silent one' {
        & (Join-Path $ci 'silence.ps1') -SsrLive $script:live -OutDir $Out
        Measure-App
        if (-not (Get-Silence).silent) { throw 'the format changed while the cost was measured' }
    }
    # The engine holds the driver's ring open while the format changes under it.
    Step 'The same with the engine on, and a tone reaches it afterwards' {
        $null = & (Join-Path $ci 'device-format.ps1') -Endpoint 0 -Reset
        $tone = @(Get-ChildItem $Out -Recurse -Filter tone.wav)[0].FullName
        $log = "$env:LOCALAPPDATA\Spatial SoftReceiver\app.log"
        $known = @(Get-Content $log).Count
        $answer = Use-App 'standard' -tone $tone
        $answer | ConvertTo-Json -Compress
        # The app logs what an input carries when that changes. The tone is the
        # only thing played.
        $scenes = @(Get-Content $log | Select-Object -Skip $known | Where-Object { $_ -match 'scene: endpoint 0' })
        $scenes
        if (-not $answer.offered) { throw 'the app did not offer to restore the format' }
        if (-not $answer.gone) { throw 'the button was pressed and is still there' }
        if (-not $answer.running) { throw 'the engine is no longer on' }
        if (-not ($scenes -match 'scene: endpoint 0: pcm')) { throw 'the tone did not come back to the running engine' }
    }
    Step 'What the app logged' { Get-Content -Tail 60 "$env:LOCALAPPDATA\Spatial SoftReceiver\app.log" }
}

Step 'What Dolby Access answered about each output' {
    $answers = powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'dolby-answers.ps1')
    Save 'dolby-answers.json' ($answers -join "`n")
    $answers
}
Step 'What Dolby Access logged' {
    $folder = @(Get-ChildItem "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*" -Directory)[0]
    if (-not $folder) { throw 'Dolby Access has no folder for this user' }
    foreach ($log in Get-ChildItem $folder.FullName -Recurse -Filter *.log) {
        # Long strings go, in case one is a token.
        $lines = @(Get-Content -LiteralPath $log.FullName -Encoding UTF8 | ForEach-Object { $_ -replace '[A-Za-z0-9+/=_-]{48,}', '(long text)' })
        Save "dolby-$($log.Name)" ($lines -join "`n")
        "$($log.FullName.Substring($folder.FullName.Length)): $($lines.Count) lines"
    }
}
$verdict = if ($script:Failed) { "failed: $($script:Failed -join '; ')" } else { 'ok' }
Tell { $web.UploadString("$Url/done", $verdict) }
