# Starts, or stops and prints, an ETW session on the kernel's registry provider
# (key opens, value reads and listings; no writes). Windows refuses "Dolby Atmos for home
# theater" on our endpoints without a request to our filters (mat-probe.yml),
# so what it reads instead is the evidence there is. Two listings:
# * the audio endpoint properties each process read, each distinct read once
#   with its status and count;
# * between the two marks of spatial-format.ps1 -Mark, every key open and
#   value read of every process: the request is answered outside the process
#   that asks, and this shows who was at work and on what.
# Diagnosis only; never fails; CI only.
#
# The trace file is circular with a size limit, and the session ends (-End)
# before anything is summarized. Every process is traced, so what the runner
# happens to be doing decides the size: a choice alone is about 45,000 events
# (9 MB), and a process that walks the registry for 20 s fills the 64 MB
# (400,000 events, 54 s to summarize, measured in PR #126). The summary must
# not run while another session records either (audio-etw.ps1).
#
#   ./tools/ci/property-reads.ps1 -Start
#   ... the thing to observe ...
#   ./tools/ci/property-reads.ps1 -End
#   ./tools/ci/property-reads.ps1 -Stop
param(
    [switch] $Start,
    # Ends the session and prints nothing more. -Stop does it too, but a job
    # with several traces ends all of them first: summarizing one is work the
    # others would record.
    [switch] $End,
    [switch] $Stop,
    # Names the session and its files, so one job can keep several traces.
    [string] $Label = 'spatial',
    # Besides the endpoints' property stores, keys whose path matches are
    # listed too (where spatial formats and their encoders are registered).
    [string] $Paths = 'MMDevices|Spatial|Dolby|Atmos|\\Audio\\',
    # At most this many lines for one process.
    [int] $Lines = 500,
    # The trace file keeps the newest events up to this size: the request is
    # the last thing before the session ends.
    [int] $MaxMB = 64
)
$ErrorActionPreference = 'Continue'
$Session = "SpatialSoftReceiverRegistry-$Label"
$etl = Join-Path $env:RUNNER_TEMP "property-reads-$Label.etl"

if ($Start) {
    Remove-Item -LiteralPath $etl -ErrorAction SilentlyContinue
    # Every way to read: 0x2000 OpenKey, 0x1000 CreateKey, 0x400 QueryValueKey,
    # 0x20 QueryMultipleValueKey, 0x10 EnumerateValueKey, 0x800 EnumerateKey,
    # 0x8000 QueryKey. A process that lists a key's values instead of asking
    # for them by name would otherwise look as if it read nothing.
    & logman.exe start $Session -p Microsoft-Windows-Kernel-Registry 0xbc30 0xff -o $etl -ets -bs 1024 -nb 32 256 `
        -mode Circular -f bincirc -max $MaxMB 2>&1 | Select-Object -Last 1 | Write-Host
    exit 0
}

# Ends the session if it is still recording. Nothing is asked of it first
# (logman query): that is one more process whose reads the trace would hold,
# and on the audio session it took six seconds (audio-etw.ps1).
function EndSession {
    $out = & logman.exe stop $Session -ets 2>&1
    # After -End there is no session left for -Stop to end, which is no news.
    if ($LASTEXITCODE -eq 0 -or $End) { $out | Select-Object -Last 1 | Write-Host }
}
if ($End) { EndSession; exit 0 }
if (-not $Stop) { Write-Host 'property-reads.ps1: pass -Start, -End or -Stop'; exit 0 }

EndSession
if (-not (Test-Path -LiteralPath $etl)) { Write-Host "no trace file at $etl"; exit 0 }
$size = (Get-Item -LiteralPath $etl).Length
# The file grows a buffer (1 MB) at a time; at its limit the oldest go.
$full = $size -ge ($MaxMB - 1) * 1MB
Write-Host ('property-reads: trace file {0:n1} MB, limit {1} MB' -f ($size / 1MB), $MaxMB)
if ($full) { Write-Host 'property-reads: the trace file is at its limit, so its oldest events may be gone and the listings below may start late' }
if ($size -gt ($MaxMB + 1) * 1MB) { Write-Host 'property-reads: the trace file is larger than its limit: the session did not take the limit' }
$xml = Join-Path $env:RUNNER_TEMP "property-reads-$Label.xml"
$report = Join-Path $env:RUNNER_TEMP "property-reads-$Label.summary.txt"
Remove-Item -LiteralPath $xml, $report -ErrorAction SilentlyContinue
& tracerpt.exe $etl -o $xml -of XML -summary $report -y 2>&1 | Select-Object -Last 3 | Write-Host
# Events the session could not write (its buffers were full) are counted here.
if (Test-Path -LiteralPath $report) {
    Get-Content -LiteralPath $report | Where-Object { $_ -match '^\s*(Total|Elapsed)' } |
        ForEach-Object { Write-Host "  $(($_ -replace '\s+', ' ').Trim())" }
}
if (-not (Test-Path -LiteralPath $xml)) { Write-Host 'tracerpt wrote no XML'; exit 0 }

$processNames = @{}
foreach ($p in Get-Process -ErrorAction SilentlyContinue) { $processNames[[string]$p.Id] = $p.ProcessName }
foreach ($s in Get-CimInstance Win32_Service -ErrorAction SilentlyContinue | Where-Object ProcessId) {
    $id = [string]$s.ProcessId
    if ($processNames[$id] -eq 'svchost') { $processNames[$id] = "svchost($($s.Name))" }
}
# Endpoint ids to names, for the listing.
$endpointNames = @{}
foreach ($flow in 'Render', 'Capture') {
    foreach ($endpoint in Get-ChildItem "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\$flow" -ErrorAction SilentlyContinue) {
        $properties = Get-ItemProperty (Join-Path $endpoint.PSPath 'Properties') -ErrorAction SilentlyContinue
        $endpointNames[$endpoint.PSChildName.ToLowerInvariant()] = [string]$properties.'{a45c254e-df1c-4efd-8020-67d146a850e0},2'
    }
}

Add-Type -AssemblyName System.Xml.Linq
$ns = [System.Xml.Linq.XNamespace]'http://schemas.microsoft.com/win/2004/08/events/event'
function Who([string] $id) { if ($processNames[$id]) { "$($processNames[$id])[$id]" } else { "pid $id" } }
function Text($element) { if ($element) { $element.Value } else { '' } }
function Attr($element, [string] $name) {
    if ($element) { $attribute = $element.Attribute($name); if ($attribute) { return $attribute.Value } }
    ''
}
$property = '^\{[0-9A-Fa-f-]{36}\},\d+$'
$kinds = @{ '1' = 'open'; '2' = 'open'; '4' = 'query-key'; '7' = 'read'; '8' = 'list-keys'; '9' = 'list-values'; '10' = 'read-many' }
# Key object to path, as the opens told it; an address is reused after a close,
# and the latest open is the one a later query means.
$keys = @{}
# Every open and value query, of every process, between spatial-format.ps1's
# two marks: the request itself is answered by another process (the asking
# one reads nothing between them, 2026-12-02).
$during = New-Object System.Collections.Generic.List[string]
$marked = 0
$sawBefore = $false
$sawAfter = $false
$byProcess = @{}
# Events of each process, whatever they touched: who was busy when a trace
# comes out large.
$busy = @{}
$touched = @{}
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
            $kind = Text $system.Element($ns + 'EventID')
            # 1 CreateKey, 2 OpenKey, 4 QueryKey, 7 QueryValueKey, 8 EnumerateKey,
            # 9 EnumerateValueKey, 10 QueryMultipleValueKey.
            if (-not $kinds.ContainsKey($kind)) { continue }
            $data = @{}
            $eventData = $event.Element($ns + 'EventData')
            if ($eventData) { foreach ($d in $eventData.Elements()) { $data[(Attr $d 'Name')] = $d.Value } }
            $id = Attr $system.Element($ns + 'Execution') 'ProcessID'
            $busy[$id] = 1 + [int]$busy[$id]
            $status = [string]$data['Status']
            $line = $null
            if ($kind -eq '7') {
                $path = $keys[[string]$data['KeyObject']]
                if (-not $path) { $path = [string]$data['KeyName'] }
                $value = [string]$data['ValueName']
                if ($value -eq 'ssr-mark-before-set') { $marked = 1; $sawBefore = $true }
                elseif ($value -eq 'ssr-mark-after-set') { $marked = 2; $sawAfter = $true }
                elseif ($marked -eq 1) { $during.Add("$id read  $path | $value -> $status ($(([string]$data['DataSize']).Trim()) bytes)") }
                if ($value -notmatch $property -and $path -notmatch $Paths) { continue }
                if ($path -match '\\MMDevices\\Audio\\(Render|Capture)\\(\{[0-9A-Fa-f-]{36}\})\\Properties') {
                    $touched[$id] = $true
                    $path = "$($Matches[1]) $($Matches[2].ToLowerInvariant())"
                }
                if ($path -match 'SWD\\MMDEVAPI') { $touched[$id] = $true }
                $line = "read  $path | $value -> $status ($(([string]$data['DataSize']).Trim()) bytes)"
            } elseif ($kinds[$kind] -ne 'open') {
                # Listing a key's values or subkeys, or asking about the key itself.
                $path = $keys[[string]$data['KeyObject']]
                if (-not $path) { $path = [string]$data['KeyName'] }
                if ($marked -eq 1) { $during.Add("$id $($kinds[$kind]) $path -> $status") }
                if ($path -notmatch $Paths) { continue }
                if ($path -match '\\MMDevices\\Audio\\(Render|Capture)\\\{[0-9A-Fa-f-]{36}\}') { $touched[$id] = $true }
                $line = "$($kinds[$kind]) $path -> $status"
            } else {
                $path = ("$([string]$data['BaseName'])\$([string]$data['RelativeName'])").Trim('\')
                if ($marked -eq 1) { $during.Add("$id open  $path -> $status") }
                if ($status -match '^0x0+$|^0$') { $keys[[string]$data['KeyObject']] = $path }
                # A key that is not there is as telling as a value that is not.
                elseif ($path -match $Paths) { $line = "open  $path -> $status"; if ($path -match 'SWD\\MMDEVAPI') { $touched[$id] = $true } }
            }
            if ($line) {
                if (-not $byProcess[$id]) { $byProcess[$id] = New-Object System.Collections.Generic.List[string] }
                $byProcess[$id].Add($line)
            }
        } catch { $undecoded++ }
    }
} finally { $reader.Close() }

Write-Host "property-reads: $total registry events, $undecoded not decoded"
$busiest = $busy.GetEnumerator() | Sort-Object -Property @{ Expression = 'Value'; Descending = $true }, Name | Select-Object -First 8
Write-Host "property-reads: events by process, the busiest: $((@($busiest) | ForEach-Object { "$(Who $_.Key) $($_.Value)" }) -join ', ')"
foreach ($id in $byProcess.Keys | Sort-Object { [int]$_ }) {
    # Only the processes that read an endpoint's properties.
    if (-not $touched[$id]) { continue }
    $who = Who $id
    $list = $byProcess[$id]
    # The same few reads come round for every question the script asks, so
    # each distinct one is printed once, in the order first seen, with its count.
    $counts = [ordered]@{}
    foreach ($entry in $list) { $counts[$entry] = 1 + [int]$counts[$entry] }
    Write-Host "::group::Endpoint properties read, $Label, $who ($($list.Count) reads and failed opens, $($counts.Count) distinct)"
    $shown = 0
    foreach ($entry in $counts.Keys) {
        if ($shown++ -ge $Lines) { Write-Host "       (cut at $Lines lines)"; break }
        Write-Host ('{0,5}x {1}' -f $counts[$entry], $entry)
    }
    Write-Host '::endgroup::'
}
if ($sawBefore) {
    # Without the second mark the listing runs on to the end of the trace.
    $note = if ($sawAfter) { '' } else { '; the mark after the request is not in the trace, so this runs to its end' }
    Write-Host "::group::Registry activity of every process during the request, $Label ($($during.Count) opens and reads$note)"
    $shown = 0
    $previous = ''; $repeats = 0
    foreach ($entry in $during) {
        if ($entry -eq $previous) { $repeats++; continue }
        if ($repeats) { Write-Host "    (the same $repeats more times)"; $repeats = 0 }
        $previous = $entry
        if ($shown++ -ge 2 * $Lines) { Write-Host "    (cut at $(2 * $Lines) lines)"; break }
        $id, $rest = $entry -split ' ', 2
        Write-Host "$(Who $id) $rest"
    }
    if ($repeats) { Write-Host "    (the same $repeats more times)" }
    Write-Host '::endgroup::'
} elseif ($sawAfter) {
    # Nothing between the marks is not what this means: the first mark is
    # older than the oldest event the file kept.
    Write-Host 'property-reads: the trace does not reach back to the mark before the request, so there is no listing of the request itself'
} else {
    Write-Host 'property-reads: no marks in the trace (spatial-format.ps1 -Mark, or older than what the file kept), so no listing of the request itself'
}
Write-Host "::group::Endpoint names"
foreach ($guid in $endpointNames.Keys | Sort-Object) { Write-Host "$guid $($endpointNames[$guid])" }
Write-Host '::endgroup::'
exit 0
