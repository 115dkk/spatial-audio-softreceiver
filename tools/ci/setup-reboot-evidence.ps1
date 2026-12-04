# Prints and saves what Windows recorded about our device while ssr-setup
# worked on it: the part of the device installation log written since
# -LogOffset, the PnP events since -Since, and the state of the device node,
# its service and its endpoints now. It reads only. CI only.
#
#   $since = Get-Date
#   $offset = (Get-Item "$env:windir\INF\setupapi.dev.log").Length
#   ... ssr-setup ...
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/ci/setup-reboot-evidence.ps1 `
#       -Since $since.ToString('o') -LogOffset $offset -Out <folder> -Label repair
#
# Why: `ssr-setup repair` (UpdateDriverForPlugAndPlayDevices on the running
# device) came back asking for a reboot in three Driver runs on windows-2022
# (2026-11-10 and twice on 2026-12-03), each time right after `restart-device`,
# and the job's log held only that sentence. The device installation log names
# the reason Windows had (a vetoed removal and who vetoed it, or a device that
# did not start and its problem code), and the job did not keep it.
param(
    [Parameter(Mandatory)] [datetime] $Since,
    [long] $LogOffset = 0,
    [Parameter(Mandatory)] [string] $Out,
    [string] $Label = 'setup',
    # How many lines of the installation log to print; the file keeps all.
    [int] $PrintLines = 400
)
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
. (Join-Path $PSScriptRoot 'package-identities.ps1')

function Show([string] $title, [scriptblock] $body) {
    Write-Host "::group::$title"
    try { & $body } catch { Write-Host "  (failed: $($_.Exception.Message))" }
    Write-Host '::endgroup::'
}

New-Item -ItemType Directory -Force -Path $Out | Out-Null
Write-Host "evidence since $($Since.ToUniversalTime().ToString('HH:mm:ss.fff'))Z, taken at $((Get-Date).ToUniversalTime().ToString('HH:mm:ss.fff'))Z"

Show "Device installation log since the mark ($Label)" {
    $path = Join-Path $env:windir 'INF\setupapi.dev.log'
    $stream = [IO.File]::Open($path, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
    try {
        # A log shorter than the mark is a new file: all of it.
        $start = [Math]::Max($LogOffset, 0)
        if ($start -gt $stream.Length) { $start = 0 }
        $null = $stream.Seek($start, [IO.SeekOrigin]::Begin)
        $bytes = New-Object byte[] ($stream.Length - $start)
        $read = 0
        while ($read -lt $bytes.Length) {
            $got = $stream.Read($bytes, $read, $bytes.Length - $read)
            if ($got -le 0) { break }
            $read += $got
        }
    } finally { $stream.Dispose() }
    $saved = Join-Path $Out "$Label-setupapi.dev.log"
    [IO.File]::WriteAllBytes($saved, $bytes)
    Write-Host "  $read bytes from offset $start saved to $saved"
    $lines = @([Text.Encoding]::Default.GetString($bytes, 0, $read) -split "`r?`n")
    if ($lines.Count -gt $PrintLines) {
        Write-Host "  (the last $PrintLines of $($lines.Count) lines)"
        $lines = $lines[($lines.Count - $PrintLines)..($lines.Count - 1)]
    }
    foreach ($line in $lines) { Write-Host $line }
}

Show "PnP events since the mark ($Label)" {
    $logs = @(
        @{ LogName = 'System'; ProviderName = 'Microsoft-Windows-Kernel-PnP', 'Microsoft-Windows-UserPnp', 'Service Control Manager' },
        @{ LogName = 'Microsoft-Windows-Kernel-PnP/Configuration' },
        @{ LogName = 'Microsoft-Windows-Kernel-PnP/Device Management' },
        @{ LogName = 'Microsoft-Windows-UserPnp/DeviceInstall' }
    )
    $text = New-Object Collections.Generic.List[string]
    foreach ($log in $logs) {
        $filter = $log.Clone()
        $filter.StartTime = $Since
        $text.Add("== $($log.LogName)")
        try {
            $events = @(Get-WinEvent -FilterHashtable $filter -ErrorAction Stop | Sort-Object TimeCreated)
        } catch {
            $text.Add("  (none: $($_.Exception.Message))")
            continue
        }
        foreach ($event in $events) {
            $message = ([string]$event.Message) -replace '\s+', ' '
            if ($message.Length -gt 600) { $message = $message.Substring(0, 600) + ' ...' }
            $text.Add(("  {0}Z {1,5} {2}: {3}" -f $event.TimeCreated.ToUniversalTime().ToString('HH:mm:ss.fff'), $event.Id, $event.ProviderName, $message))
        }
    }
    $text | Set-Content -Encoding UTF8 (Join-Path $Out "$Label-events.txt")
    foreach ($line in $text) { Write-Host $line }
}

Show "Device node, service and endpoints now ($Label)" {
    $nodes = @(Get-PnpDevice -ErrorAction Stop | Where-Object { $_.HardwareID -contains $SpatialPackage.HardwareId })
    if (-not $nodes.Count) { Write-Host "  no device with hardware id $($SpatialPackage.HardwareId)" }
    $keys = 'DEVPKEY_Device_DevNodeStatus', 'DEVPKEY_Device_ProblemCode', 'DEVPKEY_Device_ProblemStatus',
        'DEVPKEY_Device_IsRebootRequired', 'DEVPKEY_Device_IsPresent', 'DEVPKEY_Device_DriverInfPath',
        'DEVPKEY_Device_DriverVersion', 'DEVPKEY_Device_InstallDate', 'DEVPKEY_Device_LastArrivalDate',
        'DEVPKEY_Device_LastRemovalDate'
    foreach ($node in $nodes) {
        Write-Host "  $($node.InstanceId): status $($node.Status), problem $($node.Problem), code $($node.ConfigManagerErrorCode), present $($node.Present)"
        foreach ($key in $keys) {
            try {
                $property = Get-PnpDeviceProperty -InstanceId $node.InstanceId -KeyName $key -ErrorAction Stop
                $value = $property.Data
                if ($value -is [datetime]) { $value = $value.ToUniversalTime().ToString('HH:mm:ss.fff') + 'Z' }
                if ($key -eq 'DEVPKEY_Device_DevNodeStatus') { $value = '0x{0:X8}' -f [uint32]$value }
                Write-Host "    $key = $value"
            } catch {
                Write-Host "    $key : (not there)"
            }
        }
    }
    Write-Host "  service $($SpatialPackage.Service):"
    (& sc.exe query $SpatialPackage.Service 2>&1) | Where-Object { "$_".Trim() } | ForEach-Object { Write-Host "    $_" }
    . (Join-Path $PSScriptRoot 'endpoints.ps1')
    $states = @{ 1 = 'active'; 2 = 'disabled'; 4 = 'not present'; 8 = 'unplugged' }
    $endpoints = @(Get-SpatialEndpoints)
    Write-Host "  endpoints: $($endpoints.Count)"
    foreach ($item in $endpoints) { Write-Host "    $($item.endpoint) $($states[[int]$item.state]) $($item.id)" }
    foreach ($process in @(Get-Process -Name audiodg -ErrorAction SilentlyContinue)) {
        $started = '?'
        try { $started = $process.StartTime.ToUniversalTime().ToString('HH:mm:ss.fff') + 'Z' } catch { }
        Write-Host "  audiodg.exe $($process.Id) started $started"
    }
}
exit 0
