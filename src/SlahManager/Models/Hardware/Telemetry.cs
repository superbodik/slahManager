namespace SlahManager.Models.Hardware;

public sealed record Telemetry(
    double? CpuLoadPercent,
    int? CpuTemperature,
    int? CpuFanRpm,
    int? GpuTemperature,
    int? GpuLoadPercent,
    double? GpuPowerWatts,
    int? GpuFanRpm,
    double RamUsedGigabytes,
    double RamTotalGigabytes,
    bool OnBattery,
    int? BatteryPercent);
