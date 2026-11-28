namespace SlahManager.Services.Updates;

public sealed class UntrustedUpdateException : Exception
{
    public UntrustedUpdateException(string message)
        : base(message)
    {
    }
}
