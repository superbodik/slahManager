using SlahManager.Infrastructure.Native;
using SlahManager.Models.Hardware;

namespace SlahManager.Services.Hardware;

public sealed class TelemetryReader
{
    private const double Gigabyte = 1L << 30;
    private const int MaxPlausibleTemperature = 125;
    private const int MaxPlausibleRpm = 12000;

    private readonly AcerGaming _acer;
    private long _lastIdle;
    private long _lastTotal;

    public TelemetryReader(AcerGaming acer)
    {
        _acer = acer;
    }

    public Telemetry Read()
    {
        var memory = MemoryStatus.Create();
        Kernel32.GlobalMemoryStatusEx(ref memory);

        Kernel32.GetSystemPowerStatus(out var power);
        var onBattery = power.AcLineStatus == 0;
        int? battery = power.BatteryLifePercent <= 100 ? power.BatteryLifePercent : null;

        var gpu = NvidiaSmi.Read();

        return new Telemetry(
            CpuLoad(),
            Plausible(_acer.ReadSensor(AcerGaming.CpuTemperatureSensor), MaxPlausibleTemperature),
            Plausible(_acer.ReadSensor(AcerGaming.CpuFanSensor), MaxPlausibleRpm),
            gpu?.Temperature ?? Plausible(_acer.ReadSensor(AcerGaming.GpuTemperatureSensor), MaxPlausibleTemperature),
            gpu?.LoadPercent,
            gpu?.PowerWatts,
            Plausible(_acer.ReadSensor(AcerGaming.GpuFanSensor), MaxPlausibleRpm),
            (memory.TotalPhysical - memory.AvailablePhysical) / Gigabyte,
            memory.TotalPhysical / Gigabyte,
            onBattery,
            battery);
    }

    private double? CpuLoad()
    {
        if (!Kernel32.GetSystemTimes(out var idle, out var kernel, out var user))
        {
            return null;
        }

        var total = kernel + user;
        var deltaTotal = total - _lastTotal;
        var deltaIdle = idle - _lastIdle;
        var first = _lastTotal == 0;

        _lastIdle = idle;
        _lastTotal = total;

        if (first || deltaTotal <= 0)
        {
            return null;
        }

        return Math.Clamp(100.0 * (deltaTotal - deltaIdle) / deltaTotal, 0, 100);
    }

    private static int? Plausible(int? value, int max) => value is > 0 && value <= max ? value : null;
}
