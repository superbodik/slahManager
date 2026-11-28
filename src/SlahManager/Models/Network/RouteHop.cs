using System.Net;

namespace SlahManager.Models.Network;

public sealed record RouteHop(int Number, IPAddress? Address, HopZone Zone, PingStats? Stats);
