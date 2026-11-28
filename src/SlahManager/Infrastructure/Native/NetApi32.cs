using System.Runtime.InteropServices;

namespace SlahManager.Infrastructure.Native;

internal static class NetApi32
{
    public const int NameLevel = 0;
    public const int PasswordLevel = 1003;
    public const int FullNameLevel = 1011;

    [DllImport("netapi32.dll", CharSet = CharSet.Unicode)]
    public static extern int NetUserSetInfo(string? serverName, string userName, int level, ref UserInfoText info, out int errorParameter);
}
