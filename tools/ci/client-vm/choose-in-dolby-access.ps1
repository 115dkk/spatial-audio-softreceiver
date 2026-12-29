# Opens Dolby Access and chooses home theater for our endpoint there: the app
# owns the format, and Microsoft's documentation lets only the owner choose it
# (SpatialAudioDeviceConfiguration.SetDefaultSpatialAudioFormatAsync). Prints
# one JSON object; each page the app shows goes next to the recording as text.
param([Parameter(Mandatory)] [string] $OutDir)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'ui.ps1')
$answer = [ordered]@{ pressed = @(); error = $null }
try {
    $package = Get-AppxPackage *DolbyAccess* | Select-Object -First 1
    if (-not $package) { throw 'Dolby Access is not installed' }
    $id = @((Get-AppxPackageManifest $package).Package.Applications.Application)[0].Id
    Start-Process explorer.exe "shell:AppsFolder\$($package.PackageFamilyName)!$id"
    $window = Wait-Window 'Dolby'
    Start-Sleep -Seconds 12
    # From page to page, as long as one of these is offered. Terms to accept,
    # sign-ins and purchases are a person's to decide and stay untouched.
    for ($page = 1; $page -le 6; $page++) {
        Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir "dolby-access-$page.txt")
        Save-Picture "dolby-access-$page"
        $next = $null
        foreach ($wanted in '^(continue|skip|not now|get started|next|ok|got it)$', 'home theater', 'set ?up|activate|enable|turn on') {
            $next = Find-Ui $window $wanted 'Button|ListItem|TabItem|Hyperlink|ToggleSwitch|RadioButton|CheckBox' |
                Where-Object { $_.Current.IsEnabled -and $_.Current.Name -notmatch 'accept|agree|sign in|buy|purchase|trial|store' -and $_.Current.Name -notin $answer.pressed } | Select-Object -First 1
            if ($next) { break }
        }
        if (-not $next) { break }
        $name = $next.Current.Name
        $null = Use-Ui $next
        $answer.pressed += $name
        Start-Sleep -Seconds 6
    }
} catch { $answer.error = $_.Exception.Message }
ConvertTo-Json -InputObject $answer -Compress
