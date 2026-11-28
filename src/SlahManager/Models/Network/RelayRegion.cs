using System.Net;

namespace SlahManager.Models.Network;

public sealed record RelayRegion(string Code, string Name, IPAddress Address);
