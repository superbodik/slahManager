using System.Diagnostics;
using System.Runtime.InteropServices;

namespace SlahManager.Infrastructure.Native;

internal static class Privileges
{
    public static bool Enable(string name)
    {
        using var current = Process.GetCurrentProcess();
        if (!Advapi32.OpenProcessToken(current.Handle, Advapi32.TokenAdjustPrivileges | Advapi32.TokenQuery, out var token))
        {
            return false;
        }

        try
        {
            if (!Advapi32.LookupPrivilegeValueW(null, name, out var luid))
            {
                return false;
            }

            var privilege = new TokenPrivilege { PrivilegeCount = 1, Luid = luid, Attributes = Advapi32.PrivilegeEnabled };
            return Advapi32.AdjustTokenPrivileges(token, false, ref privilege, 0, IntPtr.Zero, IntPtr.Zero)
                && Marshal.GetLastWin32Error() == 0;
        }
        finally
        {
            Kernel32.CloseHandle(token);
        }
    }
}
