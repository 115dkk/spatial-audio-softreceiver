# Which call brings an endpoint back from MAT 2.1 Profile 4 (never merged).
$ErrorActionPreference = 'Continue'
$ci = Split-Path $PSScriptRoot
function Call([hashtable] $with) { & (Join-Path $ci 'device-format.ps1') -Endpoint 0 @with | ConvertFrom-Json }
function Show($format) { if ($format) { "$($format.subformat.Substring(1, 8)) $($format.channels)ch $($format.rate) $($format.bits)bit $($format.mask)" } else { 'none' } }
"build $([Environment]::OSVersion.Version)"
foreach ($try in 'reset', 'default0', 'default1', 'default2', 'reset') {
    $made = Call @{ Set = 'mat21-profile4'; Plain = $true }
    Start-Sleep -Seconds 3
    $silent = Call @{}
    "--- $try"
    "  silent: $($made.set.hresult), now $(Show $silent.before.device_format), mix $(Show $silent.before.mix_format), default $(Show $silent.before.shared_default)"
    $done = if ($try -eq 'reset') { Call @{ Reset = $true } } else { Call @{ Set = $try } }
    "  ${try}: $($done.set.hresult), at once $(Show $done.after.device_format) $($done.error)"
    Start-Sleep -Seconds 4
    $after = Call @{}
    "  after 4 s: $(Show $after.before.device_format), mix $(Show $after.before.mix_format)"
}
