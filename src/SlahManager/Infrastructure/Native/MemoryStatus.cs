using System.Runtime.InteropServices;

namespace SlahManager.Infrastructure.Native;

[StructLayout(LayoutKind.Sequential)]
internal struct MemoryStatus
{
    public uint Length;
    public uint MemoryLoad;
    public ulong TotalPhysical;
    public ulong AvailablePhysical;
    public ulong TotalPageFile;
    public ulong AvailablePageFile;
    public ulong TotalVirtual;
    public ulong AvailableVirtual;
    public ulong AvailableExtendedVirtual;

    public static MemoryStatus Create() => new() { Length = (uint)Marshal.SizeOf<MemoryStatus>() };
}
