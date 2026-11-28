using System.Runtime.InteropServices;

namespace SlahManager.Infrastructure.Native;

[StructLayout(LayoutKind.Sequential)]
internal struct TokenPrivilege
{
    public uint PrivilegeCount;
    public Luid Luid;
    public uint Attributes;
}
