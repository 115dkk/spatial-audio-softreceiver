# What the installed Windows does in the machine of client-vm.yml: it turns
# test signing on, installs the driver test kit and Dolby Access, and chooses
# "Dolby Atmos for home theater" on our endpoint 0 in each way a person can,
# recording what Windows says meanwhile (format-list-probe.ps1). Everything it
# finds goes to host.py. A step that fails is reported and the next one runs:
# the point is to see how far each way gets.
param([ValidateSet('start', 'work')] [string] $Phase = 'start')
$ErrorActionPreference = 'Stop'
$Url = 'http://10.0.2.2:8080'
$Root = 'C:\ssr'
$Out = (New-Item -ItemType Directory -Force (Join-Path $Root 'out')).FullName
$web = New-Object Net.WebClient
$web.Encoding = [Text.Encoding]::UTF8
$env:SSR_LANG = 'en'
# format-list-probe.ps1 writes to the job's summary when there is one.
$env:GITHUB_STEP_SUMMARY = ''

function Say([string] $text) { $null = $web.UploadString("$Url/log", $text) }
function Send([string] $path, [string] $name = (Split-Path $path -Leaf)) {
    if (Test-Path -LiteralPath $path) { $null = $web.UploadData("$Url/out/$name", 'PUT', [IO.File]::ReadAllBytes($path)) }
}
function Save([string] $name, $value) {
    $path = Join-Path $Out $name
    [IO.File]::WriteAllText($path, $(if ($value -is [string]) { $value } else { ConvertTo-Json -InputObject $value -Depth 8 }), (New-Object Text.UTF8Encoding($false)))
    Send $path
}
function Shot([string] $name) { $null = $web.UploadString("$Url/shot/$name", '') }
$script:Failed = @()
function Step([string] $name, [scriptblock] $work) {
    Say "== $name"
    $clock = [Diagnostics.Stopwatch]::StartNew()
    try {
        $text = (& $work *>&1 | Out-String -Width 400).TrimEnd()
        if ($text) { Say $text }
        Say "-- $name took $([int]$clock.Elapsed.TotalSeconds) s"
    } catch {
        $script:Failed += $name
        Say "!! ${name}: $($_.Exception.Message)`n$($_.ScriptStackTrace)"
    }
}
# Every stored value of our endpoint, so two states can be compared.
function Get-EndpointValues([string] $id) {
    $guid = $id.Substring($id.LastIndexOf('{'))
    $base = "SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render\$guid"
    $values = [ordered]@{}
    $queue = New-Object Collections.Queue
    $queue.Enqueue('')
    while ($queue.Count) {
        $at = $queue.Dequeue()
        $key = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey("$base$at")
        if (-not $key) { continue }
        foreach ($name in $key.GetValueNames() | Sort-Object) {
            $value = $key.GetValue($name, $null, 'DoNotExpandEnvironmentNames')
            $values["$at\$name"] = "$($key.GetValueKind($name)) " + $(if ($value -is [byte[]]) { [BitConverter]::ToString($value).Replace('-', '').ToLowerInvariant() } else { @($value) -join ' | ' })
        }
        foreach ($name in $key.GetSubKeyNames()) { $queue.Enqueue("$at\$name") }
        $key.Close()
    }
    $values
}

if ($Phase -eq 'start') {
    $version = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
    Say "Windows $($version.EditionID) $($version.DisplayVersion), build $($version.CurrentBuild).$($version.UBR)"
    Step 'Test signing, and guest.ps1 again after the restart' {
        # The scripts run in PowerShell 7 on the runners, so they do here.
        $web.DownloadFile("$Url/pwsh.zip", "$Root\pwsh.zip")
        Expand-Archive -LiteralPath "$Root\pwsh.zip" -DestinationPath "$Root\pwsh" -Force
        & bcdedit.exe /set testsigning on
        if ($LASTEXITCODE) { throw "bcdedit exited $LASTEXITCODE" }
        & powercfg.exe /change monitor-timeout-ac 0
        & powercfg.exe /change standby-timeout-ac 0
        $user = "$env:COMPUTERNAME\$env:USERNAME"
        $null = Register-ScheduledTask -TaskName 'ssr-guest' -Force `
            -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $user) `
            -Principal (New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Highest) `
            -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero)) `
            -Action (New-ScheduledTaskAction -Execute "$Root\pwsh\pwsh.exe" -Argument "-NoProfile -ExecutionPolicy Bypass -File $Root\guest.ps1 -Phase work")
    }
    if ($script:Failed) { $null = $web.UploadString("$Url/done", 'failed: test signing'); exit 1 }
    Restart-Computer -Force
    exit 0
}

Unregister-ScheduledTask -TaskName 'ssr-guest' -Confirm:$false
Say 'restarted; the desktop is there'
$kit = Join-Path $Root 'kit'
$ci = Join-Path $Root 'ci'
$tools = Join-Path $Root 'tools'
Step 'Fetch the kit, the tools and the scripts' {
    foreach ($name in 'kit', 'tools', 'ci') {
        $zip = Join-Path $Root "$name.zip"
        $web.DownloadFile("$Url/$name.zip", $zip)
        Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $Root $name) -Force
    }
    $script:kit = (Get-ChildItem $kit -Recurse -Filter install.ps1 | Select-Object -First 1).DirectoryName
    $script:live = (Get-ChildItem $tools -Recurse -Filter ssr-live.exe | Select-Object -First 1).FullName
    "kit $script:kit`nssr-live $script:live, $(& $script:live --version)"
}
Step 'Install the test-signed driver (the kit''s install.ps1)' {
    & powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $script:kit 'install.ps1')
    if ($LASTEXITCODE) { throw "install.ps1 exited $LASTEXITCODE" }
}
. (Join-Path $ci 'endpoints.ps1')
$script:zero = $null
Step 'Our endpoint 0' {
    $script:zero = @(Get-SpatialEndpoints | Where-Object { $_.endpoint -eq 0 })[0]
    $script:zero | ConvertTo-Json -Compress
    foreach ($role in 'console', 'multimedia') { & $script:live host set-default --role $role --id $script:zero.id }
}
function Save-State([string] $label) {
    Save "endpoint0-$label.json" (Get-EndpointValues $script:zero.id)
    $state = & powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'spatial-format.ps1') -All
    Save "spatial-$label.json" ([string]($state -join "`n"))
    $one = @(($state | ConvertFrom-Json).endpoints | Where-Object { $_.ours -eq 0 })[0]
    "${label}: active $($one.active), default $($one.default), device format $($one.device_format | ConvertTo-Json -Compress)"
    "formats Windows cached: $(& (Join-Path $ci 'format-cache.ps1') -MmDeviceId $script:zero.id)"
}
Step 'The endpoint as installed' { Save-State 'installed'; Shot 'desktop' }

Step 'Install Dolby Access (winget, msstore source)' {
    for ($try = 0; $try -lt 12 -and -not (Get-Command winget -ErrorAction SilentlyContinue); $try++) {
        Add-AppxPackage -RegisterByFamilyName -MainPackage Microsoft.DesktopAppInstaller_8wekyb3d8bbwe -ErrorAction SilentlyContinue
        Start-Sleep -Seconds 10
    }
    "winget $(& winget --version)"
    $install = { & winget install --id 9N0866FS04W8 --source msstore --accept-source-agreements --accept-package-agreements --silent --disable-interactivity | Where-Object { $_ -match '\w' } | Select-Object -Last 6 }
    & $install
    if ($LASTEXITCODE) {
        "winget exited $LASTEXITCODE; renewing it"
        $null = Install-PackageProvider NuGet -Force -Scope CurrentUser
        Install-Module Microsoft.WinGet.Client -Force -Scope CurrentUser
        Repair-WinGetPackageManager -Latest -Force
        & $install
        if ($LASTEXITCODE) { throw "winget exited $LASTEXITCODE" }
    }
    Get-AppxPackage *Dolby* | Format-Table Name, Version, Status -AutoSize
}

# Windows asks Dolby Access for the licence when somebody asks for the format,
# and the answer comes later (test-signed-pc.md, 3).
Step 'The endpoint with Dolby Access' { Save-State 'dolby'; Start-Sleep -Seconds 45; Save-State 'dolby-later' }

# The three ways, the one people use on this build first. Each starts from the
# device format Windows gives by itself (format-list-probe.ps1 resets it).
$ways = [ordered]@{
    'settings' = @{ Format = 'script'; Choose = Join-Path $ci 'choose-in-settings.ps1' }
    'api' = @{ Format = 'api' }
    'dolby-access' = @{ Format = 'script'; Choose = Join-Path $ci 'choose-in-dolby-access.ps1' }
}
foreach ($way in $ways.Keys) {
    $arguments = $ways[$way]
    Step "Choose home theater: $way" {
        $folder = Join-Path $Out $way
        try {
            & (Join-Path $ci 'format-list-probe.ps1') -SsrLive $script:live -OutDir $folder @arguments -KeepFormat
        } finally {
            Shot "way-$way"
            Get-ChildItem $folder -Include *.json, *.txt -Recurse | ForEach-Object { Send $_.FullName "$way-$($_.Name)" }
            Save-State $way
            & (Join-Path $ci 'device-format.ps1') -Endpoint 0 -Reset
        }
    }
}

Step 'What Dolby Access logged' {
    $folder = @(Get-ChildItem "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*" -Directory)[0]
    foreach ($log in Get-ChildItem $folder.FullName -Recurse -Filter *.log) {
        # Long strings go, in case one is a token.
        $lines = @(Get-Content -LiteralPath $log.FullName -Encoding UTF8 | ForEach-Object { $_ -replace '[A-Za-z0-9+/=_-]{48,}', '(long text)' })
        Save "dolby-$($log.Name)" ($lines -join "`n")
        "$($log.FullName.Substring($folder.FullName.Length)): $($lines.Count) lines"
    }
}
$verdict = if ($script:Failed) { "failed: $($script:Failed -join '; ')" } else { 'ok' }
$null = $web.UploadString("$Url/done", $verdict)
