using SlahManager.Infrastructure;
using SlahManager.Infrastructure.Native;

namespace SlahManager.Services.Platform;

public sealed class AccountService
{
    public const string PresetUserName = "Player";
    public const int MaxNameLength = 20;

    private static readonly char[] ForbiddenNameCharacters = ['"', '/', '\\', '[', ']', ':', ';', '|', '=', ',', '+', '*', '?', '<', '>', '@'];

    public bool CanPersonalize =>
        ElevationService.IsElevated &&
        string.Equals(Environment.UserName, PresetUserName, StringComparison.OrdinalIgnoreCase);

    public static string? Validate(string name, string password, string confirmation)
    {
        var trimmed = name.Trim();
        if (trimmed.Length == 0)
        {
            return "welcome.account.error.empty";
        }

        if (trimmed.Length > MaxNameLength || trimmed.IndexOfAny(ForbiddenNameCharacters) >= 0 || trimmed.All(character => character == '.'))
        {
            return "welcome.account.error.invalid";
        }

        return password == confirmation ? null : "welcome.account.error.mismatch";
    }

    public Task<bool> PersonalizeAsync(string name, string password) => Task.Run(() =>
    {
        var trimmed = name.Trim();

        if (password.Length > 0 && !Set(PresetUserName, NetApi32.PasswordLevel, password))
        {
            return false;
        }

        Set(PresetUserName, NetApi32.FullNameLevel, trimmed);

        if (!string.Equals(trimmed, PresetUserName, StringComparison.OrdinalIgnoreCase))
        {
            return Set(PresetUserName, NetApi32.NameLevel, trimmed);
        }

        return true;
    });

    private static bool Set(string user, int level, string value)
    {
        var info = new UserInfoText { Value = value };
        var status = NetApi32.NetUserSetInfo(null, user, level, ref info, out var parameter);
        if (status == 0)
        {
            return true;
        }

        Logger.Error($"NetUserSetInfo level {level} failed with {status}, parameter {parameter}");
        return false;
    }
}
