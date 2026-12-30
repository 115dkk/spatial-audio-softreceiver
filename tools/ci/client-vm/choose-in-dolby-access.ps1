# Opens Dolby Access and chooses home theater for the default output there: the
# app owns the format, and Microsoft's documentation lets only the owner choose
# it (SpatialAudioDeviceConfiguration.SetDefaultSpatialAudioFormatAsync). What
# the app says when it will not is the reason we are after (issue #150).
# Prints one JSON object; each page goes next to the recording as text.
param([Parameter(Mandatory)] [string] $OutDir)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'ui.ps1')
$answer = [ordered]@{ pressed = @(); error = $null }
$script:page = 0
function Save-Page($window) {
    $script:page++
    Get-UiTree $window | Set-Content -Encoding UTF8 (Join-Path $OutDir "page-$script:page.txt")
    Save-Picture "dolby-access-$script:page"
}
# By the name a person reads. Looking at the ids too once pressed the
# headphones' tile, whose id begins with "Icon_enable".
function Press-Name($window, [string] $name, [int] $seconds = 10) {
    $limit = (Get-Date).AddSeconds($seconds)
    do {
        $found = Find-Ui $window '.' 'Button|ListItem|TabItem' | Where-Object { $_.Current.Name -match $name -and $_.Current.IsEnabled } | Select-Object -First 1
        if ($found) {
            $said = $found.Current.Name
            $null = Use-Ui $found
            $script:answer.pressed += $said
            Start-Sleep -Seconds 4
            return $true
        }
        Start-Sleep -Milliseconds 500
    } while ((Get-Date) -lt $limit)
    $false
}
try {
    Get-Process SystemSettings -ErrorAction SilentlyContinue | Stop-Process -Force
    $package = Get-AppxPackage *DolbyAccess* | Select-Object -First 1
    if (-not $package) { throw 'Dolby Access is not installed' }
    $id = @((Get-AppxPackageManifest $package).Package.Applications.Application)[0].Id
    Start-Process explorer.exe "shell:AppsFolder\$($package.PackageFamilyName)!$id"
    $window = Wait-Window 'Dolby'
    Start-Sleep -Seconds 8
    # It offers a sign-in to the Store; home theater needs none. Signing in,
    # buying and accepting terms are a person's to decide and stay untouched.
    $null = Press-Name $window '^(Ignore|Close)$' 5
    Save-Page $window
    foreach ($name in '^PRODUCTS$', 'Dolby Atmos for Home Theater', '^Set ?up$') {
        if (-not (Press-Name $window $name)) { Save-Page $window; throw "nothing to press is named $name" }
        $null = Press-Name $window '^Ignore$' 1
        Save-Page $window
    }
    # What it says next, and as far as it goes by itself.
    for ($step = 0; $step -lt 4; $step++) {
        Start-Sleep -Seconds 3
        Save-Page $window
        if (-not (Press-Name $window '^(Next|Continue|Done|Finish|OK|Got it|Try again|Retry|Enable|Turn on)$' 2)) { break }
    }
} catch { $answer.error = $_.Exception.Message }
ConvertTo-Json -InputObject $answer -Compress
