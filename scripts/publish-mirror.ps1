<#
.SYNOPSIS
Validates ICEBR release assets and checksums.

.DESCRIPTION
The legacy VODKA Forgejo publishing workflow has been retired. ICEBR must never push
its branch, tags, or release assets to the upstream VODKA mirror. -CheckAssets remains
available to the Windows packaging tests. Publishing stays disabled until an ICEBR-owned
mirror is configured and reviewed.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Tag,
    [string]$Dist = (Join-Path (Split-Path -Parent $PSScriptRoot) 'dist'),
    [string]$TokenFile = '',
    [string]$Owner = '',
    [string]$Repo = '',
    [switch]$CheckAssets
)
$ErrorActionPreference = 'Stop'

$sums = Join-Path $Dist 'SHA256SUMS.txt'
if (-not (Test-Path -LiteralPath $sums -PathType Leaf)) {
    throw "Missing $sums"
}
$lines = @(Get-Content -LiteralPath $sums)
$assets = @()
foreach ($name in 'icebr-win64.zip', 'ICEBR-Setup.exe', 'icebr-linux-x86_64.tar.gz') {
    $escaped = [regex]::Escape($name)
    $entries = @($lines -cmatch "(^|[ \t])\*?$escaped[ \t]*$")
    if ($entries.Count -eq 0 -and $name -ne 'icebr-win64.zip') { continue }
    if ($entries.Count -ne 1 -or $entries[0] -cnotmatch "^([0-9a-fA-F]{64})[ \t]+\*?$escaped[ \t]*$") {
        throw "Expected one SHA256SUMS.txt entry for $name."
    }
    $expected = $Matches[1]
    $path = Join-Path $Dist $name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing $path" }
    if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $expected) {
        throw "SHA256SUMS.txt does not match $name."
    }
    $assets += $path
}
$assets += $sums
if ($CheckAssets) {
    $assets | ForEach-Object { Split-Path -Leaf $_ }
    return
}

throw 'ICEBR mirror publishing is disabled. The previous script targeted the upstream VODKA mirror; configure and review an ICEBR-owned mirror before enabling publication.'
