# Windows PowerShell 5.1: what DisplayMonitor, the API Dolby Access uses, says
# about each monitor.
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Devices.Display.DisplayMonitor, Windows.Devices.Display, ContentType = WindowsRuntime]
$null = [Windows.Devices.Enumeration.DeviceInformation, Windows.Devices.Enumeration, ContentType = WindowsRuntime]
$asTask = ([WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
function Await($operation, $type) { $task = $asTask.MakeGenericMethod($type).Invoke($null, @($operation)); $null = $task.Wait(20000); $task.Result }
$found = Await ([Windows.Devices.Enumeration.DeviceInformation]::FindAllAsync([Windows.Devices.Display.DisplayMonitor]::GetDeviceSelector())) ([Windows.Devices.Enumeration.DeviceInformationCollection])
foreach ($one in $found) {
    $monitor = Await ([Windows.Devices.Display.DisplayMonitor]::FromInterfaceIdAsync($one.Id)) ([Windows.Devices.Display.DisplayMonitor])
    $edid = $monitor.GetDescriptor([Windows.Devices.Display.DisplayMonitorDescriptorKind]::Edid)
    "DisplayMonitor '$($monitor.DisplayName)' $($monitor.ConnectionKind) $($monitor.PhysicalConnector) $($monitor.UsageKind) edid $($edid.Length) bytes: $([BitConverter]::ToString($edid).Replace('-', ''))"
}
