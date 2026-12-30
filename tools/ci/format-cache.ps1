# Prints, as one JSON object, which formats Windows cached as supported for our
# render endpoints, when it built them and whenever it tried another one since:
# a MAT entry comes from trying MAT, taken or not (mat-probe.yml, builds 26100
# and 26200, 2026-12-29). The list is under the endpoint property
# {a2a3fff4-353f-407c-9d86-1f9dc7d5a606},2 (one signal processing mode, then
# entries of five period values and a WAVEFORMATEXTENSIBLE, as long as its cbSize says)
# and the size of the compact table {74e4357a-7959-47a4-a8b2-feb2ffd48427},2.
# Neither property is documented; the layout was read off the values.
#
# Why: on a Windows 11 PC (build 26300) where another virtual endpoint takes
# "Dolby Atmos for home theater", that endpoint's list holds an entry
# "8 channels, 192000 Hz, 16 bit, mask 0x63f, IEC 61937 Dolby MAT 2.1", and
# ours held PCM and float entries only (test report of v0.31.7, 2026-12-13).
# `mat` in the output says whether such an entry is there now.
#
# Read only, no admin needed. Never fails: what cannot be read is reported in
# `error`.
#
#   ./tools/ci/format-cache.ps1
param(
    # Another render endpoint's MMDevice id instead of ours.
    [string] $MmDeviceId = ''
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)

$ListKey = '{a2a3fff4-353f-407c-9d86-1f9dc7d5a606},2'
$TableKey = '{74e4357a-7959-47a4-a8b2-feb2ffd48427},2'
# Subformat Data1 of the IEC 61937 family ({xxxxxxxx-0cea-0010-8000-00aa00389b71}).
$Mat = @{ 0x010c = 'mat20'; 0x030c = 'mat21'; 0x070c = 'mat21-profile4' }
$Named = @{ 0x0001 = 'pcm'; 0x0003 = 'float'; 0x0092 = 'ac3'; 0x0008 = 'dts' }
$Iec = @{ 0x000a = 'eac3'; 0x010a = 'eac3-joc'; 0x000b = 'dts-hd'; 0x010b = 'dtsx-e1'; 0x030b = 'dtsx-e2'; 0x000c = 'truehd' }

function Read-Entries([byte[]] $bytes) {
    # PROPVARIANT header (8 bytes), two DWORDs, the mode GUID, the count.
    $entries = @()
    if ($bytes.Length -lt 36) { return , $entries }
    $count = [BitConverter]::ToUInt32($bytes, 32)
    $next = 36
    for ($i = 0; $i -lt $count; $i++) {
        $at = $next + 20
        if ($at + 18 -gt $bytes.Length) { throw "the list says $count entries and ends after $i" }
        # 22 for PCM; an IEC 61937 format has twelve bytes more.
        $extra = [BitConverter]::ToUInt16($bytes, $at + 16)
        $next = $at + 18 + $extra
        if ($next -gt $bytes.Length) { throw "the list ends inside entry $($i + 1) of $count" }
        $tag = [BitConverter]::ToUInt16($bytes, $at)
        if ($tag -ne 0xfffe -or $extra -lt 22) {
            # A plain WAVEFORMATEX names its format by the tag alone.
            $entries += [ordered]@{
                format = 'tag-{0:x4}' -f $tag
                channels = [BitConverter]::ToUInt16($bytes, $at + 2)
                rate = [BitConverter]::ToUInt32($bytes, $at + 4)
                bits = [BitConverter]::ToUInt16($bytes, $at + 14)
                valid_bits = $null
                mask = $null
            }
            continue
        }
        $sub = [guid]::new([byte[]]$bytes[($at + 24)..($at + 39)]).ToString()
        $data1 = [BitConverter]::ToUInt32($bytes, $at + 24)
        $name = if ($sub -like '*-0cea-0010-8000-00aa00389b71' -and $data1 -le 0xffff) {
            if ($Mat.ContainsKey([int]$data1)) { $Mat[[int]$data1] } elseif ($Iec.ContainsKey([int]$data1)) { $Iec[[int]$data1] } else { 'iec61937-{0:x4}' -f $data1 }
        } elseif ($sub -like '*-0000-0010-8000-00aa00389b71' -and $data1 -le 0xffff) {
            if ($Named.ContainsKey([int]$data1)) { $Named[[int]$data1] } else { 'wave-{0:x4}' -f $data1 }
        } else { $sub }
        $entries += [ordered]@{
            format = $name
            channels = [BitConverter]::ToUInt16($bytes, $at + 2)
            rate = [BitConverter]::ToUInt32($bytes, $at + 4)
            bits = [BitConverter]::ToUInt16($bytes, $at + 14)
            valid_bits = [BitConverter]::ToUInt16($bytes, $at + 18)
            mask = '0x{0:x}' -f [BitConverter]::ToUInt32($bytes, $at + 20)
        }
    }
    , $entries
}

$result = [ordered]@{ endpoints = @(); error = $null }
try {
    $targets = @()
    if ($MmDeviceId) {
        $targets += [ordered]@{ endpoint = $null; id = $MmDeviceId }
    } else {
        . (Join-Path $PSScriptRoot 'endpoints.ps1')
        foreach ($ours in @(Get-SpatialEndpoints) | Sort-Object endpoint) { $targets += [ordered]@{ endpoint = $ours.endpoint; id = $ours.id } }
    }
    foreach ($target in $targets) {
        $guid = ($target.id -split '\.')[-1]
        $key = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render\$guid\Properties"
        $one = [ordered]@{ endpoint = $target.endpoint; mmdevice_id = $target.id; entries = 0; by_format = [ordered]@{}; mat = @(); other = @(); compact_table_bytes = $null; error = $null }
        try {
            $properties = Get-ItemProperty -LiteralPath $key
            $list = $properties.$ListKey
            $table = $properties.$TableKey
            if ($table -is [byte[]]) { $one.compact_table_bytes = $table.Length - 8 }
            if ($list -is [byte[]]) {
                $entries = Read-Entries $list
                $one.entries = $entries.Count
                foreach ($entry in $entries) {
                    $one.by_format[$entry.format] = 1 + [int]$one.by_format[$entry.format]
                    if ($entry.format -like 'mat*') { $one.mat += $entry }
                    elseif ($entry.format -notin 'pcm', 'float') { $one.other += $entry }
                }
            } else { $one.error = "$ListKey is not there" }
        } catch { $one.error = $_.Exception.Message }
        $result.endpoints += $one
    }
} catch { $result.error = $_.Exception.Message }
$result | ConvertTo-Json -Depth 6 -Compress
