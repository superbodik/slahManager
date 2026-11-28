using Microsoft.Win32;
using SlahManager.Infrastructure;
using SlahManager.Infrastructure.Processes;
using SlahManager.Models.Boost;

namespace SlahManager.Services.Boost;

public sealed class TrafficBooster
{
    public const long UploadLimitBitsPerSecond = 2_000_000;

    private const string PolicyPrefix = "slahManager-";
    private const string DeliveryKey = @"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization";
    private const string DeliveryValue = "DOPercentageMaxBackgroundBandwidth";
    private const int DeliveryPercentWhilePlaying = 10;

    private static readonly string[] BackgroundApps =
    [
        "qbittorrent.exe",
        "utorrent.exe",
        "bittorrent.exe",
        "transmission-qt.exe",
        "deluge.exe",
        "tixati.exe",
        "biglybt.exe",
        "OneDrive.exe",
        "GoogleDriveFS.exe",
        "Dropbox.exe",
        "MEGAsync.exe",
        "YandexDisk2.exe"
    ];

    private readonly TrafficJournalStore _journal;

    public TrafficBooster(TrafficJournalStore journal)
    {
        _journal = journal;
    }

    public bool IsApplied { get; private set; }

    public void Apply()
    {
        if (IsApplied)
        {
            return;
        }

        _journal.Save(new TrafficJournal { DeliveryPercent = ReadDeliveryPercent() });
        IsApplied = true;

        PowerShellRunner.RunOrThrow(RemovePoliciesScript() + CreatePoliciesScript());
        WriteDeliveryPercent(DeliveryPercentWhilePlaying);
    }

    public void Restore()
    {
        var journal = _journal.Load();
        if (journal is null && !IsApplied)
        {
            return;
        }

        IsApplied = false;
        PowerShellRunner.RunOrThrow(RemovePoliciesScript());

        if (journal is not null)
        {
            WriteDeliveryPercent(journal.DeliveryPercent);
            _journal.Delete();
        }
    }

    private static string RemovePoliciesScript() =>
        $"Get-NetQosPolicy -ErrorAction SilentlyContinue | Where-Object {{ $_.Name -like {PowerShellText.Quote(PolicyPrefix + "*")} }} | " +
        "Remove-NetQosPolicy -Confirm:$false; ";

    private static string CreatePoliciesScript() =>
        $"foreach ($app in {PowerShellText.Array(BackgroundApps)}) {{ " +
        $"New-NetQosPolicy -Name ({PowerShellText.Quote(PolicyPrefix)} + $app) -AppPathNameMatchCondition $app " +
        $"-ThrottleRateActionBitsPerSecond {UploadLimitBitsPerSecond} -NetworkProfile All | Out-Null }}";

    private static int? ReadDeliveryPercent()
    {
        using var key = Registry.LocalMachine.OpenSubKey(DeliveryKey);
        return key?.GetValue(DeliveryValue) is int value ? value : null;
    }

    private static void WriteDeliveryPercent(int? value)
    {
        try
        {
            if (value is { } percent)
            {
                using var key = Registry.LocalMachine.CreateSubKey(DeliveryKey, true);
                key.SetValue(DeliveryValue, percent, RegistryValueKind.DWord);
                return;
            }

            using var existing = Registry.LocalMachine.OpenSubKey(DeliveryKey, true);
            existing?.DeleteValue(DeliveryValue, false);
        }
        catch (Exception exception)
        {
            Logger.Error("Delivery Optimization bandwidth change failed", exception);
        }
    }
}
