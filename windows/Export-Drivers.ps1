param(
    [string]$Destination = 'D:\slahOS\drivers',
    [string[]]$ExcludeProviders = @('Famatech', 'VeePN', 'TAP-Windows', 'WireGuard', 'OpenVPN', 'Wintun')
)

$ErrorActionPreference = 'Stop'

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this script from an elevated PowerShell (Run as administrator).'
}

$staging = "$Destination-all"
foreach ($folder in $staging, $Destination) {
    if (Test-Path $folder) { Remove-Item $folder -Recurse -Force }
    New-Item -ItemType Directory -Force $folder | Out-Null
}

Write-Host 'Exporting third-party drivers from this PC...'
Export-WindowsDriver -Online -Destination $staging | Out-Null

$excluded = Get-WindowsDriver -Online |
    Where-Object { $provider = $_.ProviderName; $ExcludeProviders | Where-Object { $provider -like "*$_*" } } |
    ForEach-Object { Split-Path (Split-Path $_.OriginalFileName -Parent) -Leaf }

$kept = 0
foreach ($folder in Get-ChildItem $staging -Directory) {
    if ($excluded -contains $folder.Name) {
        Write-Host "  skipped $($folder.Name)" -ForegroundColor DarkGray
        continue
    }
    Move-Item $folder.FullName (Join-Path $Destination $folder.Name)
    $kept++
}
Remove-Item $staging -Recurse -Force

$size = (Get-ChildItem $Destination -Recurse -File | Measure-Object Length -Sum).Sum
Write-Host ("Done: {0} drivers in {1} ({2:N0} MB)" -f $kept, $Destination, ($size / 1MB))
