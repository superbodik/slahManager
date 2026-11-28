using System.Management;
using SlahManager.Infrastructure;
using SlahManager.Models.Hardware;

namespace SlahManager.Services.Hardware;

public sealed class AcerGaming
{
    public const int CpuTemperatureSensor = 0x01;
    public const int CpuFanSensor = 0x02;
    public const int GpuFanSensor = 0x06;
    public const int GpuTemperatureSensor = 0x0A;

    private const string Scope = @"root\wmi";
    private const string ClassName = "AcerGamingFunction";
    private const uint ReadSensorCommand = 0x0001;
    private const uint SupportedProfilesSetting = 0x000A;
    private const uint ProfileSetting = 0x000B;

    private readonly object _gate = new();
    private ManagementObject? _instance;
    private bool _probed;

    public bool IsAvailable
    {
        get
        {
            lock (_gate)
            {
                return Instance() is not null;
            }
        }
    }

    public int? ReadSensor(int sensor)
    {
        var result = Call("GetGamingSysInfo", (uint)(ReadSensorCommand | ((uint)sensor << 8)));
        if (result is not { } value || (value & 0xFF) != 0)
        {
            return null;
        }

        var reading = (int)((value >> 8) & 0xFFFF);
        return reading;
    }

    public IReadOnlyList<ThermalProfile> SupportedProfiles()
    {
        var result = Call("GetGamingMiscSetting", SupportedProfilesSetting);
        if (result is not { } value || (value & 0xFF) != 0)
        {
            return [];
        }

        var mask = (value >> 8) & 0xFF;
        return Enum.GetValues<ThermalProfile>()
            .Where(profile => (mask & (1UL << (int)profile)) != 0)
            .ToList();
    }

    public ThermalProfile? CurrentProfile()
    {
        var result = Call("GetGamingMiscSetting", ProfileSetting);
        if (result is not { } value || (value & 0xFF) != 0)
        {
            return null;
        }

        var raw = (int)((value >> 8) & 0xFF);
        return Enum.IsDefined(typeof(ThermalProfile), raw) ? (ThermalProfile)raw : null;
    }

    public bool SetProfile(ThermalProfile profile)
    {
        var input = ((ulong)profile << 8) | ProfileSetting;
        var result = Call("SetGamingMiscSetting", input);
        var accepted = result is { } value && (value & 0xFF) == 0;
        Logger.Info($"Acer thermal profile {profile}: {(accepted ? "accepted" : "refused")}");
        return accepted;
    }

    private ulong? Call(string method, object input)
    {
        lock (_gate)
        {
            var instance = Instance();
            if (instance is null)
            {
                return null;
            }

            try
            {
                using var parameters = instance.GetMethodParameters(method);
                parameters["gmInput"] = input;
                using var output = instance.InvokeMethod(method, parameters, null);
                return output?["gmOutput"] is { } value ? Convert.ToUInt64(value) : null;
            }
            catch (Exception exception)
            {
                Logger.Error($"Acer WMI {method} failed", exception);
                return null;
            }
        }
    }

    private ManagementObject? Instance()
    {
        if (_probed)
        {
            return _instance;
        }

        _probed = true;

        try
        {
            using var searcher = new ManagementObjectSearcher(Scope, $"SELECT * FROM {ClassName}");
            _instance = searcher.Get().Cast<ManagementObject>().FirstOrDefault();
        }
        catch (Exception exception)
        {
            Logger.Error("Acer gaming WMI is not reachable", exception);
            _instance = null;
        }

        return _instance;
    }
}
