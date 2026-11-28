namespace SlahManager.Services.Updates;

public static class UpdateSource
{
    public const int SupportedSchema = 1;

    public const string ManifestUrl = "https://slahmanager.pp.ua/updates/manifest.json";

    public const string SignatureUrl = ManifestUrl + ".sig";

    public const string AllowedHost = "slahmanager.pp.ua";

    public const string PublicKey = "D2NexhPFpM4dcF/7fVGsv6AL1tHlTmci5KnT+HxJ5QUKNoWy4Wj6BCilR8x3vegLeQ+jHdfZD9n+0vgniW57gw==";
}
