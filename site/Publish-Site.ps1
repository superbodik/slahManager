param(
    [Parameter(Mandatory = $true)]
    [string]$SshKey,
    [string]$Server = $env:SLAHMANAGER_SERVER,
    [string]$RemoteRoot = '/var/www/slahmanager'
)

$ErrorActionPreference = 'Stop'

if (-not $Server) {
    throw 'Pass -Server user@host or set the SLAHMANAGER_SERVER environment variable.'
}

$stage = Join-Path ([IO.Path]::GetTempPath()) "slahmanager-site-$([guid]::NewGuid().ToString('N'))"
New-Item -ItemType Directory -Force $stage | Out-Null
try {
    Copy-Item (Join-Path $PSScriptRoot 'index.html'), (Join-Path $PSScriptRoot 'favicon.ico') $stage
    Copy-Item (Join-Path $PSScriptRoot 'assets'), (Join-Path $PSScriptRoot 'en') $stage -Recurse

    & ssh -i $SshKey -o BatchMode=yes $Server "mkdir -p $RemoteRoot/.incoming && rm -rf $RemoteRoot/.incoming/*"
    if ($LASTEXITCODE -ne 0) { throw 'ssh failed' }

    & scp -i $SshKey -o BatchMode=yes -q -r "$stage/*" "${Server}:$RemoteRoot/.incoming/"
    if ($LASTEXITCODE -ne 0) { throw 'scp failed' }

    $swap = "cd $RemoteRoot && rm -rf assets.old en.old && " +
        "(test -d assets && mv assets assets.old || true) && (test -d en && mv en en.old || true) && " +
        "mv .incoming/assets .incoming/en . && mv .incoming/index.html .incoming/favicon.ico . && " +
        "rm -rf assets.old en.old .incoming && find $RemoteRoot -path '$RemoteRoot/updates' -prune -o -type d -exec chmod 755 {} + -o -type f -exec chmod 644 {} +"
    & ssh -i $SshKey -o BatchMode=yes $Server $swap
    if ($LASTEXITCODE -ne 0) { throw 'publish swap failed' }

    Write-Host 'Site published to https://slahmanager.pp.ua' -ForegroundColor Green
}
finally {
    Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
}
