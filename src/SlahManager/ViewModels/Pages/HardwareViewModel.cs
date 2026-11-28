using System.Collections.ObjectModel;
using System.Globalization;
using System.Windows;
using System.Windows.Threading;
using SlahManager.Infrastructure;
using SlahManager.Models.Hardware;
using SlahManager.Services.Hardware;
using SlahManager.Services.Platform;
using SlahManager.ViewModels.Items;

namespace SlahManager.ViewModels.Pages;

public sealed class HardwareViewModel : PageViewModel
{
    private static readonly TimeSpan Interval = TimeSpan.FromSeconds(2);

    private readonly TelemetryReader _reader;
    private readonly AcerGaming _acer;
    private readonly HardwareProfile _hardware;
    private readonly DispatcherTimer _timer;
    private Telemetry? _telemetry;
    private bool _reading;
    private bool _profilesLoaded;
    private bool _hasAcer;
    private ThermalProfile? _profile;
    private Func<string> _profileStatus = static () => string.Empty;

    public HardwareViewModel(TelemetryReader reader, AcerGaming acer, HardwareProfile hardware)
        : base("nav.hardware")
    {
        _reader = reader;
        _acer = acer;
        _hardware = hardware;
        _timer = new DispatcherTimer { Interval = Interval };
        _timer.Tick += async (_, _) => await ReadAsync();
    }

    public ObservableCollection<ChoiceOption> Profiles { get; } = [];

    public string CpuName => _hardware.Cpu.Name;

    public string GpuName => _hardware.PrimaryGpu?.Name ?? string.Empty;

    public string CpuLoad => Percent(_telemetry?.CpuLoadPercent);

    public string CpuTemperature => Degrees(_telemetry?.CpuTemperature);

    public string CpuFan => Rpm(_telemetry?.CpuFanRpm);

    public string GpuTemperature => Degrees(_telemetry?.GpuTemperature);

    public string GpuLoad => Percent(_telemetry?.GpuLoadPercent);

    public string GpuPower => _telemetry?.GpuPowerWatts is { } watts
        ? Text.Format("hardware.watts", watts.ToString("0.0", CultureInfo.CurrentCulture))
        : Dash;

    public string GpuFan => Rpm(_telemetry?.GpuFanRpm);

    public string Memory => _telemetry is null
        ? Dash
        : Text.Format("hardware.memory.value",
            _telemetry.RamUsedGigabytes.ToString("0.0", CultureInfo.CurrentCulture),
            _telemetry.RamTotalGigabytes.ToString("0.0", CultureInfo.CurrentCulture));

    public string Power => _telemetry is null
        ? Dash
        : _telemetry.OnBattery
            ? Text.Format("hardware.power.battery", _telemetry.BatteryPercent?.ToString(CultureInfo.CurrentCulture) ?? "?")
            : Text.Get("hardware.power.ac");

    public bool HasProfiles => Profiles.Count > 0;

    public bool ShowAdminNote => !ElevationService.IsElevated;

    public bool ShowNoAcerNote => ElevationService.IsElevated && _profilesLoaded && !_hasAcer;

    public string ProfileStatus => _profileStatus();

    public bool HasProfileStatus => ProfileStatus.Length > 0;

    private static string Dash => "—";

    public override void OnShown()
    {
        _timer.Start();
        _ = ReadAsync();
        if (!_profilesLoaded)
        {
            _ = LoadProfilesAsync();
        }
    }

    public override void OnHidden() => _timer.Stop();

    private async Task ReadAsync()
    {
        if (_reading || !WindowVisible())
        {
            return;
        }

        _reading = true;
        try
        {
            _telemetry = await Task.Run(_reader.Read);
            OnPropertyChanged(string.Empty);
        }
        catch (Exception exception)
        {
            Logger.Error("Telemetry read failed", exception);
        }
        finally
        {
            _reading = false;
        }
    }

    private async Task LoadProfilesAsync()
    {
        if (!ElevationService.IsElevated)
        {
            _profilesLoaded = true;
            OnPropertyChanged(nameof(ShowNoAcerNote));
            return;
        }

        var (available, supported, current) = await Task.Run(() =>
        {
            var reachable = _acer.IsAvailable;
            return reachable
                ? (true, _acer.SupportedProfiles(), _acer.CurrentProfile())
                : (false, (IReadOnlyList<ThermalProfile>)[], (ThermalProfile?)null);
        });

        _hasAcer = available;
        _profile = current;
        _profilesLoaded = true;

        Profiles.Clear();
        foreach (var profile in supported)
        {
            Profiles.Add(new ChoiceOption(
                (int)profile,
                Text.Get($"hardware.profile.{profile.ToString().ToLowerInvariant()}"),
                profile == current,
                value => _ = SelectProfileAsync((ThermalProfile)value)));
        }

        OnPropertyChanged(nameof(HasProfiles));
        OnPropertyChanged(nameof(ShowNoAcerNote));
    }

    private async Task SelectProfileAsync(ThermalProfile profile)
    {
        if (profile == _profile)
        {
            return;
        }

        var accepted = await Task.Run(() => _acer.SetProfile(profile));
        if (accepted)
        {
            _profile = profile;
            SetProfileStatus(() => Text.Format("hardware.profile.applied", Text.Get($"hardware.profile.{profile.ToString().ToLowerInvariant()}")));
        }
        else
        {
            SetProfileStatus(() => Text.Get("hardware.profile.refused"));
        }

        foreach (var option in Profiles)
        {
            option.Sync(_profile is { } active ? (int)active : -1);
        }
    }

    private void SetProfileStatus(Func<string> status)
    {
        _profileStatus = status;
        OnPropertyChanged(nameof(ProfileStatus));
        OnPropertyChanged(nameof(HasProfileStatus));
    }

    private static bool WindowVisible()
    {
        var window = Application.Current?.MainWindow;
        return window is { IsVisible: true } && window.WindowState != WindowState.Minimized;
    }

    private static string Percent(double? value) =>
        value is { } number ? Text.Format("hardware.percent", number.ToString("0", CultureInfo.CurrentCulture)) : Dash;

    private static string Degrees(int? value) =>
        value is { } number ? Text.Format("hardware.degrees", number) : Dash;

    private static string Rpm(int? value) =>
        value is { } number ? Text.Format("hardware.rpm", number) : Dash;
}
