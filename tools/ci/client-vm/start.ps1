# The first thing that runs in the installed Windows (autounattend.xml): it
# fetches guest.ps1 from the host and starts it as administrator. It is on the
# configuration CD, so what runs afterwards needs no new CD.
$ErrorActionPreference = 'Stop'
$url = 'http://10.0.2.2:8080'
$root = 'C:\ssr'
New-Item -ItemType Directory -Force $root | Out-Null
Start-Transcript -Path (Join-Path $root 'start.log') -Append | Out-Null
$web = New-Object Net.WebClient
for ($try = 1; ; $try++) {
    try { $web.DownloadFile("$url/guest.ps1", (Join-Path $root 'guest.ps1')); break }
    catch { if ($try -ge 60) { throw }; Start-Sleep -Seconds 5 }
}
Start-Process powershell.exe -Verb RunAs -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $root 'guest.ps1')
