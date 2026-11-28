namespace SlahManager.Models.Updates;

public enum UpdateCheckState
{
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Failed,
    Untrusted,
    GameRunning
}
