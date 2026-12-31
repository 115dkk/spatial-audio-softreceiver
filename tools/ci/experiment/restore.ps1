# Which call brings each endpoint back to exactly what it had (never merged).
$ErrorActionPreference = 'Continue'
$ci = Split-Path $PSScriptRoot
function Call([int] $endpoint, [hashtable] $with) { & (Join-Path $ci 'device-format.ps1') -Endpoint $endpoint @with | ConvertFrom-Json }
function Show($format) { if ($format) { "$($format.subformat.Substring(1, 8)) $($format.channels)ch $($format.rate) $($format.bits)/$($format.valid_bits)bit $($format.mask)" } else { 'none' } }
"build $([Environment]::OSVersion.Version)"
foreach ($endpoint in 0, 1, 2) {
    $first = (Call $endpoint @{}).before
    "=== $endpoint at first: device $(Show $first.device_format), mix $(Show $first.mix_format), default $(Show $first.shared_default)"
    foreach ($try in 'default0', 'default1', 'default2') {
        $made = Call $endpoint @{ Set = 'mat21-profile4'; Plain = $true }
        Start-Sleep -Seconds 2
        $silent = (Call $endpoint @{}).before
        $done = Call $endpoint @{ Set = $try }
        Start-Sleep -Seconds 3
        $after = (Call $endpoint @{}).before
        $same = (Show $after.device_format) -eq (Show $first.device_format) -and (Show $after.mix_format) -eq (Show $first.mix_format)
        "--- $endpoint ${try}: set $($made.set.hresult), silent $(Show $silent.device_format) mix $(Show $silent.mix_format); $($done.set.hresult), after $(Show $after.device_format) mix $(Show $after.mix_format); as at first: $same"
    }
}
