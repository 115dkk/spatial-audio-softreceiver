# Starts, or stops and summarizes, an ETW session on the providers of the
# Windows audio stack: every provider registered in the audio service
# processes (Audiosrv, AudioEndpointBuilder, audiodg) and in a process that
# has the spatial sound API loaded. Windows refuses "Dolby Atmos for home
# theater" on our endpoints without sending our filters a request
# (mat-probe.yml), so the reason is not in our KS trace; whatever Windows
# itself logs while it refuses is here. Self-describing (TraceLogging) and
# manifest events decode; events that need Microsoft's private formats show
# only as counts. Diagnosis only; never fails; CI only.
#
# The providers are enabled for every process, the job's own PowerShell
# included, and a provider can slow the process it logs. On 2026-12-03 one
# leg's list came to 115 providers (82 to 91 otherwise); the registry trace's
# summary, 54,000 events, took six minutes in PowerShell where it takes six
# seconds, this session recorded all of it, and its own summary ran until the
# job's 60 minutes were up. That leg's log does not name its providers. A
# later leg with such a list (113 enabled, 19 skipped) had the .NET runtime's
# provider in it, which alone makes PowerShell 95 times slower (measured on
# the runner); with it skipped that leg ran as fast as any (PR #126). So such
# providers are skipped ($Skip), the list is printed, the session ends (-End)
# before anything is summarized, and the file is circular with a size limit
# (a full one, 800,000 events, takes 70 to 95 s to summarize).
#
#   ./tools/ci/audio-etw.ps1 -Start
#   ... the thing to observe ...
#   ./tools/ci/audio-etw.ps1 -End
#   ./tools/ci/audio-etw.ps1 -Stop
param(
    [switch] $Start,
    # Ends the session and prints nothing more. -Stop does it too, but a job
    # with several traces ends all of them first: summarizing one is work the
    # others would record.
    [switch] $End,
    [switch] $Stop,
    # Names the session and its files, so one job can keep several traces.
    [string] $Label = 'spatial',
    # Events of these providers are printed whole,
    [string] $Providers = 'Audio|Spatial|MMDev|Media|WinRT-Error|Combase|Dolby|AppModel|AppX|Licens|Store|ClipSvc|FeatureConfiguration',
    # and so are other providers' events whose name, message or fields match.
    [string] $Match = 'spatial|encod|atmos|dolby|licen|unsupported|not.?supported|fail|denied|0x8[0-9a-f]{7}|0xc[0-9a-f]{7}',
    # At most this many whole events, and this many of one provider and name.
    [int] $Details = 700,
    [int] $PerEvent = 40,
    # The trace file keeps the newest events up to this size: the choice is
    # the last thing before the session ends.
    [int] $MaxMB = 64
)
$ErrorActionPreference = 'Continue'
$Session = "SpatialSoftReceiverAudio-$Label"
$etl = Join-Path $env:RUNNER_TEMP "audio-etw-$Label.etl"
$list = Join-Path $env:RUNNER_TEMP "audio-etw-$Label.providers.txt"
# Providers every process registers that say nothing about audio and would
# fill the buffers (the first run: 613,111 events in 20 s, 270,000 of them
# COM activations). Matched against the name and the GUID.
# * The .NET runtime's and PowerShell's own providers come with the helper
#   below, which is a PowerShell, and only in some runs: the list then has
#   about 30 more providers. Under the runtime's provider ({E13C0D23-...},
#   ".NET Common Language Runtime" in the list) alone PowerShell ran 95 times
#   slower on the runner. Its private one ({763FD754-...}, no name in the
#   list) gave 870,000 of one trace's 1,149,954 events, and its two event
#   sources ({2E5DBA47-...} Tpl, {8E9F5090-...} Framework, no names either)
#   33,514 of another's 71,875; PowerShell is no slower under those. The
#   other two GUIDs are the runtime's rundown and stress providers.
# * {DAF2C08D-...} is EtwUserModeDiagnosticProvider, also without a name in
#   the list: about 9,200 events from every process, 170,000 of a trace's
#   199,000.
$Skip = 'Kernel|RPC|COMRuntime|COM-Perf|Heap|Threadpool|Win32k|Winsock|TCPIP|WinHttp|WinINet|DNS|Crypt|Schannel|CAPI|Loader|Registry|User-Diagnostic|Networking-Correlation|AsynchronousCausality|DotNETRuntime|\.NET Common Language Runtime|PowerShell|\{E13C0D23-|\{A669021C-|\{CC2BCBBA-|\{763FD754-|\{2E5DBA47-|\{8E9F5090-|\{DAF2C08D-'
# Providers that are recorded all the same (no name in the process list, and
# not yet in $Skip by GUID); counted, never printed whole. "Unknown" is
# tracerpt's name for software trace messages whose format files Microsoft
# keeps: they carry a message GUID, not their provider's.
$Noise = '^Unknown$|EtwUserModeDiagnostic|InputCore|TlgAggregate|BCrypt|Shell|COM-Perf|User-Diagnostic|Networking-Correlation|AsynchronousCausality|DotNETRuntime|^\{9E814AAD-|^\{763FD754-'

if ($Start) {
    Remove-Item -LiteralPath $etl, $list -ErrorAction SilentlyContinue
    $processes = @()
    foreach ($service in 'Audiosrv', 'AudioEndpointBuilder') {
        $id = (Get-CimInstance Win32_Service -Filter "Name='$service'" -ErrorAction SilentlyContinue).ProcessId
        if ($id) { $processes += [int]$id }
    }
    $processes += @(Get-Process audiodg -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
    # The client side of the choice runs in spatial-format.ps1's own Windows
    # PowerShell, which is gone before its providers could be listed. This one
    # loads the same API and waits.
    $load = @'
Add-Type -AssemblyName System.Runtime.WindowsRuntime
foreach ($assembly in 'Windows.Media.Audio', 'Windows.Media', 'Windows.Foundation.UniversalApiContract') {
    try {
        $type = [type]"Windows.Media.Audio.SpatialAudioFormatSubtype, $assembly, ContentType=WindowsRuntime"
        if ($type) { $null = $type::WindowsSonic; break }
    } catch { }
}
Start-Sleep -Seconds 15
'@
    $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($load))
    $helper = Start-Process powershell.exe -PassThru -WindowStyle Hidden `
        -ArgumentList '-NoProfile', '-NonInteractive', '-EncodedCommand', $encoded
    Start-Sleep -Seconds 5
    if ($helper -and -not $helper.HasExited) { $processes += $helper.Id }

    $found = [ordered]@{}
    $skipped = [ordered]@{}
    foreach ($id in $processes | Select-Object -Unique) {
        foreach ($line in & logman.exe query providers -pid $id 2>$null) {
            if ($line -match '^(.*?)\s+(\{[0-9A-Fa-f-]{36}\})\s*$') {
                $name = $Matches[1].Trim(); $guid = $Matches[2].ToUpperInvariant()
                if ("$name $guid" -match $Skip) { $skipped[$guid] = $name }
                elseif (-not $found.Contains($guid)) { $found[$guid] = $name }
            }
        }
    }
    if ($helper -and -not $helper.HasExited) { Stop-Process -Id $helper.Id -Force -ErrorAction SilentlyContinue }
    $found.GetEnumerator() | ForEach-Object { "$($_.Key) $($_.Value)" } | Set-Content -Encoding UTF8 -LiteralPath $list
    Write-Host "audio-etw: $($found.Count) providers from processes $($processes -join ', ')"
    # The list differs from run to run (83 to 115 providers so far), and what
    # is on it decides what the trace holds.
    Write-Host "::group::Audio stack ETW providers, $Label ($($found.Count) enabled, $($skipped.Count) skipped)"
    $found.GetEnumerator() | ForEach-Object { Write-Host "$($_.Key) $($_.Value)" }
    $skipped.GetEnumerator() | ForEach-Object { Write-Host "skipped: $($_.Key) $($_.Value)" }
    Write-Host '::endgroup::'
    if (-not $found.Count) { exit 0 }

    $first = $true
    foreach ($guid in $found.Keys) {
        if ($first) {
            & logman.exe start $Session -p $guid 0xffffffffffffffff 0xff -o $etl -ets -bs 1024 -nb 32 256 `
                -mode Circular -f bincirc -max $MaxMB 2>&1 | Select-Object -Last 1 | Write-Host
            $first = $false
        } else {
            $out = & logman.exe update trace $Session -p $guid 0xffffffffffffffff 0xff -ets 2>&1
            if ($LASTEXITCODE -ne 0) { Write-Host "audio-etw: $guid $($found[$guid]): $(($out | Select-Object -Last 1))" }
        }
    }
    exit 0
}

# Ends the session if it is still recording. Nothing is asked of it first:
# logman query took six seconds on this session (twelve right after the
# start), and the session recorded 800,000 events meanwhile, which pushed the
# choice itself out of the file.
function EndSession {
    $out = & logman.exe stop $Session -ets 2>&1
    # After -End there is no session left for -Stop to end, which is no news.
    if ($LASTEXITCODE -eq 0 -or $End) { $out | Select-Object -Last 1 | Write-Host }
}
if ($End) { EndSession; exit 0 }
if (-not $Stop) { Write-Host 'audio-etw.ps1: pass -Start, -End or -Stop'; exit 0 }

EndSession
if (-not (Test-Path -LiteralPath $etl)) { Write-Host "no trace file at $etl"; exit 0 }
$size = (Get-Item -LiteralPath $etl).Length
# The file grows a buffer (1 MB) at a time; at its limit the oldest go.
$full = $size -ge ($MaxMB - 1) * 1MB
Write-Host ('audio-etw: trace file {0:n1} MB, limit {1} MB' -f ($size / 1MB), $MaxMB)
if ($full) { Write-Host 'audio-etw: the trace file is at its limit, so its oldest events may be gone and the trace may start late' }
if ($size -gt ($MaxMB + 1) * 1MB) { Write-Host 'audio-etw: the trace file is larger than its limit: the session did not take the limit' }
$xml = Join-Path $env:RUNNER_TEMP "audio-etw-$Label.xml"
$report = Join-Path $env:RUNNER_TEMP "audio-etw-$Label.summary.txt"
Remove-Item -LiteralPath $xml, $report -ErrorAction SilentlyContinue
& tracerpt.exe $etl -o $xml -of XML -summary $report -y 2>&1 | Select-Object -Last 3 | Write-Host
# Events the session could not write (its buffers were full) are counted here.
if (Test-Path -LiteralPath $report) {
    Get-Content -LiteralPath $report | Where-Object { $_ -match '^\s*(Total|Elapsed)' } |
        ForEach-Object { Write-Host "  $(($_ -replace '\s+', ' ').Trim())" }
}
if (-not (Test-Path -LiteralPath $xml)) { Write-Host 'tracerpt wrote no XML'; exit 0 }

$names = @{}
if (Test-Path -LiteralPath $list) {
    foreach ($line in Get-Content -LiteralPath $list) {
        $guid, $name = $line -split ' ', 2
        $names[$guid] = $name
    }
}
$processNames = @{}
foreach ($p in Get-Process -ErrorAction SilentlyContinue) { $processNames[[string]$p.Id] = $p.ProcessName }
foreach ($s in Get-CimInstance Win32_Service -ErrorAction SilentlyContinue | Where-Object ProcessId) {
    $id = [string]$s.ProcessId
    if ($processNames[$id] -eq 'svchost') { $processNames[$id] = "svchost($($s.Name))" }
}

# XElement and XAttribute print as markup; these give the text.
function Text($element) { if ($element) { $element.Value } else { '' } }
function Attr($element, [string] $name) {
    if ($element) { $attribute = $element.Attribute($name); if ($attribute) { return $attribute.Value } }
    ''
}

# One event at a time: the file can be large.
Add-Type -AssemblyName System.Xml.Linq
$ns = [System.Xml.Linq.XNamespace]'http://schemas.microsoft.com/win/2004/08/events/event'
$tally = @{}
# The providers counted but never printed, each by GUID, and the processes
# their events came from: what to skip at the start, or to stop doing, when a
# trace comes out large.
$quietBy = @{}
$quietFrom = @{}
$printed = @{}
$whole = New-Object System.Collections.Generic.List[string]
$matched = 0
$total = 0
$undecoded = 0
# Captured data can hold characters XML does not allow.
$settings = New-Object System.Xml.XmlReaderSettings
$settings.CheckCharacters = $false
$reader = [System.Xml.XmlReader]::Create($xml, $settings)
try {
    while (-not $reader.EOF) {
        if ($reader.NodeType -ne [System.Xml.XmlNodeType]::Element -or $reader.LocalName -ne 'Event') {
            [void]$reader.Read(); continue
        }
        $event = [System.Xml.Linq.XElement]::ReadFrom($reader)
        $total++
        try {
            $system = $event.Element($ns + 'System')
            $provider = $system.Element($ns + 'Provider')
            $guid = (Attr $provider 'Guid').ToUpperInvariant()
            $providerName = Attr $provider 'Name'
            if (-not $providerName) { $providerName = $names[$guid] }
            if (-not $providerName) { $providerName = $guid }
            $rendering = $event.Element($ns + 'RenderingInfo')
            $eventName = ''
            if ($rendering) {
                $eventName = Text $rendering.Element($ns + 'Task')
                if (-not $eventName) { $eventName = Text $rendering.Element($ns + 'EventName') }
            }
            if (-not $eventName) { $eventName = "id $(Text $system.Element($ns + 'EventID'))" }
            $key = "$providerName / $eventName"
            $tally[$key] = 1 + [int]$tally[$key]

            $fields = @()
            foreach ($section in 'EventData', 'UserData') {
                $data = $event.Element($ns + $section)
                if (-not $data) { continue }
                foreach ($d in $data.Descendants()) {
                    if ($d.HasElements) { continue }
                    $field = Attr $d 'Name'; if (-not $field) { $field = $d.Name.LocalName }
                    $fields += "$field=$($d.Value)"
                }
            }
            $message = if ($rendering) { Text $rendering.Element($ns + 'Message') } else { '' }
            if ($providerName -match $Noise) {
                $quietBy["$guid $providerName"] = 1 + [int]$quietBy["$guid $providerName"]
                $id = Attr $system.Element($ns + 'Execution') 'ProcessID'
                $quietFrom[$id] = 1 + [int]$quietFrom[$id]
                continue
            }
            $text = "$eventName $message $($fields -join ' ')"
            if ($providerName -match $Providers -or $text -match $Match) {
                $matched++
                $printed[$key] = 1 + [int]$printed[$key]
                if ($whole.Count -lt $Details -and $printed[$key] -le $PerEvent) {
                    $stamp = Attr $system.Element($ns + 'TimeCreated') 'SystemTime'
                    $time = ([datetime]::Parse($stamp, [Globalization.CultureInfo]::InvariantCulture,
                        [Globalization.DateTimeStyles]::AdjustToUniversal)).ToString('HH:mm:ss.fff')
                    $id = Attr $system.Element($ns + 'Execution') 'ProcessID'
                    $who = if ($processNames[$id]) { "$($processNames[$id])[$id]" } else { "pid $id" }
                    $line = "$time $who $key"
                    if ($message) { $line += " | $($message -replace '\s+', ' ')" }
                    if ($fields.Count) { $line += " | $(($fields -join ' ') -replace '\s+', ' ')" }
                    if ($line.Length -gt 600) { $line = $line.Substring(0, 600) + ' ...' }
                    $whole.Add($line)
                }
            }
        } catch { $undecoded++ }
    }
} finally { $reader.Close() }

Write-Host "::group::Audio stack ETW, $Label ($total events, $undecoded not decoded; counts by provider and event)"
$quiet = 0
$tally.GetEnumerator() | Sort-Object -Property @{ Expression = 'Value'; Descending = $true }, Name | ForEach-Object {
    if (($_.Key -split ' / ', 2)[0] -match $Noise) { $quiet += $_.Value }
    else { Write-Host ('{0,7}  {1}' -f $_.Value, $_.Key) }
}
Write-Host ('{0,7}  (providers that say nothing about audio; the largest follow)' -f $quiet)
$quietBy.GetEnumerator() | Sort-Object -Property @{ Expression = 'Value'; Descending = $true }, Name | Select-Object -First 8 |
    ForEach-Object { Write-Host ('{0,7}      {1}' -f $_.Value, $_.Key.Trim()) }
$from = $quietFrom.GetEnumerator() | Sort-Object -Property @{ Expression = 'Value'; Descending = $true }, Name | Select-Object -First 8 |
    ForEach-Object { $who = if ($processNames[$_.Key]) { "$($processNames[$_.Key])[$($_.Key)]" } else { "pid $($_.Key)" }; "$who $($_.Value)" }
Write-Host "         from: $(@($from) -join ', ')"
Write-Host '::endgroup::'
Write-Host "::group::Audio stack ETW, $Label ($matched events of interest; $($whole.Count) whole, at most $PerEvent of one kind)"
$whole | ForEach-Object { Write-Host $_ }
Write-Host '::endgroup::'
exit 0
