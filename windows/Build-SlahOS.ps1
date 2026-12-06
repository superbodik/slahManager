param(
    [ValidateSet('Gaming', 'Core')]
    [string]$Variant = 'Gaming',
    [string]$IsoPath = 'D:\slahOS\iso\Win11_ru-RU_x64.iso',
    [string]$WorkRoot = 'D:\slahOS\work',
    [string]$OutputRoot = 'D:\slahOS\out',
    [string]$DriversPath = 'D:\slahOS\drivers',
    [string]$AppPath = (Join-Path $PSScriptRoot '..\rust\target\release\SlahManager.exe'),
    [switch]$BypassRequirements,
    [switch]$NoRamProfile,
    [switch]$KeepVbs
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this script from an elevated PowerShell (Run as administrator).'
}

foreach ($required in @($IsoPath, $AppPath)) {
    if (-not (Test-Path $required)) { throw "Not found: $required" }
}

$root = Join-Path $WorkRoot $Variant
$media = Join-Path $root 'media'
$mount = Join-Path $root 'mount'
$wim = Join-Path $root 'install.wim'
$tools = Join-Path (Split-Path $WorkRoot) 'tools'
$output = Join-Path $OutputRoot "slahOS-$Variant.iso"
$hivePrefix = 'HKLM\slah_'
$started = Get-Date
$script:skipped = New-Object System.Collections.Generic.List[string]

New-Item -ItemType Directory -Force $root, $OutputRoot, $tools | Out-Null
Start-Transcript -Path (Join-Path $root 'build.log') -Force | Out-Null

if (-not ('SlahNative' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class SlahNative
{
    private const int BackupRestore = 0x4;
    private const int Dword = 4;
    private static readonly UIntPtr LocalMachine = new UIntPtr(0x80000002u);

    [StructLayout(LayoutKind.Sequential, Pack = 1)]
    private struct TokenPrivileges
    {
        public int Count;
        public long Luid;
        public int Attributes;
    }

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);

    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    private static extern bool LookupPrivilegeValue(string system, string name, out long luid);

    [DllImport("advapi32.dll", SetLastError = true)]
    private static extern bool AdjustTokenPrivileges(IntPtr token, bool disableAll, ref TokenPrivileges state, int length, IntPtr previous, IntPtr returned);

    [DllImport("kernel32.dll")]
    private static extern IntPtr GetCurrentProcess();

    [DllImport("kernel32.dll")]
    private static extern bool CloseHandle(IntPtr handle);

    [DllImport("advapi32.dll", CharSet = CharSet.Unicode)]
    private static extern int RegCreateKeyEx(UIntPtr key, string subKey, int reserved, string className, int options, int access, IntPtr security, out UIntPtr result, out int disposition);

    [DllImport("advapi32.dll", CharSet = CharSet.Unicode)]
    private static extern int RegSetValueEx(UIntPtr key, string name, int reserved, int type, ref int data, int size);

    [DllImport("advapi32.dll")]
    private static extern int RegCloseKey(UIntPtr key);

    public static bool EnablePrivilege(string name)
    {
        IntPtr token;
        if (!OpenProcessToken(GetCurrentProcess(), 0x28, out token)) return false;
        try
        {
            var state = new TokenPrivileges { Count = 1, Attributes = 2 };
            if (!LookupPrivilegeValue(null, name, out state.Luid)) return false;
            return AdjustTokenPrivileges(token, false, ref state, 0, IntPtr.Zero, IntPtr.Zero) && Marshal.GetLastWin32Error() == 0;
        }
        finally
        {
            CloseHandle(token);
        }
    }

    public static int SetDwordWithRestorePrivilege(string subKey, string name, int value)
    {
        UIntPtr key;
        int disposition;
        int status = RegCreateKeyEx(LocalMachine, subKey, 0, null, BackupRestore, 0xF003F, IntPtr.Zero, out key, out disposition);
        if (status != 0) return status;
        try
        {
            return RegSetValueEx(key, name, 0, Dword, ref value, 4);
        }
        finally
        {
            RegCloseKey(key);
        }
    }
}
'@
}

function Write-Step([string]$text) {
    Write-Host ''
    Write-Host ("[{0:mm\:ss}] {1}" -f ((Get-Date) - $started), $text) -ForegroundColor Magenta
}

function Invoke-Native([string]$file, [string[]]$arguments, [int[]]$okCodes = @(0)) {
    & $file @arguments | Out-Host
    if ($okCodes -notcontains $LASTEXITCODE) { throw "$file exited with code $LASTEXITCODE" }
}

function Invoke-Quiet([string]$file, [string[]]$arguments) {
    $ErrorActionPreference = 'Continue'
    & $file @arguments 2>&1 | Out-Null
    return $LASTEXITCODE
}

function Mount-Hives {
    Invoke-Native reg.exe @('load', "${hivePrefix}SOFTWARE", "$mount\Windows\System32\config\SOFTWARE")
    Invoke-Native reg.exe @('load', "${hivePrefix}SYSTEM", "$mount\Windows\System32\config\SYSTEM")
    Invoke-Native reg.exe @('load', "${hivePrefix}DEFAULT", "$mount\Users\Default\NTUSER.DAT")
}

function Dismount-Hives {
    [GC]::Collect()
    [GC]::WaitForPendingFinalizers()
    foreach ($hive in 'SOFTWARE', 'SYSTEM', 'DEFAULT') {
        $keyPath = "$hivePrefix$hive"
        $psPath  = "Registry::$keyPath"
        if (-not (Test-Path -LiteralPath $psPath)) { continue }

        for ($attempt = 1; $attempt -le 5; $attempt++) {
            $code = Invoke-Quiet reg.exe @('unload', $keyPath)
            if ($code -eq 0 -or -not (Test-Path -LiteralPath $psPath)) { break }
            [GC]::Collect()
            [GC]::WaitForPendingFinalizers()
            Start-Sleep -Seconds 2
        }
    }
}

function Set-ProtectedDword([string]$keyPath, [string]$name, [string]$data) {
    foreach ($privilege in 'SeRestorePrivilege', 'SeBackupPrivilege', 'SeTakeOwnershipPrivilege') {
        [SlahNative]::EnablePrivilege($privilege) | Out-Null
    }
    $relative = $keyPath -replace '^HKLM\\', ''
    $status = [SlahNative]::SetDwordWithRestorePrivilege($relative, $name, [int]$data)
    if ($status -ne 0) { throw "Protected write failed for $keyPath\$name (Win32 error $status)" }
    Write-Host "  wrote protected value $relative\$name" -ForegroundColor DarkGray
}

function Set-HiveValues([string]$listFile) {
    foreach ($line in Get-Content $listFile | Where-Object { $_.Trim() }) {
        $hive, $path, $name, $type, $data = $line.Split('|')
        $key = "$hivePrefix$hive\$path"
        if ((Invoke-Quiet reg.exe @('add', $key, '/v', $name, '/t', $type, '/d', $data, '/f')) -eq 0) { continue }
        try {
            if ($type -ne 'REG_DWORD') { throw "reg.exe could not write $key\$name" }
            Set-ProtectedDword $key $name $data
        }
        catch {
            $script:skipped.Add("$hive\$path\$name")
            Write-Host "  skipped, blocked by Windows: $hive\$path\$name" -ForegroundColor Yellow
        }
    }
}

function Remove-ProtectedItem([string]$path) {
    if (-not (Test-Path $path)) { return }
    Invoke-Quiet takeown.exe @('/f', $path, '/r', '/d', 'y') | Out-Null
    Invoke-Quiet icacls.exe @($path, '/grant', '*S-1-5-32-544:F', '/t', '/c') | Out-Null
    Remove-Item $path -Recurse -Force
}

function Test-FileFree([string]$path) {
    try {
        $stream = [IO.File]::Open($path, 'Open', 'ReadWrite', 'None')
        $stream.Dispose()
        return $true
    }
    catch {
        return $false
    }
}

function Get-Oscdimg {
    $adk = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Assessment and Deployment Kit\Deployment Tools\amd64\Oscdimg\oscdimg.exe'
    if (Test-Path $adk) {
        $signature = Get-AuthenticodeSignature $adk
        if ($signature.Status -eq 'Valid' -and $signature.SignerCertificate.Subject -match 'Microsoft') { return $adk }
    }
    $pinned = 'F5129F313ED7EB46F2677CF522E64264A225F226307ED0DDB52BB14C46E7CFDD'
    $local = Join-Path $tools 'oscdimg.exe'
    if (-not (Test-Path $local)) {
        Invoke-WebRequest -UseBasicParsing 'https://msdl.microsoft.com/download/symbols/oscdimg.exe/3D44737265000/oscdimg.exe' -OutFile $local
    }
    if ((Get-FileHash $local -Algorithm SHA256).Hash -ne $pinned) {
        Remove-Item $local -Force
        throw 'oscdimg.exe does not match the known Microsoft build, aborting.'
    }
    return $local
}

function Get-AppInstaller([string]$name, [string]$url, [string]$signer) {
    $folder = Join-Path $tools 'apps'
    New-Item -ItemType Directory -Force $folder | Out-Null
    $file = Join-Path $folder "$name.exe"
    Write-Host "  downloading $name"
    Invoke-WebRequest -UseBasicParsing $url -OutFile $file
    $signature = Get-AuthenticodeSignature $file
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch [regex]::Escape($signer)) {
        Remove-Item $file -Force
        throw "The $name installer is not signed by $signer, aborting."
    }
    return $file
}

function Get-AppList {
    Get-Content (Join-Path $PSScriptRoot 'lists\install-apps.txt') | Where-Object { $_.Trim() } | ForEach-Object {
        $name, $url, $signer, $arguments = $_.Split('|')
        [pscustomobject]@{ Name = $name; Url = $url; Signer = $signer; Arguments = $arguments }
    }
}

function Clear-Mount {
    if (Get-WindowsImage -Mounted | Where-Object { $_.Path -eq $mount }) {
        Dismount-WindowsImage -Path $mount -Discard | Out-Null
    }
}

try {
    Write-Step "Preparing workspace for slahOS $Variant"
    Dismount-Hives
    Clear-Mount
    foreach ($folder in $media, $mount) {
        if (Test-Path $folder) { Remove-Item $folder -Recurse -Force }
        New-Item -ItemType Directory -Force $folder | Out-Null
    }
    if (Test-Path $wim) { Remove-Item $wim -Force }

    Write-Step 'Downloading applications'
    foreach ($app in Get-AppList) { Get-AppInstaller $app.Name $app.Url $app.Signer | Out-Null }

    Write-Step 'Copying installation media from the official ISO'
    $image = Mount-DiskImage -ImagePath (Resolve-Path $IsoPath) -PassThru
    try {
        $letter = ($image | Get-Volume).DriveLetter
        Invoke-Native robocopy.exe @("${letter}:\", $media, '/E', '/NFL', '/NDL', '/NJH', '/NJS', '/R:1', '/W:1') @(0, 1, 2, 3)
    }
    finally {
        Dismount-DiskImage -ImagePath (Resolve-Path $IsoPath) | Out-Null
    }
    Get-ChildItem $media -Recurse -File | ForEach-Object { $_.IsReadOnly = $false }

    Write-Step 'Extracting the Windows 11 Pro image'
    $source = @('install.wim', 'install.esd') | ForEach-Object { Join-Path $media "sources\$_" } | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $source) { throw 'No install.wim or install.esd in the ISO.' }
    $pro = Get-WindowsImage -ImagePath $source |
        ForEach-Object { Get-WindowsImage -ImagePath $source -Index $_.ImageIndex } |
        Where-Object { $_.EditionId -eq 'Professional' } |
        Select-Object -First 1
    if (-not $pro) { throw 'Windows 11 Pro edition not found in the ISO.' }
    Write-Host "  $($pro.ImageName), build $($pro.Version), index $($pro.ImageIndex)"
    Export-WindowsImage -SourceImagePath $source -SourceIndex $pro.ImageIndex -DestinationImagePath $wim -CompressionType Max | Out-Null
    Remove-Item $source -Force

    Write-Step 'Mounting the image'
    Mount-WindowsImage -ImagePath $wim -Index 1 -Path $mount | Out-Null

    Write-Step 'Removing preinstalled apps'
    $prefixes = Get-Content (Join-Path $PSScriptRoot "lists\apps-$($Variant.ToLowerInvariant()).txt") | Where-Object { $_.Trim() }
    $packages = Get-AppxProvisionedPackage -Path $mount
    foreach ($package in $packages) {
        if ($prefixes | Where-Object { $package.DisplayName -like "$_*" }) {
            Write-Host "  - $($package.DisplayName)"
            Remove-AppxProvisionedPackage -Path $mount -PackageName $package.PackageName | Out-Null
        }
    }

    Write-Step 'Removing OneDrive setup'
    Remove-ProtectedItem "$mount\Windows\System32\OneDriveSetup.exe"

    Write-Step 'Removing telemetry scheduled tasks'
    $tasks = "$mount\Windows\System32\Tasks\Microsoft\Windows"
    foreach ($task in Get-Content (Join-Path $PSScriptRoot 'lists\tasks-common.txt') | Where-Object { $_.Trim() }) {
        Remove-ProtectedItem (Join-Path $tasks $task.Trim())
    }

    Write-Step 'Removing legacy components'
    $capabilities = Get-Content (Join-Path $PSScriptRoot 'lists\capabilities-common.txt') | Where-Object { $_.Trim() }
    foreach ($capability in Get-WindowsCapability -Path $mount | Where-Object State -eq 'Installed') {
        if ($capabilities | Where-Object { $capability.Name -like "$($_.Trim())*" }) {
            Write-Host "  - $($capability.Name)"
            try { Remove-WindowsCapability -Path $mount -Name $capability.Name | Out-Null }
            catch { Write-Host "  could not remove $($capability.Name): $($_.Exception.Message)" -ForegroundColor Yellow }
        }
    }
    $features = Get-Content (Join-Path $PSScriptRoot 'lists\features-common.txt') | Where-Object { $_.Trim() } | ForEach-Object { $_.Trim() }
    foreach ($feature in Get-WindowsOptionalFeature -Path $mount | Where-Object { $_.State -eq 'Enabled' -and $features -contains $_.FeatureName }) {
        Write-Host "  - $($feature.FeatureName)"
        try { Disable-WindowsOptionalFeature -Path $mount -FeatureName $feature.FeatureName -Remove -NoRestart | Out-Null }
        catch { Write-Host "  could not disable $($feature.FeatureName): $($_.Exception.Message)" -ForegroundColor Yellow }
    }

    Write-Step 'Applying offline registry settings'
    Mount-Hives
    try {
        Set-HiveValues (Join-Path $PSScriptRoot 'lists\registry-common.txt')
        if ($Variant -eq 'Core') { Set-HiveValues (Join-Path $PSScriptRoot 'lists\registry-core.txt') }
        Set-HiveValues (Join-Path $PSScriptRoot 'lists\registry-firefox.txt')
        if (-not $NoRamProfile) {
            Set-HiveValues (Join-Path $PSScriptRoot 'lists\registry-ram.txt')
            if (-not $KeepVbs) { Set-HiveValues (Join-Path $PSScriptRoot 'lists\registry-vbs.txt') }
        }
        Invoke-Quiet reg.exe @('delete', "${hivePrefix}DEFAULT\Software\Microsoft\Windows\CurrentVersion\Run", '/v', 'OneDriveSetup', '/f') | Out-Null
        if ($BypassRequirements) {
            foreach ($check in 'BypassTPMCheck', 'BypassSecureBootCheck', 'BypassRAMCheck', 'BypassCPUCheck', 'BypassStorageCheck') {
                Invoke-Native reg.exe @('add', "${hivePrefix}SYSTEM\Setup\LabConfig", '/v', $check, '/t', 'REG_DWORD', '/d', '1', '/f')
            }
        }
    }
    finally {
        Dismount-Hives
    }

    if (Test-Path $DriversPath) {
        Write-Step 'Adding drivers exported from this PC'
        Add-WindowsDriver -Path $mount -Driver $DriversPath -Recurse | Out-Null
    }
    else {
        Write-Host "  drivers folder not found, skipped: $DriversPath" -ForegroundColor Yellow
    }

    Write-Step 'Adding slahManager'
    $appFolder = "$mount\Program Files\slahManager"
    New-Item -ItemType Directory -Force $appFolder | Out-Null
    Copy-Item $AppPath (Join-Path $appFolder 'SlahManager.exe') -Force
    $toolsFolder = "$mount\slahOS"
    New-Item -ItemType Directory -Force $toolsFolder | Out-Null
    Copy-Item (Join-Path $PSScriptRoot 'Measure-Ram.ps1') $toolsFolder -Force
    $shell = New-Object -ComObject WScript.Shell
    foreach ($folder in "$mount\Users\Public\Desktop", "$mount\ProgramData\Microsoft\Windows\Start Menu\Programs") {
        New-Item -ItemType Directory -Force $folder | Out-Null
        $link = $shell.CreateShortcut((Join-Path $folder 'slahManager.lnk'))
        $link.TargetPath = 'C:\Program Files\slahManager\SlahManager.exe'
        $link.WorkingDirectory = 'C:\Program Files\slahManager'
        $link.IconLocation = 'C:\Program Files\slahManager\SlahManager.exe,0'
        $link.Save()
    }

    Write-Step 'Adding applications'
    $appsFolder = Join-Path $toolsFolder 'apps'
    New-Item -ItemType Directory -Force $appsFolder | Out-Null
    $installScript = @('@echo off')
    foreach ($app in Get-AppList) {
        Copy-Item (Join-Path (Join-Path $tools 'apps') "$($app.Name).exe") (Join-Path $appsFolder "$($app.Name).exe") -Force
        $installScript += "start `"`" /wait `"C:\slahOS\apps\$($app.Name).exe`" $($app.Arguments)"
    }
    $installScript += 'rd /s /q "C:\slahOS\apps"'
    Set-Content (Join-Path $toolsFolder 'Install-Apps.cmd') $installScript -Encoding ASCII

    if ($Variant -eq 'Core') {
        Write-Step 'Core: removing the recovery environment'
        Remove-ProtectedItem "$mount\Windows\System32\Recovery\Winre.wim"
        Write-Step 'Core: resetting the component store'
        Invoke-Native dism.exe @("/Image:$mount", '/Cleanup-Image', '/StartComponentCleanup', '/ResetBase')
    }
    else {
        Write-Step 'Cleaning the component store'
        Invoke-Native dism.exe @("/Image:$mount", '/Cleanup-Image', '/StartComponentCleanup')
    }

    Write-Step 'Saving the image'
    Dismount-WindowsImage -Path $mount -Save | Out-Null
    Export-WindowsImage -SourceImagePath $wim -SourceIndex 1 -DestinationImagePath "$media\sources\install.wim" -CompressionType Max | Out-Null
    Remove-Item $wim -Force

    if ($BypassRequirements) {
        Write-Step 'Allowing setup on unsupported hardware'
        $bootMount = Join-Path $root 'boot'
        New-Item -ItemType Directory -Force $bootMount | Out-Null
        Mount-WindowsImage -ImagePath "$media\sources\boot.wim" -Index 2 -Path $bootMount | Out-Null
        Invoke-Native reg.exe @('load', "${hivePrefix}BOOTSYSTEM", "$bootMount\Windows\System32\config\SYSTEM")
        foreach ($check in 'BypassTPMCheck', 'BypassSecureBootCheck', 'BypassRAMCheck', 'BypassCPUCheck', 'BypassStorageCheck') {
            Invoke-Native reg.exe @('add', "${hivePrefix}BOOTSYSTEM\Setup\LabConfig", '/v', $check, '/t', 'REG_DWORD', '/d', '1', '/f')
        }
        [GC]::Collect()
        Invoke-Quiet reg.exe @('unload', "${hivePrefix}BOOTSYSTEM") | Out-Null
        Dismount-WindowsImage -Path $bootMount -Save | Out-Null
    }

    Write-Step 'Adding the answer file'
    Copy-Item (Join-Path $PSScriptRoot 'unattend\slahos.xml') "$media\autounattend.xml" -Force

    Write-Step 'Building the ISO'
    $oscdimg = Get-Oscdimg
    if ((Test-Path $output) -and -not (Test-FileFree $output)) {
        $output = Join-Path $OutputRoot ("slahOS-{0}-{1:yyyyMMdd-HHmm}.iso" -f $Variant, (Get-Date))
        Write-Host "  previous ISO is in use (mounted or attached to a VM), writing $output" -ForegroundColor Yellow
    }
    $boot = "2#p0,e,b$media\boot\etfsboot.com#pEF,e,b$media\efi\microsoft\boot\efisys.bin"
    Invoke-Native $oscdimg @('-m', '-o', '-u2', '-udfver102', "-lSLAHOS_$($Variant.ToUpperInvariant())", "-bootdata:$boot", $media, $output)

    Write-Step 'Done'
    $size = [math]::Round((Get-Item $output).Length / 1GB, 2)
    $hash = (Get-FileHash $output -Algorithm SHA256).Hash
    Write-Host "  $output"
    Write-Host "  $size GB, SHA-256 $hash"
    Write-Host ("  took {0:hh\:mm\:ss}" -f ((Get-Date) - $started))
    if ($script:skipped.Count -gt 0) {
        Write-Host ''
        Write-Host "Settings Windows refused to write ($($script:skipped.Count)):" -ForegroundColor Yellow
        $script:skipped | ForEach-Object { Write-Host "  $_" -ForegroundColor Yellow }
    }
}
catch {
    $errMsg = $_.Exception.Message
    Write-Host ''
    Write-Host "FAILED: $errMsg" -ForegroundColor Red
    try { Dismount-Hives } catch {}
    try { Clear-Mount } catch {}
    throw $errMsg
}
finally {
    Stop-Transcript | Out-Null
}