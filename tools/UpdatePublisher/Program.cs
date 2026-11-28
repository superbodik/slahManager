using System.Security.Cryptography;
using UpdatePublisher;

try
{
    var options = PublishOptions.Parse(args);
    using var key = SigningKey.Load(options.SigningKey);

    var (manifest, version) = ManifestBuilder.Build(options);
    var bytes = ManifestBuilder.Serialize(manifest);
    var signature = key.SignData(bytes, HashAlgorithmName.SHA256);

    if (!key.VerifyData(bytes, signature, HashAlgorithmName.SHA256))
    {
        throw new CryptographicException("The fresh signature does not verify.");
    }

    Directory.CreateDirectory(options.OutputFolder);
    var manifestFile = Path.Combine(options.OutputFolder, "manifest.json");
    var signatureFile = Path.Combine(options.OutputFolder, "manifest.json.sig");
    File.WriteAllBytes(manifestFile, bytes);
    File.WriteAllText(signatureFile, Convert.ToBase64String(signature));

    Console.WriteLine($"Version {version}, {manifest["patches"]!.AsArray().Count} patches");
    Console.WriteLine($"Public key {SigningKey.PublicKey(key)}");
    Console.WriteLine($"Written to {Path.GetFullPath(options.OutputFolder)}");

    if (options.Upload)
    {
        if (options.Server.Length == 0)
        {
            throw new ArgumentException("Set --server user@host or the SLAHMANAGER_SERVER environment variable.");
        }

        new RemoteUploader(options).Publish(options.AppPath, version, manifestFile, signatureFile);
        Console.WriteLine($"Published to {options.BaseUrl}/manifest.json");
    }

    return 0;
}
catch (Exception exception)
{
    Console.Error.WriteLine($"FAILED: {exception.Message}");
    return 1;
}
