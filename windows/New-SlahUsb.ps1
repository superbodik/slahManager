param(
    [Parameter(Mandatory = $true)]
    [int]$DiskNumber,
    [string[]]$IsoFiles = @('D:\slahOS\out\slahOS-Gaming.iso', 'D:\slahOS\out\slahOS-Core.iso', 'D:\slahOS\iso\Win11_ru-RU_x64.iso'),
    [string]$VentoyVersion = '1.1.18',
    [string]$Tools = 'D:\slahOS\tools'
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this script from an elevated PowerShell (Run as administrator).'
}

$disk = Get-Disk -Number $DiskNumber
if ($disk.BusType -ne 'USB') { throw "Disk $DiskNumber is $($disk.BusType), not USB. Refusing to touch it." }
if ($disk.IsBoot -or $disk.IsSystem) { throw "Disk $DiskNumber holds the running system. Refusing to touch it." }

$missing = $IsoFiles | Where-Object { -not (Test-Path $_) }
if ($missing) { throw "Missing ISO files: $($missing -join ', ')" }
$needed = ($IsoFiles | ForEach-Object { (Get-Item $_).Length } | Measure-Object -Sum).Sum
if ($disk.Size -lt $needed + 1GB) { throw ("The USB drive is too small: {0:N1} GB for {1:N1} GB of ISO files." -f ($disk.Size / 1GB), ($needed / 1GB)) }

Write-Host ''
Write-Host ("Disk {0}: {1}, {2:N1} GB" -f $disk.Number, $disk.FriendlyName, ($disk.Size / 1GB)) -ForegroundColor Yellow
Write-Host 'EVERYTHING on this USB drive will be erased.' -ForegroundColor Red
$answer = Read-Host "Type the disk number ($DiskNumber) again to continue"
if ($answer -ne "$DiskNumber") { Write-Host 'Cancelled.'; exit 1 }

$ventoyRoot = Join-Path $Tools "ventoy-$VentoyVersion"
$ventoy = Join-Path $ventoyRoot 'Ventoy2Disk.exe'
if (-not (Test-Path $ventoy)) {
    $release = Invoke-RestMethod "https://api.github.com/repos/ventoy/Ventoy/releases/tags/v$VentoyVersion"
    $asset = $release.assets | Where-Object { $_.name -eq "ventoy-$VentoyVersion-windows.zip" }
    if (-not $asset) { throw 'Ventoy Windows package not found in the release.' }
    $zip = Join-Path $Tools $asset.name
    Invoke-WebRequest -UseBasicParsing $asset.browser_download_url -OutFile $zip
    if ($asset.digest) {
        $expected = $asset.digest -replace '^sha256:', ''
        $actual = (Get-FileHash $zip -Algorithm SHA256).Hash
        if ($actual -ne $expected.ToUpperInvariant()) { Remove-Item $zip -Force; throw 'Ventoy download hash mismatch.' }
    }
    Expand-Archive $zip -DestinationPath $Tools -Force
}

Write-Host 'Installing Ventoy (GPT, Secure Boot support)...'
Push-Location $ventoyRoot
try {
    Remove-Item 'cli_done.txt', 'cli_log.txt' -ErrorAction SilentlyContinue
    Start-Process -FilePath $ventoy -ArgumentList 'VTOYCLI', '/I', "/PhyDrive:$DiskNumber", '/GPT' -Wait -WindowStyle Hidden
    if ((Test-Path 'cli_done.txt') -and ((Get-Content 'cli_done.txt' -Raw).Trim() -ne '0')) {
        throw "Ventoy installation failed. See $ventoyRoot\cli_log.txt"
    }
}
finally {
    Pop-Location
}

Start-Sleep -Seconds 5
$volume = Get-Partition -DiskNumber $DiskNumber | Get-Volume | Where-Object { $_.FileSystemLabel -eq 'Ventoy' } | Select-Object -First 1
if (-not $volume -or -not $volume.DriveLetter) { throw 'Ventoy partition not found after installation.' }
$usb = "$($volume.DriveLetter):\"

Write-Host 'Copying ISO files...'
$isoFolder = Join-Path $usb 'ISO'
New-Item -ItemType Directory -Force $isoFolder | Out-Null
$aliases = @()
foreach ($iso in $IsoFiles) {
    $name = Split-Path $iso -Leaf
    Write-Host "  $name"
    Copy-Item $iso (Join-Path $isoFolder $name)
    $alias = switch -Wildcard ($name) {
        'slahOS-Gaming*' { 'slahOS Gaming' }
        'slahOS-Core*' { 'slahOS Core (experimental)' }
        default { 'Windows 11 (original)' }
    }
    $aliases += @{ image = "/ISO/$name"; alias = $alias }
}

$config = @{ menu_alias = $aliases }
New-Item -ItemType Directory -Force (Join-Path $usb 'ventoy') | Out-Null
[IO.File]::WriteAllText((Join-Path $usb 'ventoy\ventoy.json'), ($config | ConvertTo-Json -Depth 4), (New-Object Text.UTF8Encoding $false))

Write-Host ''
Write-Host "slahUSB is ready on $usb" -ForegroundColor Green
Write-Host 'First boot with Secure Boot on: choose "Enroll key" in the Ventoy screen once, then reboot.'
