namespace SlahManager.Models.Updates;

public sealed class AppRelease
{
    public string Version { get; init; } = string.Empty;

    public string Url { get; init; } = string.Empty;

    public string Sha256 { get; init; } = string.Empty;

    public long Size { get; init; }

    public Dictionary<string, string> Notes { get; init; } = [];
}
