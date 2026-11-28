using System.Collections.ObjectModel;
using System.Globalization;
using SlahManager.Infrastructure;
using SlahManager.Models.WindowsUpdate;
using SlahManager.Services.Boost;
using SlahManager.Services.Platform;
using SlahManager.Services.WindowsUpdate;
using SlahManager.ViewModels.Base;
using SlahManager.ViewModels.Items;

namespace SlahManager.ViewModels.Pages;

public sealed class UpdateListViewModel : LocalizedObject
{
    private readonly WindowsUpdateClient _client;
    private readonly GameBoostService _boost;
    private readonly string _prefix;
    private Func<string> _status = static () => string.Empty;
    private bool _isBusy;
    private bool _searched;
    private bool _isProblem;

    public UpdateListViewModel(UpdateKind kind, WindowsUpdateClient client, GameBoostService boost)
    {
        Kind = kind;
        _client = client;
        _boost = boost;
        _prefix = kind == UpdateKind.Drivers ? "drivers" : "winupdate";
        SearchCommand = new AsyncRelayCommand(SearchAsync, () => !IsBusy);
        InstallCommand = new AsyncRelayCommand(InstallSelectedAsync, () => !IsBusy && Items.Any(item => item.IsSelected));
    }

    public event EventHandler? Changed;

    public UpdateKind Kind { get; }

    public AsyncRelayCommand SearchCommand { get; }

    public AsyncRelayCommand InstallCommand { get; }

    public ObservableCollection<UpdateRowViewModel> Items { get; } = [];

    public string Title => Text.Get($"{_prefix}.title");

    public string Description => Text.Get($"{_prefix}.description");

    public string EmptyText => Text.Get($"{_prefix}.empty");

    public string SearchLabel => Text.Get(IsBusy ? "updates.working" : "updates.search");

    public string InstallLabel => Text.Format("updates.installSelected", Items.Count(item => item.IsSelected));

    public string StatusText => _status();

    public bool HasStatus => StatusText.Length > 0;

    public bool IsProblem => _isProblem;

    public bool HasItems => Items.Count > 0;

    public bool IsEmpty => _searched && !IsBusy && Items.Count == 0 && !_isProblem;

    public bool IsBusy
    {
        get => _isBusy;
        private set
        {
            if (SetProperty(ref _isBusy, value))
            {
                OnPropertyChanged(nameof(SearchLabel));
                OnPropertyChanged(nameof(IsEmpty));
            }
        }
    }

    public async Task SearchAsync()
    {
        IsBusy = true;
        SetStatus(() => Text.Get("updates.searching"), false);
        Items.Clear();

        try
        {
            var found = await _client.SearchAsync(Kind);
            foreach (var item in found)
            {
                var row = new UpdateRowViewModel(item, Describe(item));
                row.PropertyChanged += (_, _) => OnPropertyChanged(nameof(InstallLabel));
                Items.Add(row);
            }

            _searched = true;
            SetStatus(static () => string.Empty, false);
        }
        catch (Exception exception)
        {
            Logger.Error($"Windows Update search for {Kind} failed", exception);
            var failure = WindowsUpdateClient.Classify(exception);
            SetStatus(() => Text.Get($"updates.failure.{failure.ToString().ToLowerInvariant()}"), true);
        }
        finally
        {
            IsBusy = false;
            Refresh();
        }
    }

    public async Task<InstallOutcome?> InstallAllAsync()
    {
        foreach (var item in Items)
        {
            item.IsSelected = true;
        }

        return await InstallAsync();
    }

    private async Task InstallSelectedAsync() => await InstallAsync();

    private async Task<InstallOutcome?> InstallAsync()
    {
        var selected = Items.Where(item => item.IsSelected).Select(item => item.Item).ToList();
        if (selected.Count == 0)
        {
            return null;
        }

        if (_boost.State.Games.Count > 0)
        {
            SetStatus(() => Text.Get("updates.state.gamerunning"), true);
            return null;
        }

        if (!ElevationService.IsElevated)
        {
            SetStatus(() => Text.Get("updates.failure.notelevated"), true);
            return null;
        }

        IsBusy = true;

        try
        {
            var stage = new Progress<int>(value => SetStatus(
                () => Text.Format(value == 0 ? "updates.downloading" : "updates.installing", selected.Count), false));

            var outcome = await _client.InstallAsync(selected, stage);
            SetStatus(() => Text.Format(
                outcome.RebootRequired ? "updates.done.reboot" : "updates.done",
                outcome.Installed,
                outcome.Failed), outcome.Failed > 0);

            var installedIds = selected.Select(item => item.Id).ToHashSet();
            foreach (var row in Items.Where(row => installedIds.Contains(row.Item.Id)).ToList())
            {
                Items.Remove(row);
            }

            return outcome;
        }
        catch (Exception exception)
        {
            Logger.Error($"Windows Update install for {Kind} failed", exception);
            var failure = WindowsUpdateClient.Classify(exception);
            SetStatus(() => Text.Get($"updates.failure.{failure.ToString().ToLowerInvariant()}"), true);
            return null;
        }
        finally
        {
            IsBusy = false;
            Refresh();
        }
    }

    private string Describe(WindowsUpdateItem item)
    {
        var parts = new List<string>();
        if (item.Category.Length > 0)
        {
            parts.Add(Kind == UpdateKind.Drivers
                ? Text.TryGet($"drivers.class.{item.Category.ToLowerInvariant()}") ?? item.Category
                : item.Category);
        }

        if (item.Version.Length > 0)
        {
            parts.Add(item.Version);
        }

        if (item.SizeBytes > 0)
        {
            parts.Add(Text.Format("updates.size", (item.SizeBytes / 1048576.0).ToString("0.0", CultureInfo.CurrentCulture)));
        }

        if (item.IsSecurity)
        {
            parts.Add(Text.Get("updates.security"));
        }

        return string.Join("  ·  ", parts).ToUpperInvariant();
    }

    private void SetStatus(Func<string> status, bool problem)
    {
        _status = status;
        _isProblem = problem;
        OnPropertyChanged(nameof(StatusText));
        OnPropertyChanged(nameof(HasStatus));
        OnPropertyChanged(nameof(IsProblem));
    }

    private void Refresh()
    {
        OnPropertyChanged(nameof(HasItems));
        OnPropertyChanged(nameof(IsEmpty));
        OnPropertyChanged(nameof(InstallLabel));
        Changed?.Invoke(this, EventArgs.Empty);
    }
}
