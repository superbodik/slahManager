using System.Runtime.InteropServices;

namespace SlahManager.Infrastructure.Native;

internal static class Ntdll
{
    public const int SystemMemoryListInformation = 80;
    public const int MemoryPurgeStandbyList = 4;

    [DllImport("ntdll.dll")]
    public static extern int NtQueryTimerResolution(out uint coarsest, out uint finest, out uint current);

    [DllImport("ntdll.dll")]
    public static extern int NtSetTimerResolution(uint desired, [MarshalAs(UnmanagedType.U1)] bool set, out uint current);

    [DllImport("ntdll.dll")]
    public static extern int NtQuerySystemInformation(int informationClass, [Out] nuint[] information, int length, out int returnLength);

    [DllImport("ntdll.dll")]
    public static extern int NtSetSystemInformation(int informationClass, ref int information, int length);
}
