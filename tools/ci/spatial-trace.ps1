#Requires -RunAsAdministrator
# Records, for a few seconds, what Windows' own audio engine logs about the
# spatial sound renderer and the device graph, and, before and after that,
# which spatial format is active on every output and the format its device is
# set to (spatial-format.ps1 -All). It is for comparing an endpoint where "Dolby Atmos for home theater" plays with
# ours, where audiodg creates the MAT pin and gives up: on build 26300 the
# renderer logs AsarInitialize with SpatialEncoderId all zeros and
# LockForProcess fails with 0x887C0077 (docs/testing/test-signed-pc.md, 3).
#
#   .\spatial-trace.ps1 -Seconds 15 -Out working-device.json
#   (start it, then play any sound on the endpoint to observe)
#
# Only the providers named below are enabled, so nothing else on the PC is
# recorded. The events carry endpoint ids, stream formats, APO class ids and
# HRESULTs. Audio.Service events can also name the playing app, so only two
# kinds are kept: its stream and device creation events, and those about
# encoders and spatial formats with all free text taken out, as it is from
# Audio.License. Read-only: it changes no audio setting.
param(
    [ValidateRange(3, 120)] [int] $Seconds = 15,
    [string] $Out = (Join-Path (Get-Location) 'spatial-trace.json')
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
Add-Type -AssemblyName System.Xml.Linq

# TraceLogging derives a provider's GUID from its name unless the program gives
# one, as it does for these three (trace_events.py reads them from Windows'
# binaries, builds 20348 to 26200). Up to v0.32.0 only the derived GUIDs were
# enabled, and the renderer recorded nothing. Both are now, whatever the build.
$Providers = [ordered]@{
    'Microsoft.Windows.Audio.Spatial.Renderer' = '{3B11F303-2E4F-4856-9A63-1DE8C1BAEBFB}'
    'Microsoft.Windows.Audio.Spatial.ResourceManager' = $null
    'Microsoft.Windows.Audio.Spatial.Metadata' = '{C9F9ECD3-6D24-46D8-B23F-37B53FA6447B}'
    'Microsoft.Windows.Audio.DeviceGraph' = $null
    'Microsoft.Windows.Audio.KernelStreamingEndpoint' = $null
    'Microsoft.Windows.Audio.Service' = $null
    'Microsoft.Windows.Audio.License' = '{030FA765-F1AE-448E-955B-44D76073E1DC}'
}
# Of the audio service's events, the ones about creating a stream and its device.
$ServiceEvents = '^(SaDevice|DestroyedSaDevice|StreamGroupCreationResult|SharedStreamGroupCreationResult|CAudioResourceManager::CreateStream:|DeriveStreamGroupParametersForStream|FallbackError)'

# And the ones about choosing an encoder and a format for spatial sound: what
# was asked for (SetDeviceSpatialSettingsRPC), what it was turned into, and the
# refusals (SetSpatialAudioSettingsFailed, ...NotSupported). trace_events.py
# finds this family in builds 20348, 26100 and 26200.
$EncoderEvents = 'Encoder|SpatialFormat|SpatialAudioFormat|Spatial(?:Audio)?(?:Endpoint)?Settings'

# Who may be named as the one who asked: Windows' own Settings and Sound
# control panel, Dolby Access, and spatial-format.ps1.
$Askers = 'SystemSettings', 'rundll32', 'DolbyAccess', 'powershell'

function Protect-ServiceValue([string] $field, [string] $value) {
    # tracerpt pads numbers with spaces.
    $value = $value.Trim()
    $guid = '[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}'
    if ($value -match '\A(?:true|false|0x[0-9a-f]+|[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:e[+-]?[0-9]+)?)\z' -or
        $value -match "\A(?:$guid|(?:\{0\.0\.0\.00000000\}\.)?\{$guid\})\z") { return $value }
    if ($field -ceq 'SpatialEnabled' -and $value -in 'Enabled', 'Disabled') { return $value }
    if ($field -cmatch 'Reason\z' -and $value -cmatch '\A[A-Za-z][A-Za-z0-9_ ]{0,63}\z') { return $value }
    "(text, $($value.Length) characters)"
}

function Get-SpatialSnapshot {
    try {
        $script = Join-Path $PSScriptRoot 'spatial-format.ps1'
        if (-not (Test-Path -LiteralPath $script -PathType Leaf)) { return @{ error = 'spatial-format.ps1 missing' } }
        $exe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
        $json = & $exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $script -All 2>$null
        if ($LASTEXITCODE -ne 0) { return @{ error = "spatial-format.ps1 exited with $LASTEXITCODE" } }
        $text = ($json -join "`n").Trim()
        if ($text.StartsWith('{')) {
            $snapshot = ConvertFrom-Json -InputObject $text
            if ($null -ne $snapshot) { return $snapshot }
        }
        @{ error = 'spatial-format.ps1 returned no JSON object' }
    } catch {
        # A parser error can quote the child's output. Never copy it into the trace.
        @{ error = 'could not read spatial-format.ps1 output' }
    }
}

# The provider GUID TraceLogging and EventSource derive from a provider name:
# SHA-1 of a fixed namespace and the upper-cased name in UTF-16BE, with the
# version nibble set to 5.
function Get-ProviderGuid([string] $name) {
    $namespace = [byte[]](0x48, 0x2C, 0x2D, 0xB2, 0xC3, 0x90, 0x47, 0xC8, 0x87, 0xF8, 0x1A, 0x15, 0xBF, 0xC1, 0x30, 0xFB)
    $sha = [Security.Cryptography.SHA1]::Create()
    try { $hash = $sha.ComputeHash($namespace + [Text.Encoding]::BigEndianUnicode.GetBytes($name.ToUpperInvariant())) } finally { $sha.Dispose() }
    $bytes = [byte[]]$hash[0..15]
    $bytes[7] = ($bytes[7] -band 0x0F) -bor 0x50
    (New-Object Guid (, $bytes)).ToString('B').ToUpperInvariant()
}

$session = 'SpatialSoftReceiverSpatialTrace'
$work = Join-Path ([IO.Path]::GetTempPath()) "ssr-spatial-trace-$PID"
New-Item -ItemType Directory -Force -Path $work | Out-Null
$etl = Join-Path $work 'trace.etl'
$xml = Join-Path $work 'trace.xml'
$names = @{}
$result = [ordered]@{ seconds = $Seconds; os_build = $null; providers = @(); events = @()
    spatial = [ordered]@{ before = Get-SpatialSnapshot; after = $null }; error = $null }
try {
    $version = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
    $result.os_build = "$($version.CurrentBuild).$($version.UBR)"
    & logman.exe stop $session -ets 2>&1 | Out-Null
    $first = $true
    foreach ($name in $Providers.Keys) {
        foreach ($guid in @($Providers[$name], (Get-ProviderGuid $name)) | Where-Object { $_ }) {
            $names[$guid] = $name
            $result.providers += [ordered]@{ name = $name; guid = $guid }
            # One of the recordings on a runner ended before it began, most likely
            # because the session was refused, so ask a few times.
            for ($try = 1; ; $try++) {
                if ($first) { & logman.exe start $session -p $guid 0xffffffffffffffff 0xff -o $etl -ets -bs 1024 -nb 16 128 | Out-Null }
                else { & logman.exe update $session -p $guid 0xffffffffffffffff 0xff -ets | Out-Null }
                if ($LASTEXITCODE -eq 0) { break }
                if ($try -eq 5) { throw "logman could not enable $name ($('0x{0:X8}' -f $LASTEXITCODE))" }
                Start-Sleep -Seconds 1
            }
            $first = $false
        }
    }
    [Console]::Error.WriteLine("spatial-trace: recording for $Seconds s; play a sound on the endpoint now")
    Start-Sleep -Seconds $Seconds
    & logman.exe stop $session -ets | Out-Null
    $result.spatial.after = Get-SpatialSnapshot
    & tracerpt.exe $etl -o $xml -of XML -y 2>&1 | Out-Null
    if (-not (Test-Path -LiteralPath $xml)) { throw 'tracerpt wrote no XML' }

    $processes = @{}
    $born = @{}
    foreach ($p in Get-Process -ErrorAction SilentlyContinue) {
        $processes[[string]$p.Id] = $p.ProcessName
        # Windows does not tell it of every process.
        try { $born[[string]$p.Id] = $p.StartTime.ToUniversalTime() } catch { continue }
    }
    $ns = [System.Xml.Linq.XNamespace]'http://schemas.microsoft.com/win/2004/08/events/event'
    $settings = New-Object System.Xml.XmlReaderSettings
    $settings.CheckCharacters = $false
    $reader = [System.Xml.XmlReader]::Create($xml, $settings)
    $events = New-Object System.Collections.Generic.List[object]
    try {
        while (-not $reader.EOF) {
            if ($reader.NodeType -ne [System.Xml.XmlNodeType]::Element -or $reader.LocalName -ne 'Event') { [void]$reader.Read(); continue }
            $event = [System.Xml.Linq.XElement]::ReadFrom($reader)
            $system = $event.Element($ns + 'System')
            $provider = $system.Element($ns + 'Provider')
            $guid = ([string]$provider.Attribute('Guid').Value).ToUpperInvariant()
            if (-not $names.ContainsKey($guid)) { continue }
            $rendering = $event.Element($ns + 'RenderingInfo')
            $eventName = ''
            if ($rendering) {
                foreach ($tag in 'EventName', 'Task') {
                    $element = $rendering.Element($ns + $tag)
                    if ($element -and $element.Value) { $eventName = $element.Value; break }
                }
            }
            if (-not $eventName) { $eventName = "id $($system.Element($ns + 'EventID').Value)" }
            $service = $names[$guid] -eq 'Microsoft.Windows.Audio.Service'
            if ($service -and $eventName -notmatch $ServiceEvents -and $eventName -notmatch $EncoderEvents) { continue }
            # Free text goes from the events that may name an app or a device.
            $extra = $names[$guid] -eq 'Microsoft.Windows.Audio.License' -or ($service -and $eventName -notmatch $ServiceEvents)
            $fields = [ordered]@{}
            foreach ($section in 'EventData', 'UserData') {
                $data = $event.Element($ns + $section)
                if (-not $data) { continue }
                foreach ($d in $data.Descendants()) {
                    if ($d.HasElements) { continue }
                    $attribute = $d.Attribute('Name')
                    $field = if ($attribute) { $attribute.Value } else { $d.Name.LocalName }
                    $fields[$field] = if ($extra) { Protect-ServiceValue $field $d.Value } else { $d.Value }
                }
            }
            $time = ([datetime]$system.Element($ns + 'TimeCreated').Attribute('SystemTime').Value).ToUniversalTime()
            if ($extra -and $fields.Contains('procId')) {
                $asker = $processes[$fields['procId']]
                # The list is made after the recording. Windows gives the
                # number of a process that has ended to another one.
                if ($born[$fields['procId']] -gt $time) { $asker = $null }
                $fields['asker'] = if ($asker -in $Askers) { $asker } elseif ($asker) { 'other' } else { 'ended' }
            }
            $execution = $system.Element($ns + 'Execution')
            $id = [string]$execution.Attribute('ProcessID').Value
            $process = if ($processes[$id] -in 'audiodg', 'svchost') { $processes[$id] } else { 'other' }
            $events.Add([ordered]@{
                time = $time.ToString('HH:mm:ss.fff')
                process = $process
                provider = ($names[$guid] -replace '^Microsoft\.Windows\.Audio\.', '')
                event = $eventName
                fields = $fields
            })
        }
    } finally { $reader.Dispose() }
    $result.events = $events.ToArray()
} catch {
    # Our own words as they are; of Windows' only the kind, since a message can
    # hold a path with the account's name.
    $reason = $_.Exception
    $result.error = if ($reason.GetType() -eq [Management.Automation.RuntimeException]) { $reason.Message }
        else { '{0} (0x{1:X8}), line {2}' -f $reason.GetBaseException().GetType().Name, $reason.GetBaseException().HResult, $_.InvocationInfo.ScriptLineNumber }
    & logman.exe stop $session -ets 2>&1 | Out-Null
} finally {
    if ($null -eq $result.spatial.after) { $result.spatial.after = Get-SpatialSnapshot }
    Remove-Item -Recurse -Force -LiteralPath $work -ErrorAction SilentlyContinue
}
[IO.File]::WriteAllText($Out, ($result | ConvertTo-Json -Depth 10 -Compress), (New-Object Text.UTF8Encoding($false)))
[ordered]@{ out = $Out; events = @($result.events).Count; error = $result.error } | ConvertTo-Json -Compress
