using System.Diagnostics;

namespace UpdatePublisher;

public sealed class RemoteUploader
{
    private readonly PublishOptions _options;

    public RemoteUploader(PublishOptions options)
    {
        _options = options;
    }

    public void Publish(string appFile, string version, string manifestFile, string signatureFile)
    {
        var root = _options.RemoteRoot;
        var app = $"{root}/app/SlahManager-{version}.exe";
        Ssh($"mkdir -p {root}/app");

        if (Ssh($"test -f {app}", allowFailure: true) != 0)
        {
            Scp(appFile, $"{app}.new");
            Ssh($"mv {app}.new {app}");
        }

        Scp(manifestFile, $"{root}/manifest.json.new");
        Scp(signatureFile, $"{root}/manifest.json.sig.new");
        Ssh($"chmod 644 {root}/manifest.json.new {root}/manifest.json.sig.new {app} && mv {root}/manifest.json.new {root}/manifest.json && mv {root}/manifest.json.sig.new {root}/manifest.json.sig");
    }

    private int Ssh(string command, bool allowFailure = false) =>
        Run("ssh", [.. KeyArguments(), "-o", "BatchMode=yes", _options.Server, command], allowFailure);

    private void Scp(string local, string remote) =>
        Run("scp", [.. KeyArguments(), "-o", "BatchMode=yes", "-q", local, $"{_options.Server}:{remote}"], false);

    private string[] KeyArguments() => _options.SshKey is null ? [] : ["-i", _options.SshKey];

    private static int Run(string file, string[] arguments, bool allowFailure)
    {
        var start = new ProcessStartInfo(file) { UseShellExecute = false };
        foreach (var argument in arguments)
        {
            start.ArgumentList.Add(argument);
        }

        using var process = Process.Start(start) ?? throw new InvalidOperationException($"{file} did not start.");
        process.WaitForExit();

        if (process.ExitCode != 0 && !allowFailure)
        {
            throw new InvalidOperationException($"{file} exited with code {process.ExitCode}.");
        }

        return process.ExitCode;
    }
}
