param(
    [Parameter(Mandatory = $true)]
    [string]$IsoPath,
    [string]$Name = 'slahOS-test',
    [string]$Root = 'D:\slahOS\vm',
    [int]$MemoryGB = 4,
    [int]$MaximumMemoryGB = 6,
    [int]$Processors = 4,
    [int]$DiskGB = 64,
    [switch]$Replace,
    [switch]$FixedMemory
)

$ErrorActionPreference = 'Stop'

$identity = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $identity.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Run this script from an elevated PowerShell (Run as administrator).'
}

if (-not (Get-Command New-VM -ErrorAction SilentlyContinue)) {
    Write-Host 'Hyper-V is not enabled. Run this, then restart the PC:' -ForegroundColor Yellow
    Write-Host '  Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Hyper-V-All'
    exit 1
}

if (Get-VM -Name $Name -ErrorAction SilentlyContinue) {
    if (-not $Replace) { throw "VM '$Name' already exists. Use -Replace to recreate it." }
    Stop-VM -Name $Name -TurnOff -Force -ErrorAction SilentlyContinue
    Remove-VM -Name $Name -Force
}

New-Item -ItemType Directory -Force $Root | Out-Null
$vhd = Join-Path $Root "$Name.vhdx"
if (Test-Path $vhd) { Remove-Item $vhd -Force }

New-VM -Name $Name -Generation 2 -MemoryStartupBytes ($MemoryGB * 1GB) -NewVHDPath $vhd -NewVHDSizeBytes ($DiskGB * 1GB) -SwitchName 'Default Switch' | Out-Null
Set-VMProcessor -VMName $Name -Count $Processors
if ($FixedMemory) {
    Set-VMMemory -VMName $Name -DynamicMemoryEnabled $false -StartupBytes ($MemoryGB * 1GB)
}
else {
    Set-VMMemory -VMName $Name -DynamicMemoryEnabled $true -StartupBytes ($MemoryGB * 1GB) -MinimumBytes 2GB -MaximumBytes ([math]::Max($MemoryGB, $MaximumMemoryGB) * 1GB)
}
Set-VM -Name $Name -AutomaticCheckpointsEnabled $false
Set-VMKeyProtector -VMName $Name -NewLocalKeyProtector
Enable-VMTPM -VMName $Name
Set-VMFirmware -VMName $Name -EnableSecureBoot On -SecureBootTemplate MicrosoftWindows
$dvd = Add-VMDvdDrive -VMName $Name -Path (Resolve-Path $IsoPath) -Passthru
Set-VMFirmware -VMName $Name -FirstBootDevice $dvd

$freeGB = (Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory).AvailableMBytes / 1KB
if ($freeGB -lt $MemoryGB + 0.5) {
    Write-Host ("VM '{0}' is created but not started: it needs {1} GB of free RAM, only {2:N1} GB is free now." -f $Name, $MemoryGB, $freeGB) -ForegroundColor Yellow
    Write-Host 'Close heavy apps (browser, Discord, Telegram, Steam, Spotify, editors) and run:'
    Write-Host "  Start-VM -Name $Name; vmconnect.exe localhost $Name"
    exit 1
}

Start-Process vmconnect.exe -ArgumentList 'localhost', $Name
Write-Host "Click inside the VM window, then press Enter here to power it on and keep tapping Space there until setup starts." -ForegroundColor Yellow
Read-Host | Out-Null
Start-VM -Name $Name
