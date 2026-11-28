using SlahManager.Infrastructure;
using SlahManager.Infrastructure.Native;
using SlahManager.Models.Boost;

namespace SlahManager.Services.Boost;

public sealed class MemoryBooster
{
    private const string ProfilePrivilege = "SeProfileSingleProcessPrivilege";
    private const int ListSlots = 22;
    private const int ZeroIndex = 0;
    private const int FreeIndex = 1;
    private const int StandbyFirstIndex = 5;
    private const int StandbyPriorities = 8;
    private const long LowFreeBytes = 256L << 20;
    private const long MinStandbyBytes = 1L << 30;

    private static readonly TimeSpan MinInterval = TimeSpan.FromMinutes(5);

    private DateTime _lastPurgeUtc = DateTime.MinValue;
    private bool? _privilegeReady;

    public long FreedBytes { get; private set; }

    public int Purges { get; private set; }

    public bool Purge()
    {
        if (!EnsurePrivilege())
        {
            return false;
        }

        var before = Read();
        var command = Ntdll.MemoryPurgeStandbyList;
        var status = Ntdll.NtSetSystemInformation(Ntdll.SystemMemoryListInformation, ref command, sizeof(int));
        _lastPurgeUtc = DateTime.UtcNow;

        if (status != 0)
        {
            Logger.Error($"Standby list purge failed with status 0x{status:X8}");
            return false;
        }

        var after = Read();
        if (before is not null && after is not null)
        {
            FreedBytes += Math.Max(0, after.FreeBytes - before.FreeBytes);
        }

        Purges++;
        return true;
    }

    public bool PurgeIfLow()
    {
        if (DateTime.UtcNow - _lastPurgeUtc < MinInterval || !EnsurePrivilege())
        {
            return false;
        }

        var lists = Read();
        return lists is not null && lists.FreeBytes < LowFreeBytes && lists.StandbyBytes > MinStandbyBytes && Purge();
    }

    public void Reset()
    {
        FreedBytes = 0;
        Purges = 0;
        _lastPurgeUtc = DateTime.MinValue;
    }

    private bool EnsurePrivilege()
    {
        if (_privilegeReady is null)
        {
            _privilegeReady = Privileges.Enable(ProfilePrivilege);
            if (_privilegeReady == false)
            {
                Logger.Error("The memory list privilege is not available");
            }
        }

        return _privilegeReady == true;
    }

    private static MemoryLists? Read()
    {
        var buffer = new nuint[ListSlots];
        var status = Ntdll.NtQuerySystemInformation(Ntdll.SystemMemoryListInformation, buffer, buffer.Length * IntPtr.Size, out _);
        if (status != 0)
        {
            return null;
        }

        long page = Environment.SystemPageSize;
        long standby = 0;
        for (var i = 0; i < StandbyPriorities; i++)
        {
            standby += (long)buffer[StandbyFirstIndex + i];
        }

        return new MemoryLists(((long)buffer[ZeroIndex] + (long)buffer[FreeIndex]) * page, standby * page);
    }
}
