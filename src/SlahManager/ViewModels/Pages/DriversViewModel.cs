using System.Diagnostics;
using System.Windows.Input;
using SlahManager.Infrastructure;
using SlahManager.Models.Hardware;
using SlahManager.Models.WindowsUpdate;
using SlahManager.Services.Boost;
using SlahManager.Services.WindowsUpdate;
using SlahManager.ViewModels.Base;

namespace SlahManager.ViewModels.Pages;

public sealed class DriversViewModel : PageViewModel
{
    private const string NvidiaDrivers = "https://www.nvidia.com/en-us/software/nvidia-app/";
    private const string AmdDrivers = "https://www.amd.com/en/support/download/drivers.html";
    private const string IntelDrivers = "https://www.intel.com/content/www/us/en/support/detect.html";

    private readonly GpuInfo? _gpu;

    public DriversViewModel(WindowsUpdateClient client, GameBoostService boost, HardwareProfile hardware)
        : base("nav.drivers")
    {
        _gpu = hardware.PrimaryGpu;
        Drivers = new UpdateListViewModel(UpdateKind.Drivers, client, boost);
        Updates = new UpdateListViewModel(UpdateKind.Software, client, boost);
        Drivers.Changed += (_, _) => RefreshBadge();
        Updates.Changed += (_, _) => RefreshBadge();
        OpenGpuDriverCommand = new RelayCommand(OpenGpuDriver, () => GpuDriverUrl is not null);
    }

    public UpdateListViewModel Drivers { get; }

    public UpdateListViewModel Updates { get; }

    public ICommand OpenGpuDriverCommand { get; }

    public bool HasGpu => _gpu is not null;

    public string GpuName => _gpu?.Name ?? string.Empty;

    public string GpuVersion => _gpu is null ? string.Empty : Text.Format("drivers.gpu.version", _gpu.DriverVersion);

    public string GpuButton => _gpu is null ? string.Empty : Text.Format("drivers.gpu.open", VendorName);

    private string VendorName => _gpu?.Vendor switch
    {
        GpuVendor.Nvidia => "NVIDIA",
        GpuVendor.Amd => "AMD",
        GpuVendor.Intel => "Intel",
        _ => string.Empty
    };

    public bool HasGpuLink => GpuDriverUrl is not null;

    private string? GpuDriverUrl => _gpu?.Vendor switch
    {
        GpuVendor.Nvidia => NvidiaDrivers,
        GpuVendor.Amd => AmdDrivers,
        GpuVendor.Intel => IntelDrivers,
        _ => null
    };

    public async Task InstallDriversForThisPcAsync()
    {
        await Drivers.SearchAsync();
        if (Drivers.HasItems)
        {
            await Drivers.InstallAllAsync();
        }
    }

    private void OpenGpuDriver()
    {
        if (GpuDriverUrl is not { } url)
        {
            return;
        }

        try
        {
            Process.Start(new ProcessStartInfo(url) { UseShellExecute = true });
        }
        catch (Exception exception)
        {
            Logger.Error("Could not open the GPU driver page", exception);
        }
    }

    private void RefreshBadge()
    {
        var count = Drivers.Items.Count + Updates.Items.Count;
        Badge = count > 0 ? count.ToString(System.Globalization.CultureInfo.InvariantCulture) : string.Empty;
    }
}
