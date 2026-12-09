param(
    [Parameter(Mandatory=$true)][string]$Folder,
    [Parameter(Mandatory=$true)][string]$Version
)
$ErrorActionPreference = 'Stop'
# Check that first-party binaries match the unsigned direct-download label.
$config = Get-Content -LiteralPath (Join-Path $Folder 'update-config.json') -Raw | ConvertFrom-Json
if ($config.application_id -ne 'com.tlolabs.encap' -or $config.repository -ne 'tlolabs/encap' -or $config.version -ne $Version -or $config.channel -ne 'stable') { throw 'Packaged application/update identity mismatch' }
$actualVersion = [Diagnostics.FileVersionInfo]::GetVersionInfo((Join-Path $Folder 'EnCap.exe')).FileVersion
if ([Version]$actualVersion -ne [Version]($Version + '.0')) { throw 'Native executable and Cargo version disagree' }
$executables = @(Get-ChildItem -LiteralPath $Folder -Recurse -File -Filter '*.exe')
if (!$executables.Count) { throw 'No executables to verify' }
$firstParty = @('EnCap.exe','encap-update.exe','encap-portable-update.exe')
if (Test-Path -LiteralPath (Join-Path $Folder 'EnCAPLinked/build-receipt.json')) {
    # Qt/MSVC loads the supported GNU/gnullvm C ABI DLL; static archives never cross that boundary.
    $firstParty += 'encap_app.dll'
} else { $firstParty += 'encap-engine.exe' } # historical tagged packages only
foreach ($name in $firstParty) {
    $path = Join-Path $Folder $name
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing first-party executable: $name" }
    $signature = Get-AuthenticodeSignature -LiteralPath $path
    if ($signature.Status -ne 'NotSigned') { throw "Expected unsigned first-party binary: $name" }
}
Write-Output 'Unsigned direct-download package identity verified.'
