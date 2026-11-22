param(
    [string]$Output = 'D:\slahOS\acer-firmware.txt'
)

$ErrorActionPreference = 'Stop'

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this script from an elevated PowerShell (Run as administrator).'
}

$lines = New-Object System.Collections.Generic.List[string]
function Add-Line([string]$text) { $lines.Add($text); Write-Host $text }
function Format-Bytes($bytes) { if ($null -eq $bytes) { '<null>' } else { ($bytes | ForEach-Object { '{0:X2}' -f $_ }) -join ' ' } }

$bios = Get-CimInstance Win32_BIOS
Add-Line ("BIOS {0} {1} {2}" -f $bios.Manufacturer, $bios.SMBIOSBIOSVersion, $bios.ReleaseDate.ToString('yyyy-MM-dd'))
Add-Line ("Model {0}" -f (Get-CimInstance Win32_ComputerSystem).Model)
Add-Line ''

$config = Get-CimInstance -Namespace root\wmi -ClassName AcerBiosConfigurationTool -ErrorAction SilentlyContinue | Select-Object -First 1
if ($config) {
    foreach ($method in 'GetBiosOptions', 'GetBiosDefaultOptions') {
        try {
            $result = Invoke-CimMethod -InputObject $config -MethodName $method -Arguments @{ Password = [byte[]]@(); PasswordLen = [uint16]0 }
            Add-Line ("{0}: return {1}, {2} bytes" -f $method, $result.ReturnCode, @($result.Data).Count)
            Add-Line (Format-Bytes $result.Data)
        }
        catch {
            Add-Line ("{0}: failed {1}" -f $method, $_.Exception.Message)
        }
        Add-Line ''
    }
    try {
        $usb = Invoke-CimMethod -InputObject $config -MethodName GetUSBDeviceFilterStatus
        Add-Line ("GetUSBDeviceFilterStatus: return {0}, status {1}" -f $usb.ReturnCode, $usb.UDFStatus)
    }
    catch {
        Add-Line ("GetUSBDeviceFilterStatus: failed {0}" -f $_.Exception.Message)
    }
}
else {
    Add-Line 'AcerBiosConfigurationTool: no instance'
}
Add-Line ''

$gaming = Get-CimInstance -Namespace root\wmi -ClassName AcerGamingFunction -ErrorAction SilentlyContinue | Select-Object -First 1
if ($gaming) {
    $probes = [uint32[]]@(0, 1, 2, 3, 4, 5, 6, 7, 8, 0x0101, 0x0201, 0x0301, 0x0401, 0x0501, 0x0601)
    foreach ($method in 'GetGamingProfile', 'GetGamingProfileSetting', 'GetGamingSysInfo', 'GetGamingFanBehavior', 'GetGamingFanSpeed', 'GetGamingMiscSetting') {
        foreach ($probe in $probes) {
            try {
                $result = Invoke-CimMethod -InputObject $gaming -MethodName $method -Arguments @{ gmInput = $probe }
                Add-Line ("{0}(0x{1:X4}) = 0x{2:X16}" -f $method, $probe, [uint64]$result.gmOutput)
            }
            catch {
                Add-Line ("{0}(0x{1:X4}) failed {2}" -f $method, $probe, $_.Exception.Message)
            }
        }
        Add-Line ''
    }
    try {
        $table = Invoke-CimMethod -InputObject $gaming -MethodName GetGamingFanTable
        Add-Line ("GetGamingFanTable = 0x{0:X16}" -f [uint64]$table.gmOutput)
    }
    catch {
        Add-Line ("GetGamingFanTable failed {0}" -f $_.Exception.Message)
    }
    try {
        $oc = Invoke-CimMethod -InputObject $gaming -MethodName GetCPUOverclockingProfile -Arguments @{ Reserved = [byte[]]@(0) }
        Add-Line ("GetCPUOverclockingProfile: return {0}, profile {1}" -f $oc.ReturnCode, $oc.ReturnOCProfile)
        Add-Line (Format-Bytes $oc.OCStructure)
    }
    catch {
        Add-Line ("GetCPUOverclockingProfile failed {0}" -f $_.Exception.Message)
    }
}
else {
    Add-Line 'AcerGamingFunction: no instance'
}

New-Item -ItemType Directory -Force (Split-Path $Output) | Out-Null
[IO.File]::WriteAllLines($Output, $lines)
Write-Host ''
Write-Host "Saved to $Output" -ForegroundColor Green
