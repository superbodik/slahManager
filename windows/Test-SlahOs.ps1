param(
    [Parameter(Mandatory = $true)]
    [string]$IsoPath,
    [string]$Name = 'slahOS-check',
    [string]$Root = 'D:\slahOS\vm',
    [string]$ReportFolder = 'D:\slahOS\reports',
    [int]$MemoryGB = 4,
    [int]$Processors = 4,
    [int]$DiskGB = 64,
    [int]$SettleMinutes = 5,
    [int]$InstallTimeoutMinutes = 50
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this script from an elevated PowerShell (Run as administrator).'
}
if (-not (Get-Command New-VM -ErrorAction SilentlyContinue)) { throw 'Hyper-V is not enabled.' }
if (-not (Test-Path $IsoPath)) { throw "ISO not found: $IsoPath" }

$stamp = Get-Date -Format 'yyyyMMdd-HHmm'
$report = Join-Path $ReportFolder $stamp
New-Item -ItemType Directory -Force $report, $Root | Out-Null
Start-Transcript -Path (Join-Path $report 'check.log') -Force | Out-Null

Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Drawing;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class VmShot
{
    public static void Save(byte[] data, int width, int height, string path)
    {
        using (var bitmap = new Bitmap(width, height, PixelFormat.Format16bppRgb565))
        {
            var bits = bitmap.LockBits(new Rectangle(0, 0, width, height), ImageLockMode.WriteOnly, PixelFormat.Format16bppRgb565);
            for (int y = 0; y < height; y++)
            {
                Marshal.Copy(data, y * width * 2, IntPtr.Add(bits.Scan0, y * bits.Stride), width * 2);
            }
            bitmap.UnlockBits(bits);
            bitmap.Save(path, ImageFormat.Png);
        }
    }
}
'@

$namespace = 'root\virtualization\v2'
$results = New-Object System.Collections.Generic.List[object]
$shotNumber = 0

function Write-Log([string]$text) {
    Write-Host ("[{0:HH:mm:ss}] {1}" -f (Get-Date), $text)
}

function Send-Key([string]$id, [int]$code) {
    $keyboard = Get-CimInstance -Namespace $namespace -ClassName Msvm_Keyboard -Filter "SystemName='$id'"
    Invoke-CimMethod -InputObject $keyboard -MethodName TypeKey -Arguments @{ keyCode = [uint32]$code } | Out-Null
}

function Save-Shot([string]$id, [string]$label) {
    try {
        $script:shotNumber++
        $computer = Get-CimInstance -Namespace $namespace -ClassName Msvm_ComputerSystem -Filter "Name='$id'"
        $settings = Get-CimAssociatedInstance -InputObject $computer -ResultClassName Msvm_VirtualSystemSettingData |
            Where-Object { $_.VirtualSystemType -eq 'Microsoft:Hyper-V:System:Realized' } | Select-Object -First 1
        $service = Get-CimInstance -Namespace $namespace -ClassName Msvm_VirtualSystemManagementService
        $answer = Invoke-CimMethod -InputObject $service -MethodName GetVirtualSystemThumbnailImage -Arguments @{
            TargetSystem = $settings; WidthPixels = [uint16]1024; HeightPixels = [uint16]768
        }
        if ($answer.ImageData) {
            [VmShot]::Save([byte[]]$answer.ImageData, 1024, 768, (Join-Path $report ("{0:000}-{1}.png" -f $script:shotNumber, $label)))
        }
    }
    catch {
        Write-Log "screenshot failed: $($_.Exception.Message)"
    }
}

function Get-GuestOs([string]$id) {
    try {
        $exchange = Get-CimInstance -Namespace $namespace -ClassName Msvm_KvpExchangeComponent -Filter "SystemName='$id'"
        foreach ($item in $exchange.GuestIntrinsicExchangeItems) {
            $xml = [xml]$item
            $key = ($xml.INSTANCE.PROPERTY | Where-Object Name -eq 'Name').VALUE
            if ($key -eq 'OSName') { return ($xml.INSTANCE.PROPERTY | Where-Object Name -eq 'Data').VALUE }
        }
    }
    catch {
    }
    return $null
}

function Add-Result([string]$name, [bool]$passed, [string]$detail) {
    $results.Add([pscustomobject]@{ Check = $name; Passed = $passed; Detail = $detail })
    Write-Log ("{0}  {1}  {2}" -f $(if ($passed) { 'PASS' } else { 'FAIL' }), $name, $detail)
}

function Mount-GuestDisk([string]$vhd, [bool]$readOnly) {
    if ($readOnly) { Mount-VHD -Path $vhd -ReadOnly | Out-Null } else { Mount-VHD -Path $vhd | Out-Null }
    Start-Sleep -Seconds 3
    $disk = Get-VHD -Path $vhd | Get-Disk
    $partition = Get-Partition -DiskNumber $disk.Number | Where-Object { $_.Type -eq 'Basic' -and $_.Size -gt 20GB } | Select-Object -First 1
    if (-not $partition) { throw 'The Windows partition was not found on the virtual disk.' }
    if (-not $partition.DriveLetter) {
        Add-PartitionAccessPath -DiskNumber $disk.Number -PartitionNumber $partition.PartitionNumber -AssignDriveLetter
        $partition = Get-Partition -DiskNumber $disk.Number -PartitionNumber $partition.PartitionNumber
    }
    return "$($partition.DriveLetter):\"
}

function Read-RegistryValue([string]$hiveFile, [string[]]$queries) {
    $key = 'HKLM\slah_check'
    & reg.exe load $key $hiveFile | Out-Null
    try {
        foreach ($query in $queries) {
            $path, $value = $query.Split('|')
            $text = (& reg.exe query "$key\$path" /v $value 2>$null | Out-String)
            [pscustomobject]@{ Query = $query; Found = ($LASTEXITCODE -eq 0); Output = ($text -replace '\s+', ' ').Trim() }
        }
    }
    finally {
        [GC]::Collect()
        [GC]::WaitForPendingFinalizers()
        for ($attempt = 0; $attempt -lt 5; $attempt++) {
            & reg.exe unload $key 2>$null | Out-Null
            if ($LASTEXITCODE -eq 0) { break }
            Start-Sleep -Seconds 2
        }
    }
}

try {
    $free = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory).AvailableBytes / 1GB
    if ($free -lt $MemoryGB + 0.5) {
        throw ("Not enough free memory: {0:N1} GB free, the VM needs {1} GB plus a margin. Close heavy apps and run again." -f $free, $MemoryGB)
    }

    if (Get-VM -Name $Name -ErrorAction SilentlyContinue) {
        Stop-VM -Name $Name -TurnOff -Force -ErrorAction SilentlyContinue
        Remove-VM -Name $Name -Force
    }
    $vhd = Join-Path $Root "$Name.vhdx"
    if (Test-Path $vhd) { Remove-Item $vhd -Force }

    Write-Log "Creating the virtual machine $Name"
    New-VM -Name $Name -Generation 2 -MemoryStartupBytes ($MemoryGB * 1GB) -NewVHDPath $vhd -NewVHDSizeBytes ($DiskGB * 1GB) -SwitchName 'Default Switch' | Out-Null
    Set-VMProcessor -VMName $Name -Count $Processors
    Set-VMMemory -VMName $Name -DynamicMemoryEnabled $false -StartupBytes ($MemoryGB * 1GB)
    Set-VM -Name $Name -AutomaticCheckpointsEnabled $false
    Set-VMKeyProtector -VMName $Name -NewLocalKeyProtector
    Enable-VMTPM -VMName $Name
    Set-VMFirmware -VMName $Name -EnableSecureBoot On -SecureBootTemplate MicrosoftWindows
    $dvd = Add-VMDvdDrive -VMName $Name -Path (Resolve-Path $IsoPath) -Passthru
    $disk = Get-VMHardDiskDrive -VMName $Name
    Set-VMFirmware -VMName $Name -BootOrder $disk, $dvd

    $id = (Get-VM -Name $Name).Id.ToString()
    Start-VM -Name $Name
    Start-Process vmconnect.exe -ArgumentList 'localhost', $Name
    $started = Get-Date
    $seenInstalled = $null
    $lastShot = Get-Date '2000-01-01'
    $lastEnter = Get-Date '2000-01-01'

    Write-Log 'Installing: tapping Space for the boot prompt, then Enter for the disk page'
    while (((Get-Date) - $started).TotalMinutes -lt $InstallTimeoutMinutes) {
        $elapsed = ((Get-Date) - $started).TotalSeconds
        if ($elapsed -lt 45) { Send-Key $id 32 }
        elseif (-not $seenInstalled -and ((Get-Date) - $lastEnter).TotalSeconds -ge 15) {
            Send-Key $id 13
            $lastEnter = Get-Date
        }

        if (((Get-Date) - $lastShot).TotalSeconds -ge 60) {
            Save-Shot $id 'install'
            $lastShot = Get-Date
        }

        $os = Get-GuestOs $id
        if ($os -and $os -notmatch 'PE' -and -not $seenInstalled) {
            $seenInstalled = Get-Date
            Write-Log "The installed system is up: $os"
        }
        if ($seenInstalled -and ((Get-Date) - $seenInstalled).TotalMinutes -ge 8) { break }
        if ((Get-VM -Name $Name).State -ne 'Running') { Write-Log 'The VM stopped by itself'; break }
        Start-Sleep -Seconds 2
    }
    Save-Shot $id 'first-run'
    if (-not $seenInstalled) { throw 'The installed system never reported in. See the screenshots in the report folder.' }

    Write-Log 'Stopping the VM to inspect the disk'
    Stop-VM -Name $Name -TurnOff -Force
    Start-Sleep -Seconds 5
    $drive = Mount-GuestDisk $vhd $false
    try {
        Write-Log "Guest disk mounted as $drive"
        Add-Result 'Windows installed' (Test-Path "$drive\Windows\System32\config\SOFTWARE") $drive
        Add-Result 'Account Player exists' (Test-Path "$drive\Users\Player") ''
        Add-Result 'slahManager installed' (Test-Path "$drive\Program Files\slahManager\SlahManager.exe") ''
        $firefox = "$drive\Program Files\Mozilla Firefox\firefox.exe"
        $firefoxVersion = if (Test-Path $firefox) { (Get-Item $firefox).VersionInfo.ProductVersion } else { '' }
        Add-Result 'Firefox installed' (Test-Path $firefox) $firefoxVersion
        Add-Result 'Firefox shortcut on desktop' (Test-Path "$drive\Users\Public\Desktop\Firefox.lnk") ''
        Add-Result 'No Firefox maintenance service' (-not (Test-Path "$drive\Program Files\Mozilla Firefox\maintenanceservice.exe")) ''
        Add-Result 'Installer files removed' (-not (Test-Path "$drive\slahOS\apps")) ''
        Add-Result 'Memory report script present' (Test-Path "$drive\slahOS\Measure-Ram.ps1") ''

        $appLog = "$drive\Users\Player\AppData\Local\slahManager\logs\app.log"
        Add-Result 'slahManager started at first logon' (Test-Path $appLog) ''
        if (Test-Path $appLog) { Copy-Item $appLog (Join-Path $report 'slahManager-app.log') }
        foreach ($log in "$drive\Windows\Panther\setuperr.log", "$drive\Windows\Panther\UnattendGC\setuperr.log", "$drive\Windows\Panther\UnattendGC\setupact.log") {
            if (Test-Path $log) { Copy-Item $log (Join-Path $report ((Split-Path (Split-Path $log) -Leaf) + '-' + (Split-Path $log -Leaf))) }
        }

        $system = Read-RegistryValue "$drive\Windows\System32\config\SYSTEM" @(
            'ControlSet001\Services\SysMain|Start',
            'ControlSet001\Services\WSearch|Start',
            'ControlSet001\Services\DiagTrack|Start',
            'ControlSet001\Control\DeviceGuard|EnableVirtualizationBasedSecurity'
        )
        foreach ($entry in $system) { Add-Result "Registry $($entry.Query)" $entry.Found $entry.Output }

        $software = Read-RegistryValue "$drive\Windows\System32\config\SOFTWARE" @(
            'Policies\Mozilla\Firefox|DisableTelemetry',
            'Policies\Microsoft\Windows\Windows Search|DisableWebSearch'
        )
        foreach ($entry in $software) { Add-Result "Registry $($entry.Query)" $entry.Found $entry.Output }

        Write-Log 'Preparing the clean boot measurement'
        $startup = "$drive\ProgramData\Microsoft\Windows\Start Menu\Programs\StartUp"
        New-Item -ItemType Directory -Force $startup | Out-Null
        $hook = @(
            '@echo off',
            "powershell -NoProfile -ExecutionPolicy Bypass -File C:\slahOS\Measure-Ram.ps1 -WaitMinutes $SettleMinutes",
            'start notepad C:\Users\Public\slahOS-ram.txt'
        )
        Set-Content -Path (Join-Path $startup 'slah-check.cmd') -Value $hook -Encoding ASCII

        $softwareHive = "$drive\Windows\System32\config\SOFTWARE"
        $key = 'HKLM\slah_check'
        & reg.exe load $key $softwareHive | Out-Null
        try {
            $logon = "$key\Microsoft\Windows NT\CurrentVersion\Winlogon"
            & reg.exe add $logon /v AutoAdminLogon /t REG_SZ /d 1 /f | Out-Null
            & reg.exe add $logon /v DefaultUserName /t REG_SZ /d Player /f | Out-Null
            & reg.exe delete $logon /v AutoLogonCount /f 2>$null | Out-Null
        }
        finally {
            [GC]::Collect()
            [GC]::WaitForPendingFinalizers()
            for ($attempt = 0; $attempt -lt 5; $attempt++) {
                & reg.exe unload $key 2>$null | Out-Null
                if ($LASTEXITCODE -eq 0) { break }
                Start-Sleep -Seconds 2
            }
        }
    }
    finally {
        Dismount-VHD -Path $vhd
    }

    Set-VMDvdDrive -VMName $Name -Path $null
    Write-Log 'Starting the installed system for the memory measurement'
    Start-VM -Name $Name
    $measureStart = Get-Date
    $limit = $SettleMinutes + 6
    $lastShot = Get-Date '2000-01-01'
    while (((Get-Date) - $measureStart).TotalMinutes -lt $limit) {
        if (((Get-Date) - $lastShot).TotalSeconds -ge 60) {
            Save-Shot $id 'measure'
            $lastShot = Get-Date
        }
        Start-Sleep -Seconds 5
    }
    Save-Shot $id 'measure-final'
    Stop-VM -Name $Name -TurnOff -Force
    Start-Sleep -Seconds 5

    $drive = Mount-GuestDisk $vhd $true
    try {
        $ram = "$drive\Users\Public\slahOS-ram.txt"
        if (Test-Path $ram) {
            Copy-Item $ram (Join-Path $report 'slahOS-ram.txt')
            Add-Result 'Memory report produced' $true ''
        }
        else {
            Add-Result 'Memory report produced' $false 'the file is missing, see the measure screenshots'
        }
    }
    finally {
        Dismount-VHD -Path $vhd
    }
}
catch {
    Write-Log "FAILED: $($_.Exception.Message)"
    Set-Content -Path (Join-Path $report 'FAILED.txt') -Value $_.Exception.Message
}
finally {
    $results | Format-Table -AutoSize -Wrap | Out-String -Width 220 | Set-Content -Path (Join-Path $report 'results.txt') -Encoding UTF8
    $results | Format-Table -AutoSize | Out-Host
    Write-Log "Report folder: $report"
    Stop-Transcript | Out-Null
    Set-Content -Path (Join-Path $report 'DONE.txt') -Value (Get-Date -Format s)
}
