using System.Windows;
using SlahManager.Models.Welcome;
using SlahManager.ViewModels.Welcome;

namespace SlahManager.Views.Welcome;

public partial class WelcomeWindow : Window
{
    private readonly WelcomeViewModel _viewModel;

    public WelcomeWindow(WelcomeViewModel viewModel)
    {
        InitializeComponent();
        _viewModel = viewModel;
        DataContext = viewModel;
        viewModel.Completed += OnCompleted;
        Closing += (_, _) => viewModel.Completed -= OnCompleted;
    }

    public FirstRunPlan? Plan { get; private set; }

    private void OnCompleted(object? sender, FirstRunPlan plan)
    {
        Plan = plan;
        Close();
    }

    private void OnPasswordChanged(object sender, RoutedEventArgs e)
    {
        _viewModel.Password = PasswordInput.Password;
        _viewModel.Confirmation = ConfirmationInput.Password;
    }

    private void OnClose(object sender, RoutedEventArgs e) => Close();
}
