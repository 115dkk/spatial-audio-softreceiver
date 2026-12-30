# Reads, and with -Set chooses, the Windows spatial sound format of one of our
# endpoints through the public WinRT API Windows.Media.Audio.
# SpatialAudioDeviceConfiguration (Windows 10 2004 and later), the one the
# Settings app's "Spatial audio" list stands on. Windows PowerShell 5.1 only:
# PowerShell 7 has no WinRT projection.
#
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/ci/spatial-format.ps1 -Endpoint 0
#   powershell.exe ... -Endpoint 0 -Set DolbyAtmosForHomeTheater
#   powershell.exe ... -All   # every active output, and the GUID of each format
#
# Prints one JSON object: whether the endpoint takes spatial sound, which
# formats it supports, the active and default formats, and the status of the
# -Set request. A step of the probe that cannot run is reported in `error`
# instead of failing, so the MAT probe job shows how far a runner gets.
param(
    [ValidateRange(0, 2)] [int] $Endpoint = 0,
    [string] $Set = '',
    # Another render endpoint's MMDevice id instead of ours (trying the script
    # on a PC without the driver).
    [string] $MmDeviceId = '',
    # Reads two registry values that do not exist, one before and one after
    # the -Set request, so a registry trace of this process
    # (property-reads.ps1) shows which reads belong to the request.
    [switch] $Mark,
    [switch] $All
)
$ErrorActionPreference = 'Stop'
if ($All -and $PSBoundParameters.ContainsKey('Set')) { throw '-All cannot be combined with -Set' }
[Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)

# MMDevice ids map to WinRT device interface ids under the audio render class.
$RenderInterfaceClass = '{e6327cad-dcec-4949-ae8a-991e976a79d2}'
$Formats = 'WindowsSonic', 'DolbyAtmosForHeadphones', 'DolbyAtmosForHomeTheater', 'DolbyAtmosForSpeakers',
    'DTSHeadphoneX', 'DTSXUltra', 'DTSXForHomeTheater'

function Resolve-WinRtType([string] $name) {
    foreach ($assembly in 'Windows.Media.Audio', 'Windows.Media', 'Windows.Foundation.UniversalApiContract') {
        try {
            $type = [type]"$name, $assembly, ContentType=WindowsRuntime"
            if ($type) { return $type }
        } catch { }
    }
    throw "the WinRT type $name is not available on this Windows"
}

function Wait-Operation($operation, [type] $resultType) {
    $asTask = [System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
        $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and
        $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
    } | Select-Object -First 1
    $task = $asTask.MakeGenericMethod($resultType).Invoke($null, @($operation))
    if (-not $task.Wait(30000)) { throw 'the WinRT operation did not finish in 30 s' }
    $task.Result
}

function Get-InterfaceId([string] $id) {
    "\\?\SWD#MMDEVAPI#$id#$RenderInterfaceClass"
}

# Do not copy exception messages (which can include paths or names) into traces.
function Add-ProbeError($record, [string] $step, $exception) {
    $reason = '{0}: {1} (0x{2:X8})' -f $step, $exception.GetBaseException().GetType().Name, $exception.GetBaseException().HResult
    if ($record.error) { $record.error += "; $reason" } else { $record.error = $reason }
}

function Get-SpatialApi {
    Add-Type -AssemblyName System.Runtime.WindowsRuntime
    $configType = Resolve-WinRtType 'Windows.Media.Audio.SpatialAudioDeviceConfiguration'
    $subtypeType = Resolve-WinRtType 'Windows.Media.Audio.SpatialAudioFormatSubtype'
    $names = @{}
    $subtypes = @{}
    foreach ($format in $Formats) {
        try {
            $subtype = [string]$subtypeType::$format
            if (-not $subtype) { continue }
            $subtypes[$format] = $subtype
            $names[$subtype] = $format
            if ($All) { $names[$subtype.Trim('{}')] = $format }
        } catch { $subtypes[$format] = $_.Exception }
    }
    @{ Config = $configType; Subtype = $subtypeType; Names = $names; Subtypes = $subtypes }
}

function Read-SpatialFormat($result, [string] $deviceId, $api) {
    $configType = $api.Config
    $subtypeType = $api.Subtype
    $config = $configType::GetForDeviceId($deviceId)
    if ($All -and $null -eq $config) { throw 'no spatial configuration' }
    $result.spatial_supported = [bool]$config.IsSpatialAudioSupported

    foreach ($format in $Formats) {
        $subtype = $api.Subtypes[$format]
        if (-not $subtype) { continue }
        try {
            if ($subtype -is [Exception]) { throw $subtype }
            $result.formats[$format] = [bool]$config.IsSpatialAudioFormatSupported($subtype)
        } catch {
            if ($All) { Add-ProbeError $result $format $_.Exception }
            else { $result.formats[$format] = "unknown: $($_.Exception.Message)" }
        }
    }
    $named = {
        param($subtype)
        if (-not $subtype) { return 'none' }
        $key = if ($All) { $subtype.Trim('{}') } else { $subtype }
        # An output without a spatial format answers with a GUID of zeros.
        if (($subtype -as [guid]) -eq [guid]::Empty) { return 'none' }
        if ($api.Names[$key]) { return $api.Names[$key] }
        if ($All -and -not ($subtype -as [guid])) { throw 'unexpected spatial subtype' }
        $subtype
    }
    $result.active = & $named ([string]$config.ActiveSpatialAudioFormat)
    $result.default = & $named ([string]$config.DefaultSpatialAudioFormat)

    if ($Set) {
        $subtype = [string]$subtypeType::$Set
        if (-not $subtype) { throw "unknown spatial format $Set" }
        $resultType = Resolve-WinRtType 'Windows.Media.Audio.SetDefaultSpatialAudioFormatResult'
        $marks = if ($Mark) { [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey('SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices') }
        if ($marks) { $null = $marks.GetValue('ssr-mark-before-set') }
        $outcome = Wait-Operation ($config.SetDefaultSpatialAudioFormatAsync($subtype)) $resultType
        if ($marks) { $null = $marks.GetValue('ssr-mark-after-set'); $marks.Close() }
        $result.set = [ordered]@{ format = $Set; status = [string]$outcome.Status }
        $result.active = & $named ([string]$config.ActiveSpatialAudioFormat)
        $result.default = & $named ([string]$config.DefaultSpatialAudioFormat)
    }
}

function Read-DeviceFormat([byte[]] $bytes) {
    if ($null -eq $bytes) { return $null }
    # MMDevices stores an 8-byte PROPVARIANT header before WAVEFORMATEX.
    $at = 8
    if ($bytes.Length -lt $at + 16) { throw 'short WAVEFORMATEX' }
    $tag = [BitConverter]::ToUInt16($bytes, $at)
    $mask = 0
    if ($tag -eq 0xfffe) {
        if ($bytes.Length -lt $at + 40) { throw 'short WAVEFORMATEXTENSIBLE' }
        $mask = [BitConverter]::ToUInt32($bytes, $at + 20)
        $subformat = [guid]::new([byte[]]$bytes[($at + 24)..($at + 39)])
    } else {
        # A plain wave tag uses the standard WAVEFORMATEX GUID namespace.
        $subformat = [guid]('{0:x8}-0000-0010-8000-00aa00389b71' -f $tag)
    }
    [ordered]@{
        subformat = $subformat.ToString('B')
        channels = [BitConverter]::ToUInt16($bytes, $at + 2)
        rate = [BitConverter]::ToUInt32($bytes, $at + 4)
        bits = [BitConverter]::ToUInt16($bytes, $at + 14)
        mask = '0x{0:x}' -f $mask
    }
}

function Get-SpatialSnapshot {
    $report = [ordered]@{ os_build = $null; subtypes = [ordered]@{}; endpoints = @(); error = $null }
    try {
        $version = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
        $report.os_build = "$($version.CurrentBuild).$($version.UBR)"
    } catch { Add-ProbeError $report 'Windows build' $_.Exception }
    $ours = @{}
    try {
        . (Join-Path $PSScriptRoot 'endpoints.ps1')
        foreach ($item in @(Get-SpatialEndpoints)) { $ours[$item.id] = $item.endpoint }
    } catch { Add-ProbeError $report 'endpoint ownership' $_.Exception }

    # The GUIDs are not in Microsoft's documentation, and Windows' own events
    # name an encoder by nothing else.
    $api = $null
    try {
        $api = Get-SpatialApi
        foreach ($format in $Formats) {
            if ($api.Subtypes[$format] -is [string]) { $report.subtypes[$format] = $api.Subtypes[$format] }
        }
    } catch { Add-ProbeError $report 'WinRT' $_.Exception }
    $render = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render'
    try {
        foreach ($key in Get-ChildItem -LiteralPath $render) {
            try {
                # DEVICE_STATE_* is in the lowest four bits. Windows can keep
                # more above them (0x10000001 on a PC with build 26300).
                if (($key.GetValue('DeviceState') -band 0xf) -ne 1) { continue }
                $id = '{0.0.0.00000000}.' + ([guid]$key.PSChildName).ToString('B')
            } catch { Add-ProbeError $report 'render endpoint state' $_.Exception; continue }
            $one = [ordered]@{ id = $id; ours = $ours[$id]; spatial_supported = $null; active = $null
                default = $null; formats = [ordered]@{}; device_format = $null; error = $null }
            try {
                $props = Get-ItemProperty -LiteralPath (Join-Path $key.PSPath 'Properties')
                $one.device_format = Read-DeviceFormat $props.'{f19f064d-082c-4e27-bc73-6882a1bb8e4c},0'
            } catch { Add-ProbeError $one 'device format' $_.Exception }
            if ($api) {
                try { Read-SpatialFormat $one (Get-InterfaceId $id) $api }
                catch { Add-ProbeError $one 'spatial format' $_.Exception }
            }
            $report.endpoints += $one
        }
    } catch { Add-ProbeError $report 'render endpoints' $_.Exception }
    $report
}

if ($All) {
    ConvertTo-Json -InputObject (Get-SpatialSnapshot) -Depth 6 -Compress
    return
}

$result = [ordered]@{ endpoint = $Endpoint; mmdevice_id = $null; device_id = $null; spatial_supported = $null
    formats = [ordered]@{}; active = $null; default = $null; set = $null; error = $null }
try {
    if ($MmDeviceId) {
        $result.mmdevice_id = $MmDeviceId
    } else {
        # The helper's objects, not its JSON: Windows PowerShell's
        # ConvertFrom-Json hands an array over as one object, and a filter on
        # endpoint 0 then reads as false.
        . (Join-Path $PSScriptRoot 'endpoints.ps1')
        $ours = @(Get-SpatialEndpoints) | Where-Object { $_.endpoint -eq $Endpoint } | Select-Object -First 1
        if (-not $ours) { throw "endpoint $Endpoint of our driver is not present" }
        $result.mmdevice_id = $ours.id
    }
    $result.device_id = Get-InterfaceId $result.mmdevice_id
    Read-SpatialFormat $result $result.device_id (Get-SpatialApi)
} catch {
    $result.error = $_.Exception.Message
}
ConvertTo-Json -InputObject $result -Depth 4 -Compress
