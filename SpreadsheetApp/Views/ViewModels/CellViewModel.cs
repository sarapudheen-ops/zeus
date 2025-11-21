using CommunityToolkit.Mvvm.ComponentModel;
using SpreadsheetApp.Models;

namespace SpreadsheetApp.Views.ViewModels
{
    public partial class CellViewModel : ObservableObject
    {
        private readonly Cell _cell;

        public object? Value
        {
            get => _cell.Value;
            set => SetProperty(_cell.Value, value, _cell, (c, v) => c.Value = v);
        }

        public CellViewModel(Cell cell)
        {
            _cell = cell;
        }
    }
}
