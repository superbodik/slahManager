using System.Diagnostics;
using System.Net;
using System.Net.NetworkInformation;
using SlahManager.Models.Network;

namespace SlahManager.Services.Network;

public static class PingSampler
{
    private const int TimeoutMilliseconds = 1000;
    private static readonly TimeSpan Interval = TimeSpan.FromMilliseconds(50);
    private static readonly byte[] Payload = new byte[32];

    public static async Task<PingStats> MeasureAsync(IPAddress target, int samples, CancellationToken cancellation = default)
    {
        using var ping = new Ping();
        var times = new List<long>();
        var lost = 0;

        for (var index = 0; index < samples; index++)
        {
            cancellation.ThrowIfCancellationRequested();

            try
            {
                var reply = await ping.SendPingAsync(target, TimeoutMilliseconds);
                if (reply.Status == IPStatus.Success)
                {
                    times.Add(reply.RoundtripTime);
                }
                else
                {
                    lost++;
                }
            }
            catch (PingException)
            {
                lost++;
            }

            await Task.Delay(Interval, cancellation);
        }

        return Summarize(target.ToString(), times, lost, samples);
    }

    public static async Task<PingStats> MeasureHopAsync(IPAddress destination, int ttl, string hop, int samples, CancellationToken cancellation = default)
    {
        using var ping = new Ping();
        var options = new PingOptions(ttl, true);
        var times = new List<long>();
        var lost = 0;

        for (var index = 0; index < samples; index++)
        {
            cancellation.ThrowIfCancellationRequested();

            try
            {
                var watch = Stopwatch.StartNew();
                var reply = await ping.SendPingAsync(destination, TimeoutMilliseconds, Payload, options);
                watch.Stop();

                if (reply.Status is IPStatus.TtlExpired or IPStatus.Success)
                {
                    times.Add(reply.Status == IPStatus.Success ? reply.RoundtripTime : watch.ElapsedMilliseconds);
                }
                else
                {
                    lost++;
                }
            }
            catch (PingException)
            {
                lost++;
            }

            await Task.Delay(Interval, cancellation);
        }

        return Summarize(hop, times, lost, samples);
    }

    private static PingStats Summarize(string target, IReadOnlyList<long> times, int lost, int samples)
    {
        var loss = lost * 100.0 / samples;

        if (times.Count == 0)
        {
            return new PingStats(target, null, null, loss);
        }

        var jitter = times.Zip(times.Skip(1), (first, second) => (double)Math.Abs(second - first)).DefaultIfEmpty(0).Average();
        return new PingStats(target, times.Average(), jitter, loss);
    }
}
