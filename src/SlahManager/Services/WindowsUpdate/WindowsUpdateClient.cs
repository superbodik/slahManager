using System.Globalization;
using System.Runtime.InteropServices;
using SlahManager.Infrastructure;
using SlahManager.Models.WindowsUpdate;

namespace SlahManager.Services.WindowsUpdate;

public sealed class WindowsUpdateClient
{
    private const string ApplicationId = "slahManager";
    private const int WindowsUpdateServer = 2;
    private const int Succeeded = 2;
    private const int SucceededWithErrors = 3;
    private const string SecurityCategory = "0fa1201d-4330-4fa8-8ae9-b877473b6441";

    private static readonly int[] ServiceDisabledCodes = [unchecked((int)0x80070422), unchecked((int)0x8024A000)];
    private static readonly int[] OfflineCodes = [unchecked((int)0x8024402C), unchecked((int)0x80072EE7), unchecked((int)0x80072EFD), unchecked((int)0x8024401C)];
    private static readonly int[] AccessCodes = [unchecked((int)0x80070005), unchecked((int)0x80240044)];

    private readonly object _gate = new();
    private dynamic? _session;

    public Task<IReadOnlyList<WindowsUpdateItem>> SearchAsync(UpdateKind kind) => Task.Run(() =>
    {
        lock (_gate)
        {
            var session = Session();
            dynamic searcher = session.CreateUpdateSearcher();
            searcher.Online = true;
            if (kind == UpdateKind.Drivers)
            {
                searcher.ServerSelection = WindowsUpdateServer;
            }

            var criteria = kind == UpdateKind.Drivers
                ? "IsInstalled=0 and Type='Driver' and IsHidden=0"
                : "IsInstalled=0 and Type='Software' and IsHidden=0";

            dynamic result = searcher.Search(criteria);
            var items = new List<WindowsUpdateItem>();

            dynamic updates = result.Updates;
            int count = updates.Count;
            for (var index = 0; index < count; index++)
            {
                items.Add(Map(updates[index], kind));
            }

            Logger.Info($"Windows Update search for {kind}: {items.Count} found");
            return (IReadOnlyList<WindowsUpdateItem>)items;
        }
    });

    public Task<InstallOutcome> InstallAsync(IReadOnlyList<WindowsUpdateItem> items, IProgress<int> stage) => Task.Run(() =>
    {
        lock (_gate)
        {
            var session = Session();
            dynamic collection = Activator.CreateInstance(Type.GetTypeFromProgID("Microsoft.Update.UpdateColl", true)!)!;

            foreach (var item in items)
            {
                dynamic update = item.Handle;
                if (!(bool)update.EulaAccepted)
                {
                    update.AcceptEula();
                }

                collection.Add(update);
            }

            stage.Report(0);
            dynamic downloader = session.CreateUpdateDownloader();
            downloader.Updates = collection;
            downloader.Download();

            stage.Report(1);
            dynamic installer = session.CreateUpdateInstaller();
            installer.Updates = collection;
            dynamic result = installer.Install();

            var installed = 0;
            var failed = 0;
            for (var index = 0; index < items.Count; index++)
            {
                int code = result.GetUpdateResult(index).ResultCode;
                if (code is Succeeded or SucceededWithErrors)
                {
                    installed++;
                }
                else
                {
                    failed++;
                    Logger.Error($"Windows Update could not install {items[index].Title}, result {code}");
                }
            }

            var reboot = (bool)result.RebootRequired;
            Logger.Info($"Windows Update installed {installed}, failed {failed}, reboot {reboot}");
            return new InstallOutcome(installed, failed, reboot);
        }
    });

    public static UpdateFailure Classify(Exception exception)
    {
        var code = exception is COMException com ? com.HResult : exception.HResult;

        if (ServiceDisabledCodes.Contains(code))
        {
            return UpdateFailure.ServiceDisabled;
        }

        if (OfflineCodes.Contains(code))
        {
            return UpdateFailure.Offline;
        }

        return AccessCodes.Contains(code) ? UpdateFailure.NotElevated : UpdateFailure.Other;
    }

    private dynamic Session()
    {
        if (_session is null)
        {
            _session = Activator.CreateInstance(Type.GetTypeFromProgID("Microsoft.Update.Session", true)!)!;
            _session.ClientApplicationID = ApplicationId;
        }

        return _session;
    }

    private static WindowsUpdateItem Map(dynamic update, UpdateKind kind)
    {
        string id = update.Identity.UpdateID;
        string title = update.Title;
        long size = Convert.ToInt64(update.MaxDownloadSize, CultureInfo.InvariantCulture);
        var category = string.Empty;
        var version = string.Empty;
        var security = false;

        if (kind == UpdateKind.Drivers)
        {
            category = (string)update.DriverClass ?? string.Empty;
            try
            {
                version = ((DateTime)update.DriverVerDate).ToString("yyyy-MM-dd", CultureInfo.InvariantCulture);
            }
            catch (Exception)
            {
                version = string.Empty;
            }
        }
        else
        {
            dynamic categories = update.Categories;
            int count = categories.Count;
            for (var index = 0; index < count; index++)
            {
                dynamic entry = categories[index];
                string categoryId = entry.CategoryID;
                if (string.Equals(categoryId, SecurityCategory, StringComparison.OrdinalIgnoreCase))
                {
                    security = true;
                }

                if (category.Length == 0)
                {
                    category = entry.Name;
                }
            }
        }

        return new WindowsUpdateItem(id, title, category, version, size, security, update);
    }
}
