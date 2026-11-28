param(
    [string]$KeyPath = (Join-Path $env:USERPROFILE '.slahmanager\update-signing-key.json')
)

$ErrorActionPreference = 'Stop'

if (Test-Path $KeyPath) {
    throw "A signing key already exists at $KeyPath. Every installed copy trusts it, so it must not be replaced."
}

$ecdsa = [System.Security.Cryptography.ECDsa]::Create([System.Security.Cryptography.ECCurve+NamedCurves]::nistP256)
$parameters = $ecdsa.ExportParameters($true)
$key = [ordered]@{
    curve = 'nistP256'
    x = [Convert]::ToBase64String($parameters.Q.X)
    y = [Convert]::ToBase64String($parameters.Q.Y)
    d = [Convert]::ToBase64String($parameters.D)
}

$folder = Split-Path $KeyPath
New-Item -ItemType Directory -Force $folder | Out-Null
[IO.File]::WriteAllText($KeyPath, ($key | ConvertTo-Json), (New-Object System.Text.UTF8Encoding $false))
icacls $KeyPath /inheritance:r /grant:r "${env:USERNAME}:F" | Out-Null

$public = [Convert]::ToBase64String($parameters.Q.X + $parameters.Q.Y)
Write-Host "Signing key saved to $KeyPath" -ForegroundColor Green
Write-Host 'Keep a copy of it somewhere safe and never commit it.'
Write-Host ''
Write-Host 'Public key for UpdateSource.PublicKey:'
Write-Host $public
