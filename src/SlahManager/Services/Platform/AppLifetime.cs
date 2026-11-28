namespace SlahManager.Services.Platform;

public sealed class AppLifetime
{
    public event EventHandler<string>? RestartRequested;

    public void RequestRestart(string executable) => RestartRequested?.Invoke(this, executable);
}
