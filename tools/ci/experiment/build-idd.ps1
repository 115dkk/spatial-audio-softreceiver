# Experiment (not for merging): builds Microsoft's IndirectDisplay sample with
# our monitors in it, and signs it with a certificate made for this run.
param([Parameter(Mandatory)] [string] $OutDir)
$ErrorActionPreference = 'Stop'
$work = Join-Path $env:RUNNER_TEMP 'samples'
git clone -q --depth 1 --filter=blob:none --sparse https://github.com/microsoft/Windows-driver-samples $work
git -C $work sparse-checkout set video/IndirectDisplay
Write-Host "Windows-driver-samples $(git -C $work rev-parse HEAD)"
$sample = Join-Path $work 'video/IndirectDisplay/IddSampleDriver'
python (Join-Path $PSScriptRoot 'idd_patch.py') $sample
if ($LASTEXITCODE) { throw 'the patch failed' }
. (Join-Path $PSScriptRoot '../../vs-tools.ps1')
# The sample's own WDK package (28000) wants a newer Visual Studio. The one our
# driver is built with is already there.
$driver = (Resolve-Path (Join-Path $PSScriptRoot '../../../driver')).Path
$packages = Join-Path $driver 'packages'
$nuget = Get-NuGetExe (Join-Path $env:RUNNER_TEMP 'tools')
& $nuget restore (Join-Path $driver 'packages.config') -PackagesDirectory $packages -NonInteractive | Select-Object -Last 2 | Write-Host
if ($LASTEXITCODE) { throw 'nuget restore failed' }
$version = ([xml](Get-Content -Raw (Join-Path $PSScriptRoot '../../../driver/packages.config'))).packages.package.Where({ $_.id -eq 'Microsoft.Windows.WDK.x64' }).version
$props = Join-Path $work 'Directory.Build.props'
$text = (Get-Content -Raw $props) -replace '10\.0\.28000\.\d+', $version -replace "(['""])packages\\", "`$1$packages\"
Set-Content -LiteralPath $props -Value $text
Write-Host $text
# The NuGet WDK has no stampinf.exe where the targets look for it, so the INF
# is left out of the build and stamped here.
$project = Join-Path $sample 'IddSampleDriver.vcxproj'
# Nor has it the analyser's plug-in (drivers.dll), as in our own project.
$text = (Get-Content -Raw $project) -replace '(?s)<Inf\s+(Include|Exclude)=.*?/>', '' `
    -replace '<EnablePREfast>true</EnablePREfast>', '<EnablePREfast>false</EnablePREfast><TreatWarningAsError>false</TreatWarningAsError>'
Set-Content -LiteralPath $project -Value $text
$msbuild = Join-Path (Get-VsInstallPath @('Microsoft.Component.MSBuild')) 'MSBuild/Current/Bin/MSBuild.exe'
& $msbuild (Join-Path $sample 'IddSampleDriver.vcxproj') /m /p:Configuration=Release /p:Platform=x64 /p:SignMode=Off /p:EnableInf2Cat=false `
    /p:SkipPackageVerification=true /p:ApiValidator_Enable=false /p:RunCodeAnalysis=false "/p:SolutionDir=$work\video\IndirectDisplay\" /verbosity:minimal
if ($LASTEXITCODE) { throw "MSBuild failed ($LASTEXITCODE)" }
$null = New-Item -ItemType Directory -Force $OutDir
$found = Get-ChildItem $work -Recurse -Filter IddSampleDriver.dll | Sort-Object LastWriteTime | Select-Object -Last 1
if (-not $found) { throw 'no driver was built' }
Write-Host $found.FullName
Copy-Item $found.FullName $OutDir
$inf = (Get-Content -Raw (Join-Path $sample 'IddSampleDriver.inf')) -replace '\$ARCH\$', 'amd64' -replace '\$UMDFVERSION\$', '2.25.0' `
    -replace '(?m)^DriverVer=.*$', "DriverVer=$((Get-Date).AddDays(-1).ToString('MM/dd/yyyy', [cultureinfo]::InvariantCulture)),1.0.0.1"
Set-Content -LiteralPath (Join-Path $OutDir 'IddSampleDriver.inf') -Value $inf -Encoding ascii
Get-Content (Join-Path $OutDir 'IddSampleDriver.inf') | Select-String 'DriverVer|UmdfLibraryVersion|Standard' | Write-Host
$bin = Get-ChildItem $packages, 'C:\Program Files (x86)\Windows Kits\10\bin' -Recurse -Include signtool.exe, Inf2Cat.exe -ErrorAction SilentlyContinue
$signtool = ($bin | Where-Object { $_.Name -eq 'signtool.exe' -and $_.FullName -match '\\x64\\' } | Select-Object -First 1).FullName
$inf2cat = ($bin | Where-Object Name -EQ 'Inf2Cat.exe' | Select-Object -First 1).FullName
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=experiment virtual monitor' -CertStoreLocation Cert:\LocalMachine\My
Export-Certificate -Cert $cert -FilePath (Join-Path $OutDir 'experiment.cer') -Type CERT | Out-Null
$sign = 'sign', '/fd', 'sha256', '/sm', '/s', 'My', '/sha1', $cert.Thumbprint
& $signtool @sign (Join-Path $OutDir 'IddSampleDriver.dll'); if ($LASTEXITCODE) { throw 'signing the dll failed' }
& $inf2cat "/driver:$((Resolve-Path $OutDir).Path)" '/os:10_VB_X64,ServerFE_X64' /uselocaltime; if ($LASTEXITCODE) { throw 'inf2cat failed' }
& $signtool @sign (Join-Path $OutDir 'IddSampleDriver.cat'); if ($LASTEXITCODE) { throw 'signing the catalog failed' }
Get-ChildItem $OutDir | Format-Table Name, Length | Out-String | Write-Host
