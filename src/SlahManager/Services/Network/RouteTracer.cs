using System.Net;
using System.Net.NetworkInformation;
using System.Net.Sockets;
using SlahManager.Models.Network;

namespace SlahManager.Services.Network;

public sealed class RouteTracer
{
    private const int MaxHops = 30;
    private const int Attempts = 2;
    private const int TimeoutMilliseconds = 1000;
    private const int Samples = 20;
    private const int ProviderHops = 2;

    private static readonly byte[] Payload = new byte[32];

    public async Task<RouteReport> TraceAsync(RelayRegion target, CancellationToken cancellation = default)
    {
        var path = await DiscoverAsync(target.Address, cancellation);

        var stats = await Task.WhenAll(path.Select((address, index) => address is null
            ? Task.FromResult<PingStats?>(null)
            : MeasureAsync(target.Address, index + 1, address, index == path.Count - 1 || (index == 0 && IsLocal(address)), cancellation)));

        var hops = Classify(path, stats);
        var (verdict, problem) = RouteAnalyzer.Judge(hops);
        return new RouteReport(target, hops, verdict, problem);
    }

    private static async Task<PingStats?> MeasureAsync(IPAddress destination, int ttl, IPAddress hop, bool direct, CancellationToken cancellation) =>
        direct
            ? await PingSampler.MeasureAsync(hop, Samples, cancellation)
            : await PingSampler.MeasureHopAsync(destination, ttl, hop.ToString(), Samples, cancellation);

    private static async Task<IReadOnlyList<IPAddress?>> DiscoverAsync(IPAddress target, CancellationToken cancellation)
    {
        using var ping = new Ping();
        var path = new List<IPAddress?>();

        for (var ttl = 1; ttl <= MaxHops; ttl++)
        {
            IPAddress? hop = null;
            var reached = false;

            for (var attempt = 0; attempt < Attempts && hop is null; attempt++)
            {
                cancellation.ThrowIfCancellationRequested();

                try
                {
                    var reply = await ping.SendPingAsync(target, TimeoutMilliseconds, Payload, new PingOptions(ttl, true));
                    if (reply.Status is IPStatus.TtlExpired or IPStatus.Success)
                    {
                        hop = reply.Address;
                        reached = reply.Status == IPStatus.Success;
                    }
                }
                catch (PingException)
                {
                }
            }

            path.Add(hop);

            if (reached)
            {
                break;
            }
        }

        while (path.Count > 0 && path[^1] is null)
        {
            path.RemoveAt(path.Count - 1);
        }

        return path;
    }

    private static IReadOnlyList<RouteHop> Classify(IReadOnlyList<IPAddress?> path, IReadOnlyList<PingStats?> stats)
    {
        var hops = new List<RouteHop>();
        var publicSeen = 0;

        for (var index = 0; index < path.Count; index++)
        {
            var address = path[index];
            HopZone zone;

            if (address is null)
            {
                zone = HopZone.Silent;
            }
            else if (index == 0 && IsLocal(address))
            {
                zone = HopZone.Home;
            }
            else
            {
                if (!IsLocal(address) && !IsCarrierGrade(address))
                {
                    publicSeen++;
                }

                zone = IsLocal(address) || IsCarrierGrade(address) || publicSeen <= ProviderHops
                    ? HopZone.Provider
                    : HopZone.Internet;
            }

            hops.Add(new RouteHop(index + 1, address, zone, stats[index]));
        }

        return hops;
    }

    private static bool IsLocal(IPAddress address)
    {
        if (address.AddressFamily != AddressFamily.InterNetwork)
        {
            return false;
        }

        var bytes = address.GetAddressBytes();
        return bytes[0] == 10
            || (bytes[0] == 172 && bytes[1] >= 16 && bytes[1] <= 31)
            || (bytes[0] == 192 && bytes[1] == 168);
    }

    private static bool IsCarrierGrade(IPAddress address)
    {
        var bytes = address.GetAddressBytes();
        return address.AddressFamily == AddressFamily.InterNetwork && bytes[0] == 100 && bytes[1] >= 64 && bytes[1] <= 127;
    }
}
