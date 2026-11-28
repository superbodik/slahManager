namespace SlahManager.Models.WindowsUpdate;

public sealed record InstallOutcome(int Installed, int Failed, bool RebootRequired);
