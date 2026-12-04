# Holds one KS filter of our device open for -Seconds, as a client that does
# not let go when Windows asks to remove the device. PortCls refuses a removal
# while a filter of the device is open, so for as long as this runs
# CM_Disable_DevNode answers CR_REMOVE_VETOED and a driver update asks for a
# reboot: what the Windows audio services cause by themselves for about a
# second after the device starts (ADR 0032, 2026-12-04). The driver job uses it
# to see that ssr-setup asks again. CI only.
#
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/ci/hold-filter.ps1 -Seconds 6 -Ready <file>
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

Add-Type -Namespace SsrHold -Name Native -MemberDefinition @'
[DllImport("cfgmgr32.dll", CharSet = CharSet.Unicode)]
public static extern uint CM_Get_Device_Interface_List_SizeW(out uint length, ref Guid category, string deviceId, uint flags);
[DllImport("cfgmgr32.dll", CharSet = CharSet.Unicode)]
public static extern uint CM_Get_Device_Interface_ListW(ref Guid category, string deviceId, char[] buffer, uint length, uint flags);
[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
public static extern Microsoft.Win32.SafeHandles.SafeFileHandle CreateFileW(
    string name, uint access, uint share, IntPtr security, uint disposition, uint flags, IntPtr template);
'@

# The device's audio filters are its device interfaces of KSCATEGORY_AUDIO;
# CM_Get_Device_Interface_List gives the paths of the present ones (flags 0)
# as strings that each end with a NUL.
$category = [Guid]'6994ad04-93ef-11d0-a3cc-00a0c9223196'
[uint32] $length = 0
$status = [SsrHold.Native]::CM_Get_Device_Interface_List_SizeW([ref] $length, [ref] $category, $InstanceId, 0)
if ($status -ne 0) { throw "CM_Get_Device_Interface_List_SizeW($InstanceId): CONFIGRET 0x$('{0:x}' -f $status)" }
$buffer = New-Object char[] ([int] $length)
$status = [SsrHold.Native]::CM_Get_Device_Interface_ListW([ref] $category, $InstanceId, $buffer, $length, 0)
if ($status -ne 0) { throw "CM_Get_Device_Interface_ListW($InstanceId): CONFIGRET 0x$('{0:x}' -f $status)" }
$link = @((New-Object string (,$buffer)).Split([char] 0) | Where-Object { $_ })[0]
if (-not $link) { throw "$InstanceId has no audio filter interface" }
if ($Find) { Write-Host $link; exit 0 }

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
