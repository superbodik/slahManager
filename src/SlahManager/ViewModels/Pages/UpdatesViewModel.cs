using System.Collections.ObjectModel;
using System.Globalization;
using SlahManager.Infrastructure;
using SlahManager.Localization;
using SlahManager.Models.Hardware;
using SlahManager.Models.Updates;
using SlahManager.Services.Boost;
using SlahManager.Services.Platform;
using SlahManager.Services.Tweaks;
using SlahManager.Services.Updates;
using SlahManager.ViewModels.Base;
using SlahManager.ViewModels.Items;

namespace SlahManager.ViewModels.Pages;

public sealed class UpdatesViewModel : PageViewModel
{
    private static readonly TimeSpan CheckTimeout = TimeSpan.FromSeconds(30);

    private readonly UpdateClient _client;
    private readonly AppUpdater _updater;
    private readonly AppLifetime _lifetime;
    private readonly GameBoostService _boost;
    private readonly TweakEngine _engine;
    private readonly RequirementEvaluator _requirements;
    private readonly RestorePointGuard _restorePoints;
    private readonly HardwareProfile _hardware;
    private UpdateManifest? _manifest;
    private UpdateCheckState _state = UpdateCheckState.Idle;
    private double _progress;
    private DateTime? _lastChecked;

    public UpdatesViewModel(
        UpdateClient client,
        AppUpdater updater,
        AppLifetime lifetime,
        GameBoostService boost,
        TweakEngine engine,
        RequirementEvaluator requirements,
        RestorePointGuard restorePoints,
        HardwareProfile hardware)
        : base("nav.updates")
    {
        _client = client;
        _updater = updater;
        _lifetime = lifetime;
        _boost = boost;
        _engine = engine;
        _requirements = requirements;
        _restorePoints = restorePoints;
        _hardware = hardware;
        CheckCommand = new AsyncRelayCommand(CheckAsync, () => !IsBusy);
        InstallCommand = new AsyncRelayCommand(InstallAsync, () => HasAppUpdate && !IsBusy);
    }

    public AsyncRelayCommand CheckCommand { get; }

    public AsyncRelayCommand InstallCommand { get; }

    public ObservableCollection<TweakItemViewModel> Patches { get; } = [];

    public string CurrentVersion => AppUpdater.CurrentVersion.ToString(3);

    public string LatestVersion => _manifest?.App?.Version ?? CurrentVersion;

    public bool HasAppUpdate => _manifest?.App is { } release && AppUpdater.IsNewer(release);

    public string AppNotes => _manifest?.App?.Notes.GetValueOrDefault(Text.Language.Code())
        ?? _manifest?.App?.Notes.GetValueOrDefault("en")
        ?? string.Empty;

    public bool HasAppNotes => HasAppUpdate && AppNotes.Length > 0;

    public bool HasPatches => Patches.Count > 0;

    public bool HasNoPatches => !HasPatches;

    public string PatchesSummary => Text.Format(
        "tweak.applied.summary",
        Patches.Count(item => item.IsAvailable && item.IsApplied),
        Patches.Count(item => item.IsAvailable));

    public bool IsBusy => _state is UpdateCheckState.Checking or UpdateCheckState.Downloading;

    public bool IsDownloading => _state == UpdateCheckState.Downloading;

    public double Progress
    {
        get => _progress;
        private set => SetProperty(ref _progress, value);
    }

    public string StatusText => _state switch
    {
        UpdateCheckState.Available => Text.Format("updates.state.available", LatestVersion),
        UpdateCheckState.Downloading => Text.Format("updates.state.downloading", (int)(Progress * 100)),
        _ => Text.Get($"updates.state.{_state.ToString().ToLowerInvariant()}")
    };

    public bool IsProblem => _state is UpdateCheckState.Failed or UpdateCheckState.Untrusted or UpdateCheckState.GameRunning;

    public string LastCheckedText => _lastChecked is { } time
        ? Text.Format("updates.lastChecked", time.ToLocalTime().ToString("g", CultureInfo.CurrentCulture))
        : string.Empty;

    public async Task InitializeAsync()
    {
        var cached = await Task.Run(_client.LoadCached);
        if (cached is not null)
        {
            await UseManifestAsync(cached);
        }

        await CheckAsync();
    }

    private async Task CheckAsync()
    {
        SetState(UpdateCheckState.Checking);

        try
        {
            using var timeout = new CancellationTokenSource(CheckTimeout);
            var manifest = await _client.FetchAsync(timeout.Token);
            _lastChecked = DateTime.UtcNow;
            await UseManifestAsync(manifest);
            SetState(HasAppUpdate ? UpdateCheckState.Available : UpdateCheckState.UpToDate);
        }
        catch (UntrustedUpdateException exception)
        {
            Logger.Error("Update check rejected", exception);
            SetState(UpdateCheckState.Untrusted);
        }
        catch (Exception exception)
        {
            Logger.Error("Update check failed", exception);
            SetState(HasAppUpdate ? UpdateCheckState.Available : UpdateCheckState.Failed);
        }
    }

    private async Task InstallAsync()
    {
        if (_manifest?.App is not { } release || !AppUpdater.IsNewer(release))
        {
            return;
        }

        if (_boost.State.Games.Count > 0)
        {
            SetState(UpdateCheckState.GameRunning);
            return;
        }

        Progress = 0;
        SetState(UpdateCheckState.Downloading);

        try
        {
            var progress = new Progress<double>(value =>
            {
                Progress = value;
                OnPropertyChanged(nameof(StatusText));
            });

            var downloaded = await _updater.DownloadAsync(release, progress);
            var installed = await Task.Run(() => AppUpdater.Install(downloaded));
            _lifetime.RequestRestart(installed);
        }
        catch (UntrustedUpdateException exception)
        {
            Logger.Error("Downloaded update rejected", exception);
            SetState(UpdateCheckState.Untrusted);
        }
        catch (Exception exception)
        {
            Logger.Error("Update install failed", exception);
            SetState(UpdateCheckState.Failed);
        }
    }

    private async Task UseManifestAsync(UpdateManifest manifest)
    {
        _manifest = manifest;

        var known = Patches.Select(item => item.Definition.Id).ToHashSet(StringComparer.OrdinalIgnoreCase);
        var incoming = manifest.Patches.Select(patch => patch.Id).ToHashSet(StringComparer.OrdinalIgnoreCase);

        if (!known.SetEquals(incoming))
        {
            Patches.Clear();
            foreach (var patch in manifest.Patches)
            {
                var item = new TweakItemViewModel(patch, _requirements.Evaluate(patch.Requirements, _hardware), _engine, _restorePoints);
                item.StateChanged += (_, _) => OnPropertyChanged(nameof(PatchesSummary));
                Patches.Add(item);
            }

            await Task.WhenAll(Patches.Select(item => item.RefreshAsync()));
        }

        Badge = HasAppUpdate ? "1" : string.Empty;
        OnPropertyChanged(string.Empty);
    }

    private void SetState(UpdateCheckState state)
    {
        _state = state;
        OnPropertyChanged(nameof(StatusText));
        OnPropertyChanged(nameof(IsBusy));
        OnPropertyChanged(nameof(IsDownloading));
        OnPropertyChanged(nameof(IsProblem));
        OnPropertyChanged(nameof(LastCheckedText));
        OnPropertyChanged(nameof(HasAppUpdate));
        OnPropertyChanged(nameof(HasAppNotes));
    }
}
