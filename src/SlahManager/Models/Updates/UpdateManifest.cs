using SlahManager.Models.Tweaks;

namespace SlahManager.Models.Updates;

public sealed class UpdateManifest
{
    public int Schema { get; init; }

    public DateTime Issued { get; init; }

    public AppRelease? App { get; init; }

    public List<TweakDefinition> Patches { get; init; } = [];
}
