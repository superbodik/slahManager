using System.Net.Http;
using System.Text.Json;
using SlahManager.Infrastructure;
using SlahManager.Models.Updates;

namespace SlahManager.Services.Updates;

public sealed class UpdateClient
{
    private const string ManifestFile = "manifest.json";
    private const string SignatureFile = "manifest.json.sig";

    private readonly HttpClient _http;

    public UpdateClient(HttpClient http)
    {
        _http = http;
    }

    public UpdateManifest? LoadCached()
    {
        try
        {
            var manifestPath = Path.Combine(AppPaths.Updates, ManifestFile);
            var signaturePath = Path.Combine(AppPaths.Updates, SignatureFile);
            if (!File.Exists(manifestPath) || !File.Exists(signaturePath))
            {
                return null;
            }

            var bytes = File.ReadAllBytes(manifestPath);
            var signature = Convert.FromBase64String(File.ReadAllText(signaturePath).Trim());
            return ManifestVerifier.IsAuthentic(bytes, signature) ? Parse(bytes) : null;
        }
        catch (Exception exception)
        {
            Logger.Error("Cached update manifest could not be read", exception);
            return null;
        }
    }

    public async Task<UpdateManifest> FetchAsync(CancellationToken cancellation = default)
    {
        var bytes = await _http.GetByteArrayAsync(UpdateSource.ManifestUrl, cancellation);
        var signatureText = (await _http.GetStringAsync(UpdateSource.SignatureUrl, cancellation)).Trim();
        var signature = Convert.FromBase64String(signatureText);

        if (!ManifestVerifier.IsAuthentic(bytes, signature))
        {
            throw new UntrustedUpdateException("The update manifest signature is not valid.");
        }

        var manifest = Parse(bytes) ?? throw new UntrustedUpdateException("The update manifest is not supported.");

        var cached = LoadCached();
        if (cached is not null && cached.Issued > manifest.Issued)
        {
            throw new UntrustedUpdateException("The server returned an older manifest than the one already trusted.");
        }

        Directory.CreateDirectory(AppPaths.Updates);
        await File.WriteAllBytesAsync(Path.Combine(AppPaths.Updates, ManifestFile), bytes, cancellation);
        await File.WriteAllTextAsync(Path.Combine(AppPaths.Updates, SignatureFile), signatureText, cancellation);
        return manifest;
    }

    private static UpdateManifest? Parse(byte[] bytes)
    {
        var manifest = JsonSerializer.Deserialize<UpdateManifest>(bytes, JsonSettings.Options);
        return manifest is not null && manifest.Schema == UpdateSource.SupportedSchema ? manifest : null;
    }
}
