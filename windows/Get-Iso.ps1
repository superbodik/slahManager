param(
    [string]$Language = 'Russian',
    [string]$Destination = 'D:\slahOS\iso',
    [string]$FileName = 'Win11_ru-RU_x64.iso',
    [string]$FidoTag = 'v1.72'
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$fidoFolder = 'D:\slahOS\tools\fido'
$fido = Join-Path $fidoFolder 'Fido.ps1'
New-Item -ItemType Directory -Force $fidoFolder, $Destination | Out-Null

if (-not (Test-Path $fido)) {
    Invoke-WebRequest -UseBasicParsing "https://raw.githubusercontent.com/pbatard/Fido/$FidoTag/Fido.ps1" -OutFile $fido
}

Write-Host 'Asking Microsoft for the official Windows 11 Pro download link...'
$url = & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $fido -Win 11 -Rel Latest -Ed Pro -Lang $Language -Arch x64 -GetUrl | Select-Object -Last 1
if ($url -notmatch '^https://[^/]*\.microsoft\.com/') {
    throw "Microsoft did not return a download link. Answer: $url"
}

$target = Join-Path $Destination $FileName
Write-Host "Downloading to $target (about 7 GB)..."
Start-BitsTransfer -Source $url -Destination $target -DisplayName 'Windows 11 ISO' -Priority Foreground

$size = (Get-Item $target).Length
if ($size -lt 4GB) { throw "The downloaded file is too small ($size bytes)." }
Write-Host ("Done: {0} ({1:N2} GB)" -f $target, ($size / 1GB))
Write-Host ("SHA-256: {0}" -f (Get-FileHash $target -Algorithm SHA256).Hash)
