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
$nuget = Get-NuGetExe (Join-Path $env:RUNNER_TEMP 'tools')
& $nuget restore (Join-Path $work 'packages.config') -PackagesDirectory (Join-Path $work 'packages') -NonInteractive | Select-Object -Last 3
if ($LASTEXITCODE) { throw 'nuget restore failed' }
$msbuild = Join-Path (Get-VsInstallPath @('Microsoft.Component.MSBuild')) 'MSBuild/Current/Bin/MSBuild.exe'
& $msbuild (Join-Path $sample 'IddSampleDriver.vcxproj') /m /p:Configuration=Release /p:Platform=x64 /p:SignMode=Off /p:EnableInf2Cat=false `
    /p:SkipPackageVerification=true /p:ApiValidator_Enable=false /p:RunCodeAnalysis=false "/p:SolutionDir=$work\video\IndirectDisplay\" /verbosity:minimal
if ($LASTEXITCODE) { throw "MSBuild failed ($LASTEXITCODE)" }
$null = New-Item -ItemType Directory -Force $OutDir
foreach ($name in 'IddSampleDriver.dll', 'IddSampleDriver.inf') {
    $found = Get-ChildItem $work -Recurse -Filter $name | Where-Object FullName -Match '\\Release\\' | Sort-Object LastWriteTime | Select-Object -Last 1
    if (-not $found) { throw "no $name was built" }
    Write-Host $found.FullName
    Copy-Item $found.FullName $OutDir
}
Get-Content (Join-Path $OutDir 'IddSampleDriver.inf') | Select-String 'DriverVer|UmdfLibraryVersion|Standard' | Write-Host
$bin = Get-ChildItem (Join-Path $work 'packages'), 'C:\Program Files (x86)\Windows Kits\10\bin' -Recurse -Include signtool.exe, Inf2Cat.exe -ErrorAction SilentlyContinue
$signtool = ($bin | Where-Object { $_.Name -eq 'signtool.exe' -and $_.FullName -match '\\x64\\' } | Select-Object -First 1).FullName
$inf2cat = ($bin | Where-Object Name -EQ 'Inf2Cat.exe' | Select-Object -First 1).FullName
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=experiment virtual monitor' -CertStoreLocation Cert:\LocalMachine\My
Export-Certificate -Cert $cert -FilePath (Join-Path $OutDir 'experiment.cer') -Type CERT | Out-Null
$sign = 'sign', '/fd', 'sha256', '/sm', '/s', 'My', '/sha1', $cert.Thumbprint
& $signtool @sign (Join-Path $OutDir 'IddSampleDriver.dll'); if ($LASTEXITCODE) { throw 'signing the dll failed' }
& $inf2cat "/driver:$((Resolve-Path $OutDir).Path)" '/os:10_VB_X64,ServerFE_X64' /uselocaltime; if ($LASTEXITCODE) { throw 'inf2cat failed' }
& $signtool @sign (Join-Path $OutDir 'IddSampleDriver.cat'); if ($LASTEXITCODE) { throw 'signing the catalog failed' }
Get-ChildItem $OutDir | Format-Table Name, Length | Out-String | Write-Host
