using System.Diagnostics;
using System.Windows;
using System.Windows.Threading;
using SlahManager.Infrastructure;
using SlahManager.Models.Welcome;
using SlahManager.Services;
using SlahManager.Services.Platform;
using SlahManager.Services.Updates;
using SlahManager.ViewModels;
using SlahManager.ViewModels.Welcome;
using SlahManager.Views;
using SlahManager.Views.Tray;
using SlahManager.Views.Welcome;

namespace SlahManager;

public partial class App : Application
{
    private SingleInstanceGuard? _instance;
    private AppServices? _services;
    private TrayController? _tray;

    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        DispatcherUnhandledException += OnUnhandledException;

        _instance = SingleInstanceGuard.Acquire(AppPaths.InstanceKey);
        if (!_instance.IsFirst)
        {
            _instance.SignalExisting();
            Shutdown();
            return;
        }

        AppUpdater.CleanupPreviousVersion();
        _services = AppServices.Create();
        _services.Settings.ApplyLanguage();
        _services.Lifetime.RestartRequested += (_, executable) => Restart(executable);

        FirstRunPlan? plan = null;
        if (e.Args.Contains(StartupService.FirstRunArgument, StringComparer.OrdinalIgnoreCase))
        {
            ShutdownMode = ShutdownMode.OnExplicitShutdown;
            var welcome = new WelcomeWindow(new WelcomeViewModel(_services.Settings, _services.Accounts));
            welcome.ShowDialog();
            plan = welcome.Plan;
            ShutdownMode = ShutdownMode.OnMainWindowClose;
        }

        var window = new MainWindow { DataContext = new MainViewModel(_services, plan) };
        MainWindow = window;
        _tray = new TrayController(window, _services.Settings);
        _instance.ListenForSignal(() => Dispatcher.BeginInvoke(() => _tray.Restore()));
        _services.Boost.Start();

        if (e.Args.Contains(StartupService.TrayArgument, StringComparer.OrdinalIgnoreCase))
        {
            _tray.ShowHidden();
        }
        else
        {
            window.Show();
        }
    }

    protected override void OnExit(ExitEventArgs e)
    {
        _services?.Boost.Dispose();
        _tray?.Dispose();
        _instance?.Dispose();
        base.OnExit(e);
    }

    private void Restart(string executable)
    {
        _instance?.Dispose();
        _instance = null;

        Process.Start(new ProcessStartInfo(executable) { UseShellExecute = false });
        Shutdown();
    }

    private static void OnUnhandledException(object sender, DispatcherUnhandledExceptionEventArgs e)
    {
        Logger.Error("Unhandled UI exception", e.Exception);
        MessageBox.Show(e.Exception.Message, "slahManager", MessageBoxButton.OK, MessageBoxImage.Error);
        e.Handled = true;
    }
}
