namespace SlahManager.Models.Network;

public sealed record RouteReport(RelayRegion Target, IReadOnlyList<RouteHop> Hops, RouteVerdict Verdict, int? ProblemHop);
