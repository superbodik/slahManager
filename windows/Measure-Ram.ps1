param(
    [int]$WaitMinutes = 5,
    [string]$Output = (Join-Path $env:PUBLIC 'slahOS-ram.txt'),
    [int]$Top = 20
)

$ErrorActionPreference = 'Stop'

if ($WaitMinutes -gt 0) {
    Write-Host "Waiting $WaitMinutes min so startup work settles. Leave the PC alone." -ForegroundColor Yellow
    Start-Sleep -Seconds ($WaitMinutes * 60)
}

function Format-Gb([double]$bytes) {
    '{0,6:N2} GB' -f ($bytes / 1GB)
}

function Format-Mb([double]$bytes) {
    '{0,7:N0} MB' -f ($bytes / 1MB)
}

$system = Get-CimInstance Win32_OperatingSystem
$memory = Get-CimInstance Win32_PerfFormattedData_PerfOS_Memory
$total = [double]$system.TotalVisibleMemorySize * 1KB
$available = [double]$memory.AvailableBytes
$used = $total - $available

$lines = New-Object System.Collections.Generic.List[string]
$lines.Add("slahOS memory report, $(Get-Date -Format 'yyyy-MM-dd HH:mm')")
$lines.Add("$($system.Caption), build $($system.BuildNumber), up $([int]((Get-Date) - $system.LastBootUpTime).TotalMinutes) min")
$lines.Add('')
$lines.Add("In use          $(Format-Gb $used)   of $(Format-Gb $total)")
$lines.Add("Available       $(Format-Gb $available)")
$lines.Add("Committed       $(Format-Gb $memory.CommittedBytes)")
$lines.Add("Kernel paged    $(Format-Mb $memory.PoolPagedBytes)")
$lines.Add("Kernel nonpaged $(Format-Mb $memory.PoolNonpagedBytes)")
$lines.Add("Standby cache   $(Format-Mb ($memory.StandbyCacheNormalPriorityBytes + $memory.StandbyCacheReserveBytes + $memory.StandbyCacheCoreBytes))")
$lines.Add("Modified        $(Format-Mb $memory.ModifiedPageListBytes)")

try {
    $guard = Get-CimInstance -Namespace 'root\Microsoft\Windows\DeviceGuard' -ClassName Win32_DeviceGuard
    $state = @{ 0 = 'off'; 1 = 'enabled, not running'; 2 = 'running' }[[int]$guard.VirtualizationBasedSecurityStatus]
    $lines.Add("VBS             $state")
}
catch {
    $lines.Add('VBS             unknown')
}

$processes = Get-Process | Where-Object { $_.Id -ne 0 }
$compressed = $processes | Where-Object { $_.ProcessName -eq 'Memory Compression' } | Select-Object -First 1
if ($compressed) { $lines.Add("Compressed      $(Format-Mb $compressed.WorkingSet64)") }

$running = Get-CimInstance Win32_Service | Where-Object { $_.State -eq 'Running' -and $_.ProcessId -gt 0 }
$hosted = @{}
foreach ($group in $running | Group-Object ProcessId) { $hosted[[int]$group.Name] = ($group.Group.Name | Sort-Object) -join ', ' }
$lines.Add("Running services $($running.Count), processes $($processes.Count)")

$lines.Add('')
$lines.Add("Top $Top by name (working set, copies)")
foreach ($group in $processes | Group-Object ProcessName | ForEach-Object {
        [pscustomobject]@{ Name = $_.Name; Count = $_.Count; Bytes = ($_.Group | Measure-Object WorkingSet64 -Sum).Sum }
    } | Sort-Object Bytes -Descending | Select-Object -First $Top) {
    $lines.Add(('{0,-34} {1} x{2}' -f $group.Name, (Format-Mb $group.Bytes), $group.Count))
}

$lines.Add('')
$lines.Add('Service hosts')
foreach ($process in $processes | Where-Object { $_.ProcessName -eq 'svchost' } | Sort-Object WorkingSet64 -Descending | Select-Object -First 12) {
    $names = if ($hosted.ContainsKey($process.Id)) { $hosted[$process.Id] } else { '-' }
    $lines.Add(('{0}  {1}' -f (Format-Mb $process.WorkingSet64), $names))
}

$lines.Add('')
$lines.Add('Startup entries')
foreach ($key in 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run') {
    $entry = Get-ItemProperty $key -ErrorAction SilentlyContinue
    if ($entry) {
        $entry.PSObject.Properties | Where-Object { $_.Name -notlike 'PS*' } | ForEach-Object { $lines.Add("$($_.Name)  $($_.Value)") }
    }
}

$lines | Set-Content -Path $Output -Encoding UTF8
$lines | ForEach-Object { Write-Host $_ }
Write-Host ''
Write-Host "Saved to $Output" -ForegroundColor Green
