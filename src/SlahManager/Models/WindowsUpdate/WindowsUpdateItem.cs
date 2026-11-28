namespace SlahManager.Models.WindowsUpdate;

public sealed record WindowsUpdateItem(
    string Id,
    string Title,
    string Category,
    string Version,
    long SizeBytes,
    bool IsSecurity,
    object Handle);
