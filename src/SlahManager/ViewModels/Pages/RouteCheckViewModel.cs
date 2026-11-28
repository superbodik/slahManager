using System.Collections.ObjectModel;
using System.Globalization;
using SlahManager.Infrastructure;
using SlahManager.Models.Network;
using SlahManager.Services.Network;
using SlahManager.ViewModels.Base;
using SlahManager.ViewModels.Items;

namespace SlahManager.ViewModels.Pages;

public sealed class RouteCheckViewModel : LocalizedObject
{
    private readonly ValveRelayDirectory _relays;
    private readonly RouteTracer _tracer;
    private Func<string> _status = static () => string.Empty;
    private RouteReport? _report;
    private bool _isRunning;
    private bool _failed;

    public RouteCheckViewModel(ValveRelayDirectory relays, RouteTracer tracer)
    {
        _relays = relays;
        _tracer = tracer;
        RunCommand = new AsyncRelayCommand(RunAsync, () => !_isRunning);
    }

    public AsyncRelayCommand RunCommand { get; }

    public ObservableCollection<RegionRowViewModel> Regions { get; } = [];

    public ObservableCollection<HopRowViewModel> Hops { get; } = [];

    public bool IsRunning
    {
        get => _isRunning;
        private set
        {
            if (SetProperty(ref _isRunning, value))
            {
                OnPropertyChanged(nameof(ButtonLabel));
            }
        }
    }

    public string ButtonLabel => Text.Get(IsRunning ? "ping.running" : "route.run");

    public string StatusText => _status();

    public bool HasStatus => StatusText.Length > 0;

    public bool HasRegions => Regions.Count > 0;

    public bool HasReport => _report is not null;

    public string HopsLabel => _report is null ? string.Empty : Text.Format("route.hops.label", _report.Target.Name.ToUpperInvariant());

    public string VerdictTitle => _report is null ? string.Empty : Text.Get($"route.verdict.{VerdictKey}.title");

    public string VerdictText => _report is null ? string.Empty : Text.Format($"route.verdict.{VerdictKey}.text", _report.ProblemHop ?? 0);

    public bool IsProblem => _report is { Verdict: not RouteVerdict.Clean };

    public bool Failed => _failed;

    private string VerdictKey => _report?.Verdict.ToString().ToLowerInvariant() ?? string.Empty;

    private async Task RunAsync()
    {
        IsRunning = true;
        _failed = false;
        _report = null;
        Regions.Clear();
        Hops.Clear();
        Refresh();

        try
        {
            SetStatus(() => Text.Get("route.step.regions"));
            var ranked = await _relays.RankAsync();
            var best = ranked.FirstOrDefault(result => result.Stats.Reachable);

            foreach (var result in ranked)
            {
                Regions.Add(new RegionRowViewModel(
                    result.Region.Name,
                    FormatPing(result.Stats),
                    FormatLoss(result.Stats),
                    ReferenceEquals(result, best)));
            }

            Refresh();

            if (best is null)
            {
                _failed = true;
                SetStatus(() => Text.Get("route.failed"));
                return;
            }

            SetStatus(() => Text.Format("route.step.trace", best.Region.Name));
            _report = await _tracer.TraceAsync(best.Region);

            foreach (var hop in _report.Hops)
            {
                Hops.Add(new HopRowViewModel(
                    hop.Number.ToString("00", CultureInfo.InvariantCulture),
                    hop.Address?.ToString() ?? "*",
                    Text.Get($"route.zone.{hop.Zone.ToString().ToLowerInvariant()}"),
                    hop.Stats is null ? "-" : FormatPing(hop.Stats),
                    hop.Stats is null ? "-" : FormatLoss(hop.Stats),
                    hop.Number == _report.ProblemHop));
            }

            SetStatus(static () => string.Empty);
        }
        catch (Exception exception)
        {
            Logger.Error("Route check failed", exception);
            _failed = true;
            SetStatus(() => Text.Get("route.failed"));
        }
        finally
        {
            IsRunning = false;
            Refresh();
        }
    }

    private static string FormatPing(PingStats stats) => stats.AverageMilliseconds is { } average
        ? Text.Format("route.ms", average.ToString("0", CultureInfo.CurrentCulture))
        : Text.Get("route.noReply");

    private static string FormatLoss(PingStats stats) => Text.Format("route.loss", stats.LossPercent.ToString("0", CultureInfo.CurrentCulture));

    private void SetStatus(Func<string> status)
    {
        _status = status;
        OnPropertyChanged(nameof(StatusText));
        OnPropertyChanged(nameof(HasStatus));
    }

    private void Refresh()
    {
        OnPropertyChanged(nameof(HasRegions));
        OnPropertyChanged(nameof(HasReport));
        OnPropertyChanged(nameof(HopsLabel));
        OnPropertyChanged(nameof(VerdictTitle));
        OnPropertyChanged(nameof(VerdictText));
        OnPropertyChanged(nameof(IsProblem));
        OnPropertyChanged(nameof(Failed));
    }
}
