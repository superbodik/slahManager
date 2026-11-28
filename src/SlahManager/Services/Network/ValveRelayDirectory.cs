using System.Net;
using System.Net.Http;
using System.Net.Sockets;
using System.Text.Json;
using SlahManager.Models.Network;

namespace SlahManager.Services.Network;

public sealed class ValveRelayDirectory
{
    private const string ConfigUrl = "https://api.steampowered.com/ISteamApps/GetSDRConfig/v1/?appid=730";
    private const int QuickSamples = 2;
    private const int FullSamples = 15;
    private const int Shortlist = 5;
    private const int Parallel = 8;

    private readonly HttpClient _http;
    private IReadOnlyList<RelayRegion>? _regions;

    public ValveRelayDirectory(HttpClient http)
    {
        _http = http;
    }

    public async Task<IReadOnlyList<RegionPing>> RankAsync(CancellationToken cancellation = default)
    {
        var regions = _regions ??= await LoadAsync(cancellation);

        var quick = await MeasureAllAsync(regions, QuickSamples, cancellation);
        var shortlist = quick
            .Where(result => result.Stats.Reachable)
            .OrderBy(result => result.Stats.AverageMilliseconds)
            .Take(Shortlist)
            .Select(result => result.Region)
            .ToList();

        var full = await MeasureAllAsync(shortlist, FullSamples, cancellation);
        return full
            .OrderBy(result => result.Stats.Reachable ? 0 : 1)
            .ThenBy(result => result.Stats.AverageMilliseconds)
            .ToList();
    }

    private async Task<IReadOnlyList<RelayRegion>> LoadAsync(CancellationToken cancellation)
    {
        await using var stream = await _http.GetStreamAsync(ConfigUrl, cancellation);
        using var document = await JsonDocument.ParseAsync(stream, cancellationToken: cancellation);

        var regions = new List<RelayRegion>();
        foreach (var pop in document.RootElement.GetProperty("pops").EnumerateObject())
        {
            if (!pop.Value.TryGetProperty("relays", out var relays))
            {
                continue;
            }

            var address = relays.EnumerateArray()
                .Select(relay => relay.TryGetProperty("ipv4", out var ip) ? ip.GetString() : null)
                .Select(text => IPAddress.TryParse(text, out var parsed) ? parsed : null)
                .FirstOrDefault(parsed => parsed?.AddressFamily == AddressFamily.InterNetwork);

            if (address is null)
            {
                continue;
            }

            var name = pop.Value.TryGetProperty("desc", out var desc) ? desc.GetString() ?? pop.Name : pop.Name;
            regions.Add(new RelayRegion(pop.Name, name, address));
        }

        return regions;
    }

    private static async Task<IReadOnlyList<RegionPing>> MeasureAllAsync(IEnumerable<RelayRegion> regions, int samples, CancellationToken cancellation)
    {
        using var gate = new SemaphoreSlim(Parallel);

        return await Task.WhenAll(regions.Select(async region =>
        {
            await gate.WaitAsync(cancellation);
            try
            {
                return new RegionPing(region, await PingSampler.MeasureAsync(region.Address, samples, cancellation));
            }
            finally
            {
                gate.Release();
            }
        }));
    }
}
