using SlahManager.Models.WindowsUpdate;
using SlahManager.ViewModels.Base;

namespace SlahManager.ViewModels.Items;

public sealed class UpdateRowViewModel : ObservableObject
{
    private bool _isSelected = true;

    public UpdateRowViewModel(WindowsUpdateItem item, string details)
    {
        Item = item;
        Details = details;
    }

    public WindowsUpdateItem Item { get; }

    public string Title => Item.Title;

    public string Details { get; }

    public bool IsSecurity => Item.IsSecurity;

    public bool IsSelected
    {
        get => _isSelected;
        set => SetProperty(ref _isSelected, value);
    }
}
