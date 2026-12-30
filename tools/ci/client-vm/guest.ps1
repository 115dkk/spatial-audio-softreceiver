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

# The host closes each connection, and a request that meets the close fails.
# Now and then QEMU's network turns one away as well; a run that had done
# everything was lost to that when it said so. Tries for about a minute.
function Ask([scriptblock] $request) {
    for ($try = 1; ; $try++) {
        try { return & $request } catch { if ($try -ge 16) { throw }; Start-Sleep -Milliseconds ([Math]::Min(5000, 300 * $try * $try)) }
    }
}
function Tell([scriptblock] $request) { $null = Ask $request }
function Say([string] $text) { Tell { $web.UploadString("$Url/log", $text) } }
function Send([string] $path, [string] $name = (Split-Path $path -Leaf)) {
    if (Test-Path -LiteralPath $path) { Tell { $web.UploadData("$Url/out/$name", 'PUT', [IO.File]::ReadAllBytes($path)) } }
}
function Save([string] $name, $value) {
    $path = Join-Path $Out $name
    [IO.File]::WriteAllText($path, $(if ($value -is [string]) { $value } else { ConvertTo-Json -InputObject $value -Depth 8 }), (New-Object Text.UTF8Encoding($false)))
    Send $path
}
function Shot([string] $name) { Tell { $web.UploadString("$Url/shot/$name", '') } }
$script:Failed = @()
function Step([string] $name, [scriptblock] $work) {
    Say "== $name"
    $clock = [Diagnostics.Stopwatch]::StartNew()
    # Kept as it comes, so a step that fails still shows what it said before.
    $said = New-Object Collections.Generic.List[object]
    $problem = ''
    try { & $work *>&1 | ForEach-Object { $said.Add($_) } }
    catch {
        $script:Failed += $name
        $problem = "!! ${name}: $($_.Exception.Message)`n$($_.ScriptStackTrace)"
    }
    $text = ($said | Out-String -Width 4000).TrimEnd()
    if ($text) { Say $text }
    if ($problem) { Say $problem }
    Say "-- $name took $([int]$clock.Elapsed.TotalSeconds) s"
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
        Tell { $web.DownloadFile("$Url/pwsh.zip", "$Root\pwsh.zip") }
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
    if ($script:Failed) { Tell { $web.UploadString("$Url/done", 'failed: test signing') }; exit 1 }
    Restart-Computer -Force
    exit 0
}

Unregister-ScheduledTask -TaskName 'ssr-guest' -Confirm:$false
Say 'restarted; the desktop is there'
$kit = Join-Path $Root 'kit'
$ci = Join-Path $Root 'ci'
$tools = Join-Path $Root 'tools'
Step 'Fetch the kit, the tools and the scripts' {
    foreach ($name in 'kit', 'tools', 'ci', 'winget') {
        $zip = Join-Path $Root "$name.zip"
        Tell { $web.DownloadFile("$Url/$name.zip", $zip) }
        Expand-Archive -LiteralPath $zip -DestinationPath (Join-Path $Root $name) -Force
    }
    $script:kit = (Get-ChildItem $kit -Recurse -Filter install.ps1 | Select-Object -First 1).DirectoryName
    $script:live = (Get-ChildItem $tools -Recurse -Filter ssr-live.exe | Select-Object -First 1).FullName
    "kit $script:kit`nssr-live $script:live"
}
# Up to v0.34.0 every program we ship needed VCRUNTIME140.dll, which a new
# Windows does not have; no runner showed it, because they all have Visual
# Studio. This machine is where it shows.
Step 'Our tools start on a new Windows' {
    "VCRUNTIME140.dll in System32: $(Test-Path "$env:SystemRoot\System32\vcruntime140.dll")"
    $version = & $script:live --version
    $script:runtimeMissing = $LASTEXITCODE -ne 0
    if ($script:runtimeMissing) { throw ('ssr-live ended with 0x{0:X8}' -f $LASTEXITCODE) }
    $version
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

# The winget on the ISO (1.6) knows only the Store's old certificate and stops
# with 0x8A15005E, so it is brought up to date first.
Step 'winget' {
    "as installed: $(& winget --version)"
    # In Windows PowerShell, whose own Appx module it is.
    & powershell.exe -NoProfile -NonInteractive -Command {
        param($folder)
        $ErrorActionPreference = 'Stop'
        $needs = @(Get-ChildItem (Join-Path $folder 'x64') -File | ForEach-Object FullName)
        Add-AppxPackage -Path (Get-ChildItem $folder -Filter *.msixbundle).FullName -DependencyPath $needs -ForceApplicationShutdown
    } -args (Join-Path $Root 'winget')
    if ($LASTEXITCODE) { throw "Add-AppxPackage failed ($LASTEXITCODE)" }
    $env:PATH += ";$env:LOCALAPPDATA\Microsoft\WindowsApps"
    "now: $(& winget --version)"
}
function Install-Package([string] $id, [string] $source) {
    for ($try = 1; $try -le 3; $try++) {
        & winget install --id $id --source $source --accept-source-agreements --accept-package-agreements --silent --disable-interactivity |
            Where-Object { $_ -match '\w' } | Select-Object -Last 8
        if ($LASTEXITCODE -eq 0) { return }
        '{0}: winget exited 0x{1:X8}' -f $id, $LASTEXITCODE
        Start-Sleep -Seconds 20
    }
    throw "$id was not installed"
}
# So that the rest can be looked at with a release that has the fault.
if ($script:runtimeMissing) {
    Step 'Install the Visual C++ runtime that ssr-live misses' { Install-Package 'Microsoft.VCRedist.2015+.x64' 'winget' }
}
Step 'Endpoint 0 is the default output' {
    foreach ($role in 'console', 'multimedia') { & $script:live host set-default --role $role --id $script:zero.id }
    if ($LASTEXITCODE) { throw ('ssr-live ended with 0x{0:X8}' -f $LASTEXITCODE) }
}
Step 'Install Dolby Access (winget, msstore source)' {
    Install-Package '9N0866FS04W8' 'msstore'
    Get-AppxPackage *Dolby* | Format-Table Name, Version, Status -AutoSize
}

# `early` asks before Dolby Access has answered; `person` does what a person
# does, later and by hand. They cannot share a machine: home theater stays on
# once it is, and the app then has nothing left to set up or refuse.
$mode = (Ask { $web.DownloadString("$Url/mode.txt") }).Trim()
Say "mode: $mode"

# Until Dolby Access has answered for an output, Windows lets home theater
# through, and it stays on afterwards (nine of nine on Server 2025,
# 2026-12-29). Reading the formats already makes Windows ask, so this comes
# before anything else does. It is for looking: whether MAT reaches the driver
# on this build at all, and whether this encoder packs it as ADR 0049 says. It
# is no way to turn home theater on.
if ($mode -eq 'early') { Step 'Home theater before Dolby Access has answered' {
    $said = & powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'spatial-format.ps1') -Endpoint 0 -Set DolbyAtmosForHomeTheater
    $said
    $script:early = ($said | ConvertFrom-Json).active -eq 'DolbyAtmosForHomeTheater'
    Save-State 'early'
} }
if ($script:early) {
    Step 'What reaches the driver then' {
        $folder = Join-Path $Out 'early'
        & (Join-Path $ci 'format-list-probe.ps1') -SsrLive $script:live -OutDir $folder -Format api -KeepFormat
        Get-ChildItem $folder -Filter *.json | ForEach-Object { Send $_.FullName "early-$($_.Name)" }
    }
    # The recording stays here: it is the encoder's output (test-signed-pc.md).
    Step 'mat-probe, then mat-analyze' {
        $folder = (New-Item -ItemType Directory -Force (Join-Path $Out 'mat')).FullName
        & $script:live mat-probe --endpoint 0 --seconds 80 --out "$folder\ep0.ssrdump" --truth "$folder\ep0.truth.json" 2>&1 | Select-Object -Last 4
        & ($script:live -replace 'ssr-live', 'ssr-replay') mat-analyze "$folder\ep0.ssrdump" "$folder\ep0.truth.json" 2>&1 | Select-Object -First 75
    }
    Step 'Back to the format Windows gives by itself' {
        & (Join-Path $ci 'device-format.ps1') -Endpoint 0 -Reset
        Start-Sleep -Seconds 3
        Save-State 'reset'
    }
}

# Windows asks Dolby Access for the licence when somebody asks for the format,
# and the answer comes later (test-signed-pc.md, 3).
Step 'The endpoint with Dolby Access' { Save-State 'dolby'; Start-Sleep -Seconds 45; Save-State 'dolby-later' }

# The ways a person has: the app that owns the format, the control panel the
# app sends them to, and the list in Settings; then the public API.
$ways = [ordered]@{
    'dolby-access' = @{ Format = 'script'; Choose = Join-Path $ci 'choose-in-dolby-access.ps1' }
    'control-panel' = @{ Format = 'script'; Choose = Join-Path $ci 'choose-in-control-panel.ps1' }
    'settings' = @{ Format = 'script'; Choose = Join-Path $ci 'choose-in-settings.ps1' }
    'api' = @{ Format = 'api' }
}
if ($mode -eq 'early') { $ways.Clear() }
foreach ($way in @($ways.Keys)) {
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

Step 'What Dolby Access answered about each output' {
    $answers = powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File (Join-Path $ci 'dolby-answers.ps1')
    Save 'dolby-answers.json' ($answers -join "`n")
    $answers
}
Step 'What Dolby Access logged' {
    $folder = @(Get-ChildItem "$env:LOCALAPPDATA\Packages\DolbyLaboratories.DolbyAccess_*" -Directory)[0]
    if (-not $folder) { throw 'Dolby Access has no folder for this user' }
    foreach ($log in Get-ChildItem $folder.FullName -Recurse -Filter *.log) {
        # Long strings go, in case one is a token.
        $lines = @(Get-Content -LiteralPath $log.FullName -Encoding UTF8 | ForEach-Object { $_ -replace '[A-Za-z0-9+/=_-]{48,}', '(long text)' })
        Save "dolby-$($log.Name)" ($lines -join "`n")
        "$($log.FullName.Substring($folder.FullName.Length)): $($lines.Count) lines"
    }
}
$verdict = if ($script:Failed) { "failed: $($script:Failed -join '; ')" } else { 'ok' }
Tell { $web.UploadString("$Url/done", $verdict) }
