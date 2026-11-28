using SlahManager.ViewModels.Base;

namespace SlahManager.ViewModels.Items;

public sealed class StepMarker : ObservableObject
{
    private bool _isReached;

    public bool IsReached
    {
        get => _isReached;
        set => SetProperty(ref _isReached, value);
    }
}
