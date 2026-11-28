using System.Net.Http;
using System.Reflection;
using System.Security.Cryptography;
using SlahManager.Infrastructure;
using SlahManager.Models.Updates;

namespace SlahManager.Services.Updates;

public sealed class AppUpdater
{
    private const string OldSuffix = ".old";
    private const string PartialSuffix = ".partial";
    private const int BufferSize = 81920;

    private readonly HttpClient _http;

    public AppUpdater(HttpClient http)
    {
        _http = http;
    }

    public static Version CurrentVersion { get; } = Normalize(Assembly.GetEntryAssembly()?.GetName().Version ?? new Version(0, 0));

    public static bool IsNewer(AppRelease release) =>
        Version.TryParse(release.Version, out var version) && Normalize(version) > CurrentVersion;

    public static void CleanupPreviousVersion()
    {
        try
        {
            var current = Environment.ProcessPath;
            if (current is not null && File.Exists(current + OldSuffix))
            {
                File.Delete(current + OldSuffix);
            }

            if (Directory.Exists(AppPaths.Updates))
            {
                foreach (var file in Directory.GetFiles(AppPaths.Updates, "*.exe*"))
                {
                    File.Delete(file);
                }
            }
        }
        catch (Exception exception)
        {
            Logger.Error("Previous version cleanup failed", exception);
        }
    }

    public async Task<string> DownloadAsync(AppRelease release, IProgress<double> progress, CancellationToken cancellation = default)
    {
        if (!Uri.TryCreate(release.Url, UriKind.Absolute, out var uri) ||
            uri.Scheme != Uri.UriSchemeHttps ||
            !string.Equals(uri.Host, UpdateSource.AllowedHost, StringComparison.OrdinalIgnoreCase))
        {
            throw new UntrustedUpdateException("The update points outside the update server.");
        }

        Directory.CreateDirectory(AppPaths.Updates);
        var target = Path.Combine(AppPaths.Updates, $"SlahManager-{release.Version}.exe");
        var partial = target + PartialSuffix;

        using (var response = await _http.GetAsync(uri, HttpCompletionOption.ResponseHeadersRead, cancellation))
        {
            response.EnsureSuccessStatusCode();
            await using var source = await response.Content.ReadAsStreamAsync(cancellation);
            await using var destination = File.Create(partial);
            using var hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);

            var buffer = new byte[BufferSize];
            long received = 0;
            int read;
            while ((read = await source.ReadAsync(buffer, cancellation)) > 0)
            {
                await destination.WriteAsync(buffer.AsMemory(0, read), cancellation);
                hash.AppendData(buffer, 0, read);
                received += read;
                if (release.Size > 0)
                {
                    progress.Report(Math.Min(1.0, (double)received / release.Size));
                }
            }

            var digest = Convert.ToHexString(hash.GetHashAndReset());
            if (received != release.Size || !string.Equals(digest, release.Sha256, StringComparison.OrdinalIgnoreCase))
            {
                destination.Close();
                File.Delete(partial);
                throw new UntrustedUpdateException("The downloaded file does not match the signed manifest.");
            }
        }

        File.Move(partial, target, true);
        return target;
    }

    public static string Install(string downloaded)
    {
        var current = Environment.ProcessPath ?? throw new InvalidOperationException("Executable path is unknown.");
        var old = current + OldSuffix;

        if (File.Exists(old))
        {
            File.Delete(old);
        }

        File.Move(current, old);
        try
        {
            File.Copy(downloaded, current);
        }
        catch
        {
            File.Move(old, current);
            throw;
        }

        Logger.Info($"Installed update from {downloaded}");
        return current;
    }

    private static Version Normalize(Version version) =>
        new(version.Major, version.Minor, Math.Max(version.Build, 0));
}
