# Starts, or stops and prints, an ETW session on the kernel's registry provider
# (key opens and value queries only), and lists which audio endpoint
# properties each process read meanwhile: in order, with the status of every
# read. Windows refuses "Dolby Atmos for home theater" on our endpoints from
# the endpoint's property store alone (mat-probe.yml: the process that asks
# opens that store and nothing else answers), and the store's own events do
# not name the properties. A read that fails, or the last one before the two
# choices part ways, names what decides. Diagnosis only; never fails; CI only.
#
#   ./tools/ci/property-reads.ps1 -Start
#   ... the thing to observe ...
#   ./tools/ci/property-reads.ps1 -Stop
param(
    [switch] $Start,
    [switch] $Stop,
    # Names the session and its files, so one job can keep several traces.
    [string] $Label = 'spatial',
    # Besides the endpoints' property stores, keys whose path matches are
    # listed too (where spatial formats and their encoders are registered).
    [string] $Paths = 'MMDevices|Spatial|Dolby|Atmos|\\Audio\\',
    # At most this many lines for one process.
    [int] $Lines = 500
)
$ErrorActionPreference = 'Continue'
$Session = "SpatialSoftReceiverRegistry-$Label"
$etl = Join-Path $env:RUNNER_TEMP "property-reads-$Label.etl"

if ($Start) {
    Remove-Item -LiteralPath $etl -ErrorAction SilentlyContinue
    # 0x2000 OpenKey, 0x1000 CreateKey, 0x400 QueryValueKey.
    & logman.exe start $Session -p Microsoft-Windows-Kernel-Registry 0x3400 0xff -o $etl -ets -bs 1024 -nb 32 256 2>&1 |
        Select-Object -Last 1 | Write-Host
    exit 0
}
if (-not $Stop) { Write-Host 'property-reads.ps1: pass -Start or -Stop'; exit 0 }

& logman.exe stop $Session -ets 2>&1 | Select-Object -Last 1 | Write-Host
if (-not (Test-Path -LiteralPath $etl)) { Write-Host "no trace file at $etl"; exit 0 }
$xml = Join-Path $env:RUNNER_TEMP "property-reads-$Label.xml"
Remove-Item -LiteralPath $xml -ErrorAction SilentlyContinue
& tracerpt.exe $etl -o $xml -of XML -y 2>&1 | Select-Object -Last 3 | Write-Host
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
function Text($element) { if ($element) { $element.Value } else { '' } }
function Attr($element, [string] $name) {
    if ($element) { $attribute = $element.Attribute($name); if ($attribute) { return $attribute.Value } }
    ''
}
$property = '^\{[0-9A-Fa-f-]{36}\},\d+$'
# Key object to path, as the opens told it; an address is reused after a close,
# and the latest open is the one a later query means.
$keys = @{}
$byProcess = @{}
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
            if ($kind -ne '1' -and $kind -ne '2' -and $kind -ne '7') { continue }
            $data = @{}
            $eventData = $event.Element($ns + 'EventData')
            if ($eventData) { foreach ($d in $eventData.Elements()) { $data[(Attr $d 'Name')] = $d.Value } }
            $id = Attr $system.Element($ns + 'Execution') 'ProcessID'
            $status = [string]$data['Status']
            $line = $null
            if ($kind -eq '7') {
                $path = $keys[[string]$data['KeyObject']]
                if (-not $path) { $path = [string]$data['KeyName'] }
                $value = [string]$data['ValueName']
                if ($value -notmatch $property -and $path -notmatch $Paths) { continue }
                if ($path -match '\\MMDevices\\Audio\\(Render|Capture)\\(\{[0-9A-Fa-f-]{36}\})\\Properties') {
                    $touched[$id] = $true
                    $path = "$($Matches[1]) $($Matches[2].ToLowerInvariant())"
                }
                $line = "read  $path | $value -> $status ($([string]$data['DataSize']) bytes)"
            } else {
                $path = ("$([string]$data['BaseName'])\$([string]$data['RelativeName'])").Trim('\')
                if ($status -match '^0x0+$|^0$') { $keys[[string]$data['KeyObject']] = $path }
                # A key that is not there is as telling as a value that is not.
                elseif ($path -match $Paths) { $line = "open  $path -> $status" }
            }
            if ($line) {
                if (-not $byProcess[$id]) { $byProcess[$id] = New-Object System.Collections.Generic.List[string] }
                $stamp = Attr $system.Element($ns + 'TimeCreated') 'SystemTime'
                $time = ([datetime]::Parse($stamp, [Globalization.CultureInfo]::InvariantCulture,
                    [Globalization.DateTimeStyles]::AdjustToUniversal)).ToString('HH:mm:ss.fff')
                $byProcess[$id].Add("$time $line")
            }
        } catch { $undecoded++ }
    }
} finally { $reader.Close() }

Write-Host "property-reads: $total registry events, $undecoded not decoded"
foreach ($id in $byProcess.Keys | Sort-Object { [int]$_ }) {
    # Only the processes that read an endpoint's properties.
    if (-not $touched[$id]) { continue }
    $who = if ($processNames[$id]) { "$($processNames[$id])[$id]" } else { "pid $id" }
    $list = $byProcess[$id]
    Write-Host "::group::Endpoint properties read, $Label, $who ($($list.Count) reads and failed opens)"
    $shown = 0
    $previous = ''; $repeats = 0
    foreach ($entry in $list) {
        $text = $entry.Substring(13)
        if ($text -eq $previous) { $repeats++; continue }
        if ($repeats) { Write-Host "             (the same $repeats more times)"; $repeats = 0 }
        $previous = $text
        if ($shown++ -ge $Lines) { Write-Host "             (cut at $Lines lines)"; break }
        Write-Host $entry
    }
    if ($repeats) { Write-Host "             (the same $repeats more times)" }
    Write-Host '::endgroup::'
}
Write-Host "::group::Endpoint names"
foreach ($guid in $endpointNames.Keys | Sort-Object) { Write-Host "$guid $($endpointNames[$guid])" }
Write-Host '::endgroup::'
exit 0
