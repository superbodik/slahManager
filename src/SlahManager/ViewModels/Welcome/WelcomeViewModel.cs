using System.Collections.ObjectModel;
using System.Globalization;
using System.Windows.Input;
using SlahManager.Localization;
using SlahManager.Models.Welcome;
using SlahManager.Services.Platform;
using SlahManager.Services.Settings;
using SlahManager.ViewModels.Base;
using SlahManager.ViewModels.Items;

namespace SlahManager.ViewModels.Welcome;

public sealed class WelcomeViewModel : LocalizedObject
{
    private readonly SettingsService _settings;
    private readonly AccountService _accounts;
    private readonly IReadOnlyList<WelcomeStep> _steps;
    private int _index;
    private string _userName = string.Empty;
    private string? _errorKey;
    private bool _isBusy;
    private bool _accountSaved;
    private bool _applyRecommended = true;
    private bool _enableGameBoost = true;
    private bool _enableStartup = true;
    private bool _installDrivers = true;

    public WelcomeViewModel(SettingsService settings, AccountService accounts)
    {
        _settings = settings;
        _accounts = accounts;
        _steps = accounts.CanPersonalize
            ? [WelcomeStep.Hello, WelcomeStep.Account, WelcomeStep.Setup]
            : [WelcomeStep.Hello, WelcomeStep.Setup];

        foreach (var _ in _steps)
        {
            Markers.Add(new StepMarker());
        }

        NextCommand = new AsyncRelayCommand(NextAsync, () => !IsBusy);
        BackCommand = new RelayCommand(Back, () => CanGoBack && !IsBusy);
        UpdateStep();
    }

    public event EventHandler<FirstRunPlan>? Completed;

    public ObservableCollection<StepMarker> Markers { get; } = [];

    public ICommand NextCommand { get; }

    public ICommand BackCommand { get; }

    public string Password { get; set; } = string.Empty;

    public string Confirmation { get; set; } = string.Empty;

    public WelcomeStep Step => _steps[_index];

    public bool IsHello => Step == WelcomeStep.Hello;

    public bool IsAccount => Step == WelcomeStep.Account;

    public bool IsSetup => Step == WelcomeStep.Setup;

    public bool CanGoBack => _index > 0;

    public bool IsLast => _index == _steps.Count - 1;

    public string StepLabel => string.Format(CultureInfo.InvariantCulture, "{0:00} / {1:00}", _index + 1, _steps.Count);

    public string NextLabel => Text.Get(IsLast ? "welcome.start" : "welcome.next");

    public string UserName
    {
        get => _userName;
        set
        {
            if (SetProperty(ref _userName, value))
            {
                ErrorKey = null;
            }
        }
    }

    public string ErrorText => _errorKey is null ? string.Empty : Text.Get(_errorKey);

    public bool HasError => _errorKey is not null;

    public bool IsBusy
    {
        get => _isBusy;
        private set => SetProperty(ref _isBusy, value);
    }

    public bool ApplyRecommended
    {
        get => _applyRecommended;
        set => SetProperty(ref _applyRecommended, value);
    }

    public bool EnableGameBoost
    {
        get => _enableGameBoost;
        set => SetProperty(ref _enableGameBoost, value);
    }

    public bool EnableStartup
    {
        get => _enableStartup;
        set => SetProperty(ref _enableStartup, value);
    }

    public bool InstallDrivers
    {
        get => _installDrivers;
        set => SetProperty(ref _installDrivers, value);
    }

    public bool IsEnglish
    {
        get => _settings.Language == AppLanguage.English;
        set
        {
            if (value)
            {
                _settings.Language = AppLanguage.English;
            }
        }
    }

    public bool IsRussian
    {
        get => _settings.Language == AppLanguage.Russian;
        set
        {
            if (value)
            {
                _settings.Language = AppLanguage.Russian;
            }
        }
    }

    private string? ErrorKey
    {
        get => _errorKey;
        set
        {
            if (SetProperty(ref _errorKey, value))
            {
                OnPropertyChanged(nameof(ErrorText));
                OnPropertyChanged(nameof(HasError));
            }
        }
    }

    private async Task NextAsync()
    {
        if (IsAccount && !_accountSaved)
        {
            _accountSaved = await SaveAccountAsync();
            if (!_accountSaved)
            {
                return;
            }
        }

        if (IsLast)
        {
            Completed?.Invoke(this, new FirstRunPlan(ApplyRecommended, EnableGameBoost, EnableStartup, InstallDrivers));
            return;
        }

        _index++;
        UpdateStep();
    }

    private async Task<bool> SaveAccountAsync()
    {
        var error = AccountService.Validate(UserName, Password, Confirmation);
        if (error is not null)
        {
            ErrorKey = error;
            return false;
        }

        IsBusy = true;
        try
        {
            if (await _accounts.PersonalizeAsync(UserName, Password))
            {
                return true;
            }

            ErrorKey = "welcome.account.error.failed";
            return false;
        }
        finally
        {
            IsBusy = false;
        }
    }

    private void Back()
    {
        if (!CanGoBack)
        {
            return;
        }

        _index--;
        UpdateStep();
    }

    private void UpdateStep()
    {
        ErrorKey = null;

        for (var i = 0; i < Markers.Count; i++)
        {
            Markers[i].IsReached = i <= _index;
        }

        OnPropertyChanged(nameof(Step));
        OnPropertyChanged(nameof(IsHello));
        OnPropertyChanged(nameof(IsAccount));
        OnPropertyChanged(nameof(IsSetup));
        OnPropertyChanged(nameof(CanGoBack));
        OnPropertyChanged(nameof(IsLast));
        OnPropertyChanged(nameof(StepLabel));
        OnPropertyChanged(nameof(NextLabel));
    }
}
