using System.Runtime.InteropServices;

namespace SlahManager.Infrastructure.Native;

[StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
internal struct UserInfoText
{
    [MarshalAs(UnmanagedType.LPWStr)]
    public string Value;
}
