# What Dolby Access told Windows about each audio output, next to what kind of
# device the output is. Windows asks Dolby Access whether an output may use a
# Dolby format, and turns home theater down on an output for which the answer
# is IsAudioRendererCapable: False (docs/testing/test-signed-pc.md, 3). An
# output that home theater does work on, next to ours, may show what the answer
# goes by.
#
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File dolby-answers.ps1 -Out dolby-answers.json
#
# Reads Dolby Access's own logs, the registry and the public spatial sound API
# (spatial-format.ps1, which has to be in the same folder); it changes nothing
# and needs no administrator. Writes one JSON object to -Out, as UTF-8, or
# prints it: Windows PowerShell 5.1 garbles a name that is not in English when
# it redirects another PowerShell's output. Device names are in it;
# serial numbers and account names are not. Windows PowerShell 5.1.
param(
    # Where Dolby Access keeps its logs, if not in this user's profile.
    [string] $Logs = '',
    [string] $Out = ''
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
$report = [ordered]@{ os_build = $null; dolby_access = $null; remote_session = $null; logs = @(); outputs = @(); setup = @(); errors = @() }

# The answers in the logs: endpoint GUID -> format -> what was said of it.
function Read-Answers([string[]] $files) {
    $answers = @{}
    foreach ($file in $files) {
        $endpoint = $format = $sku = $time = $null
        foreach ($line in Get-Content -LiteralPath $file -Encoding UTF8) {
            if ($line -match '^\[(\d{4}/\d\d/\d\d \d\d:\d\d:\d\d)') { $time = $Matches[1]; $endpoint = $format = $sku = $null }
            if ($line -match '^\s+AudioRendererId: .*\.(\{[0-9a-fA-F-]{36}\})') { $endpoint = $Matches[1].ToLowerInvariant() }
            elseif ($line -match '^\s+MediaCodecName: (\w+)') { $format = $Matches[1] }
            elseif ($line -match '^\s+Sku: (\w+)') { $sku = $Matches[1] }
            elseif ($endpoint -and $format -and $line -match '^\s+IsAudioRendererCapable: (\w+)') {
                if (-not $answers[$endpoint]) { $answers[$endpoint] = [ordered]@{} }
                $one = $answers[$endpoint][$format]
                if (-not $one) { $one = $answers[$endpoint][$format] = [ordered]@{ capable = $null; sku = $null; last = $null; said_true = 0; said_false = 0 } }
                $one.capable = $Matches[1] -eq 'True'; $one.sku = $sku; $one.last = $time
                if ($one.capable) { $one.said_true++ } else { $one.said_false++ }
                $endpoint = $format = $sku = $null
            }
        }
    }
    $answers
}

# What came of choosing a format inside the app: its message with the lines
# that belong to it, without the device's name.
function Read-Setup([string[]] $files) {
    foreach ($file in $files) {
        $entry = $null
        foreach ($line in Get-Content -LiteralPath $file -Encoding UTF8) {
            if ($line -match '^\[(\d{4}/\d\d/\d\d \d\d:\d\d:\d\d)') {
                if ($entry) { $entry; $entry = $null }
                if ($line -match 'Setting codec (\w+)') { $entry = [ordered]@{ time = $line.Substring(1, 19); result = $Matches[1] } }
            } elseif ($entry -and $line -match '^\s+(Codec|Form Factor|Hardware ID|Status|Status details): (.*)$') {
                $name = $Matches[1].ToLowerInvariant().Replace(' ', '_')
                $value = $Matches[2].Trim()
                # It is the path of one device, whose last part can be a serial
                # number; and a message can quote a file's path.
                if ($name -eq 'hardware_id') { $value = ($value.Split('\') | Select-Object -First 2) -join '\' }
                $entry[$name] = $value -replace '([A-Za-z]:|\\)\\?[^\s''"]*\\.*$', '(path)'
            }
        }
        if ($entry) { $entry }
    }
}

# Without Windows' message: it can hold a path with the account's name or a
# device's serial number.
function Add-Problem([string] $step, $record) {
    $reason = $record.Exception.GetBaseException()
    $script:report.errors += '{0}: {1} (0x{2:X8}), line {3}' -f $step, $reason.GetType().Name, $reason.HResult, $record.InvocationInfo.ScriptLineNumber
}

$answers = @{}
try {
    if (-not $Logs) {
        $package = Get-AppxPackage -Name 'DolbyLaboratories.DolbyAccess' | Select-Object -First 1
        if ($package) {
            $report.dolby_access = [string]$package.Version
            $Logs = Join-Path $env:LOCALAPPDATA "Packages\$($package.PackageFamilyName)\LocalCache"
        }
    }
    if ($Logs) {
        $asked = @(Get-ChildItem (Join-Path $Logs '*') -Include 'appservice_*.log' | Where-Object Name -Match '^appservice_\d{8}\.log$' | Sort-Object Name | ForEach-Object FullName)
        $chosen = @(Get-ChildItem (Join-Path $Logs '*') -Include 'DolbyAccess_*.log' | Where-Object Name -Match '^DolbyAccess_\d{8}\.log$' | Sort-Object Name | ForEach-Object FullName)
        $report.logs = @($asked + $chosen | ForEach-Object { Split-Path -Leaf $_ })
        if ($asked) { $answers = Read-Answers $asked }
        if ($chosen) { $report.setup = @(Read-Setup $chosen | Select-Object -Last 12) }
    }
} catch { Add-Problem 'logs' $_ }

# Over Remote Desktop the spatial sound API said no to every output, home
# theater on one of them notwithstanding (issue #150, a report): active_format
# may mean nothing there.
$report.remote_session = [bool]($env:SESSIONNAME -like 'RDP-*')

$active = @{}
$home_theater = '{a289735d-fa3e-4e35-9d7d-b6f896acb2e7}'
try {
    $said = powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'spatial-format.ps1') -All | ConvertFrom-Json
    $report.os_build = $said.os_build
    foreach ($one in $said.endpoints) { $active[$one.id.Split('.')[-1].ToLowerInvariant()] = $one }
} catch { Add-Problem 'spatial formats' $_ }

# Monitors by the container they share with the output on the same connector.
$monitors = @{}
try {
    foreach ($monitor in Get-PnpDevice -Class Monitor -PresentOnly -ErrorAction SilentlyContinue) {
        $container = (Get-PnpDeviceProperty -InstanceId $monitor.InstanceId -KeyName DEVPKEY_Device_ContainerId).Data
        if ($container) { $monitors[([guid]$container).ToString('B')] = $true }
    }
} catch { Add-Problem 'monitors' $_ }

try {
    $states = @{ 1 = 'active'; 2 = 'disabled'; 4 = 'not present'; 8 = 'unplugged' }
    foreach ($key in Get-ChildItem -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render') {
        $id = $key.PSChildName.ToLowerInvariant()
        $state = $states[[int]($key.GetValue('DeviceState') -band 0xf)]
        # Outputs that are gone matter only if Dolby Access spoke of them.
        if ($state -ne 'active' -and -not $answers[$id]) { continue }
        $props = Get-ItemProperty -LiteralPath (Join-Path $key.PSPath 'Properties')
        $one = [ordered]@{
            id = $id
            name = "$($props.'{a45c254e-df1c-4efd-8020-67d146a850e0},2') ($($props.'{b3f8fa53-0004-438e-9003-51a46e139bfc},6'))"
            state = $state
            state_value = '0x{0:x}' -f $key.GetValue('DeviceState')
            active_format = $active[$id].active
            device_format = $active[$id].device_format
            enumerator = $props.'{a45c254e-df1c-4efd-8020-67d146a850e0},24'
            form_factor = $props.'{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},0'
            device = $null; hardware_ids = @(); service = $null
            monitor = $null
            home_theater_listed = $null
            answers = $answers[$id]
        }
        # {1}.ROOT\MEDIA\0000, or {2}.\\?\root#media#0000#{class}\pin: the
        # device the output belongs to.
        $path = "$($props.'{b3f8fa53-0004-438e-9003-51a46e139bfc},2')" -replace '^\{\d+\}\.', ''
        if ($path -match '^\\\\\?\\([^#]+)#([^#]+)#([^#]+)#') { $path = $Matches[1..3] -join '\' }
        if ($path) {
            $parts = $path.Split('\')
            $one.device = ($parts | Select-Object -First 2) -join '\'
            try {
                $node = Get-Item -LiteralPath "HKLM:\SYSTEM\CurrentControlSet\Enum\$path"
                $one.hardware_ids = @($node.GetValue('HardwareID'))
                $one.service = $node.GetValue('Service')
            } catch { Add-Problem "device of $id" $_ }
        }
        $container = $props.'{8c7ed206-3f8a-4827-b3ab-ae9e1faefc6c},2'
        # A PROPVARIANT: eight bytes of header, then the GUID.
        if ($container -is [byte[]] -and $container.Length -ge 24) { $container = [guid]::new([byte[]]$container[8..23]) }
        if ($container -as [guid]) { $one.monitor = [bool]$monitors[([guid]$container).ToString('B')] }
        foreach ($name in $props.PSObject.Properties.Name -like '{a45429a4-aa63-4480-b7f8-3f2552daee93},*') {
            $bytes = $props.$name
            if ($bytes -isnot [byte[]] -or $bytes.Length -lt 24) { continue }
            for ($at = 0; $at + 16 -le $bytes.Length; $at += 4) {
                if ([guid]::new([byte[]]$bytes[$at..($at + 15)]).ToString('B') -eq $home_theater) { $one.home_theater_listed = $true; break }
            }
        }
        $report.outputs += $one
    }
} catch { Add-Problem 'outputs' $_ }
# Of an output that Windows no longer lists (its driver is gone, or the logs
# are from elsewhere), the answers are all there is.
$shown = @($report.outputs | ForEach-Object { $_.id })
$report.outputs += @($answers.Keys | Where-Object { $_ -notin $shown } | Sort-Object | ForEach-Object { [ordered]@{ id = $_; state = 'unknown'; answers = $answers[$_] } })
$json = ConvertTo-Json -InputObject $report -Depth 6
if ($Out) {
    $file = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)
    [IO.File]::WriteAllText($file, $json, (New-Object Text.UTF8Encoding($false)))
    "wrote $(@($report.outputs).Count) outputs to $file"
} else { $json }
