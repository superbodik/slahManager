using System.Collections.ObjectModel;
using System.Windows.Input;
using SlahManager.Models.Tweaks;
using SlahManager.Models.Welcome;
using SlahManager.Services;
using SlahManager.Services.Platform;
using SlahManager.ViewModels.Base;
using SlahManager.ViewModels.Items;
using SlahManager.ViewModels.Pages;

namespace SlahManager.ViewModels;

public sealed class MainViewModel : LocalizedObject
{
    private const int MaxParallelChecks = 4;

    private readonly AppServices _services;
    private readonly FirstRunPlan? _firstRun;
    private PageViewModel? _currentPage;
    private bool _isLoading = true;

    public MainViewModel(AppServices services, FirstRunPlan? firstRun = null)
    {
        _services = services;
        _firstRun = firstRun;
        RestartElevatedCommand = new RelayCommand(ElevationService.RestartElevated);
    }

    public ObservableCollection<PageViewModel> Pages { get; } = [];

    public ICommand RestartElevatedCommand { get; }

    public bool ShowElevationNotice => !ElevationService.IsElevated;

    public string PrivilegeLabel => Text.Get(ElevationService.IsElevated ? "privilege.admin" : "privilege.user");

    public string MachineName => Environment.MachineName.ToUpperInvariant();

    public string Version { get; } =
        System.Reflection.Assembly.GetEntryAssembly()?.GetName().Version?.ToString(3) ?? string.Empty;

    public PageViewModel? CurrentPage
    {
        get => _currentPage;
        set
        {
            var previous = _currentPage;
            if (SetProperty(ref _currentPage, value))
            {
                previous?.OnHidden();
                value?.OnShown();
            }
        }
    }

    public bool IsLoading
    {
        get => _isLoading;
        private set
        {
            if (SetProperty(ref _isLoading, value))
            {
                OnPropertyChanged(nameof(IsReady));
            }
        }
    }

    public bool IsReady => !IsLoading;

    public async Task InitializeAsync()
    {
        var hardware = await Task.Run(() => _services.Scanner.Scan());
        var profile = _services.Profiles.Detect(hardware);

        var items = _services.Catalog.Tweaks
            .Select(tweak => new TweakItemViewModel(
                tweak,
                _services.Requirements.Evaluate(tweak.Requirements, hardware),
                _services.Engine,
                _services.RestorePointGuard))
            .ToList();

        var dashboard = new DashboardViewModel(
            hardware,
            profile,
            items,
            _services.Activation,
            _services.RestorePoints,
            _services.RestorePointGuard);

        Pages.Add(dashboard);

        Pages.Add(new GameBoostViewModel(
            _services.Settings,
            _services.Boost,
            items,
            _services.RestorePointGuard,
            _services.Ping,
            _services.Vibrance,
            new RouteCheckViewModel(_services.Relays, _services.Tracer)));

        foreach (var descriptor in CategoryDescriptors.All)
        {
            var group = items.Where(item => item.Definition.Category == descriptor.Category).ToList();
            if (group.Count > 0)
            {
                Pages.Add(new TweakPageViewModel(descriptor, group));
            }
        }

        Pages.Add(new HardwareViewModel(_services.Telemetry, _services.Acer, hardware));

        var driversPage = new DriversViewModel(_services.WindowsUpdate, _services.Boost, hardware);

        Pages.Add(driversPage);

        var updatesPage = new UpdatesViewModel(
            _services.Updates,
            _services.Updater,
            _services.Lifetime,
            _services.Boost,
            _services.Engine,
            _services.Requirements,
            _services.RestorePointGuard,
            hardware);

        Pages.Add(updatesPage);

        var settingsPage = new SettingsViewModel(
            _services.Settings,
            _services.Engine,
            items,
            _services.Dialogs,
            _services.Shell,
            _services.Startup);

        Pages.Add(settingsPage);

        CurrentPage = dashboard;
        IsLoading = false;

        await Task.WhenAll(
            dashboard.LoadActivationAsync(),
            settingsPage.LoadStartupAsync(),
            updatesPage.InitializeAsync(),
            RefreshAsync(items));

        if (_firstRun is not null)
        {
            await RunFirstSetupAsync(_firstRun, dashboard, settingsPage, driversPage);
        }
    }

    private async Task RunFirstSetupAsync(FirstRunPlan plan, DashboardViewModel dashboard, SettingsViewModel settingsPage, DriversViewModel driversPage)
    {
        Infrastructure.Logger.Info($"First run setup started: {plan}");

        if (plan.ApplyRecommended)
        {
            await dashboard.ApplyRecommendedNowAsync();
        }

        if (plan.EnableGameBoost)
        {
            _services.Settings.GameBoostEnabled = true;
            _services.Settings.BoostTimerResolution = true;
            _services.Settings.BoostProcessPriority = true;
            _services.Settings.BoostCpuPower = true;
            _services.Settings.BoostPauseWifiScan = true;
            _services.Settings.BoostLimitTraffic = true;
            _services.Settings.BoostCleanMemory = true;
        }

        if (plan.EnableStartup)
        {
            var startup = await _services.Startup.SetEnabledAsync(true);
            if (startup.Success)
            {
                await settingsPage.LoadStartupAsync();
            }

            Infrastructure.Logger.Info($"First run startup task: {startup.Success}");
        }

        if (plan.InstallDrivers)
        {
            await driversPage.InstallDriversForThisPcAsync();
        }

        Infrastructure.Logger.Info("First run setup finished");
    }

    private static async Task RefreshAsync(IEnumerable<TweakItemViewModel> items)
    {
        using var gate = new SemaphoreSlim(MaxParallelChecks);

        await Task.WhenAll(items.Select(async item =>
        {
            await gate.WaitAsync();
            try
            {
                await item.RefreshAsync();
            }
            finally
            {
                gate.Release();
            }
        }));
    }
}
