# Holds one KS filter of our device open for -Seconds, as a client that does
# not let go when Windows asks to remove the device. PortCls refuses a removal
# while a filter of the device is open, so for as long as this runs
# CM_Disable_DevNode answers CR_REMOVE_VETOED and a driver update asks for a
# reboot: what the Windows audio services cause by themselves for about a
# second after the device starts (ADR 0032, 2026-12-04). The driver job uses it
# to see that ssr-setup asks again. CI only.
#
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/ci/hold-filter.ps1 -Seconds 4 -Ready <file>
#
# -Ready is written once the filter is open. -Find prints the filter's path
# and opens nothing.
param(
    [double] $Seconds = 4,
    [string] $Ready = '',
    [switch] $Find,
    # Another device's instance id, to try the lookup where ours is not
    # installed.
    [string] $InstanceId = ''
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'package-identities.ps1')

if (-not $InstanceId) {
    $node = @(Get-PnpDevice -PresentOnly | Where-Object { $_.HardwareID -contains $SpatialPackage.HardwareId })[0]
    if (-not $node) { throw "no present device with hardware id $($SpatialPackage.HardwareId)" }
    $InstanceId = $node.InstanceId
}

# The device's audio filters are device interfaces of KSCATEGORY_AUDIO. The
# class key has one subkey per device, `##?#<device path>#{category}`, and
# under it one per filter, `#<reference string>`; the filter's path is
# `\\?\<device path>#{category}\<reference string>`. The key names hold `?`, a
# wildcard to the registry provider: literal paths.
$category = '{6994ad04-93ef-11d0-a3cc-00a0c9223196}'
$link = $null
foreach ($interface in Get-ChildItem -LiteralPath "HKLM:\SYSTEM\CurrentControlSet\Control\DeviceClasses\$category") {
    if ([string](Get-ItemProperty -LiteralPath $interface.PSPath).DeviceInstance -ine $InstanceId) { continue }
    if (-not $interface.PSChildName.StartsWith('##?#')) { continue }
    $reference = @(Get-ChildItem -LiteralPath $interface.PSPath | Where-Object { $_.PSChildName.Length -gt 1 -and $_.PSChildName.StartsWith('#') })[0]
    if (-not $reference) { continue }
    $link = '\\?\' + $interface.PSChildName.Substring(4) + '\' + $reference.PSChildName.Substring(1)
    break
}
if (-not $link) { throw "$InstanceId has no audio filter interface" }
if ($Find) { Write-Host $link; exit 0 }

Add-Type -Namespace SsrHold -Name Native -MemberDefinition @'
[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
public static extern Microsoft.Win32.SafeHandles.SafeFileHandle CreateFileW(
    string name, uint access, uint share, IntPtr security, uint disposition, uint flags, IntPtr template);
'@
# GENERIC_READ | GENERIC_WRITE, shared, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL |
# FILE_FLAG_OVERLAPPED: how KS clients open a filter.
$handle = [SsrHold.Native]::CreateFileW($link, [uint32]3221225472, 3, [IntPtr]::Zero, 3, [uint32]1073741952, [IntPtr]::Zero)
if ($handle.IsInvalid) {
    throw "CreateFileW($link) failed: Win32 error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())"
}
try {
    Write-Host "holding $link for $Seconds s"
    if ($Ready) { Set-Content -Encoding ASCII -LiteralPath $Ready -Value $link }
    Start-Sleep -Milliseconds ([int]($Seconds * 1000))
} finally {
    $handle.Dispose()
}
Write-Host 'released'
exit 0
