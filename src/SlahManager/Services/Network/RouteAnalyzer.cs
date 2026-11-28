using SlahManager.Models.Network;

namespace SlahManager.Services.Network;

public static class RouteAnalyzer
{
    private const double LossThreshold = 3;
    private const double HomeJitterLimit = 8;
    private const double HomeLatencyLimit = 15;

    public static (RouteVerdict Verdict, int? ProblemHop) Judge(IReadOnlyList<RouteHop> hops)
    {
        var destination = hops.LastOrDefault(hop => hop.Stats is not null);
        if (destination?.Stats is not { Reachable: true } final)
        {
            return (RouteVerdict.Unreachable, null);
        }

        var home = hops.FirstOrDefault(hop => hop.Zone == HopZone.Home);
        if (home?.Stats is { Reachable: true } local &&
            ((local.LossPercent >= LossThreshold && final.LossPercent >= LossThreshold) ||
             local.JitterMilliseconds > HomeJitterLimit ||
             local.AverageMilliseconds > HomeLatencyLimit))
        {
            return (RouteVerdict.Home, home.Number);
        }

        if (final.LossPercent < LossThreshold)
        {
            return (RouteVerdict.Clean, null);
        }

        var measured = hops.Where(hop => hop.Stats is not null).ToList();
        for (var index = 0; index < measured.Count; index++)
        {
            var persistent = measured.Skip(index).All(hop => hop.Stats!.LossPercent >= LossThreshold);
            if (!persistent)
            {
                continue;
            }

            var origin = measured[index];
            var verdict = origin.Zone switch
            {
                HopZone.Home => RouteVerdict.Home,
                HopZone.Provider => RouteVerdict.Provider,
                _ => RouteVerdict.Internet
            };

            return (verdict, origin.Number);
        }

        return (RouteVerdict.Internet, destination.Number);
    }
}
