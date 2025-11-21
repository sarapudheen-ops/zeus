using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using SpreadsheetApp.Models;

namespace SpreadsheetApp.Views.ViewModels
{
    public partial class MainWindowViewModel : ObservableObject
    {
        [ObservableProperty]
        private string _statusMessage = "Ready";

        [ObservableProperty]
        private string _selectedCellReference = "A1";

        [ObservableProperty]
        private string _selectedCellFormula = "";

        [ObservableProperty]
        private int _cellCount = 0;

        [ObservableProperty]
        private Worksheet activeWorksheet;

        private Workbook _workbook;

        public MainWindowViewModel()
        {
            _workbook = new Workbook();
            ActiveWorksheet = _workbook.Worksheets[0];
            _cellCount = ActiveWorksheet.Cells.Length;
        }

        [RelayCommand]
        private void New() { /* TODO */ }

        [RelayCommand]
        private void Open() { /* TODO */ }

        [RelayCommand]
        private void Save() { /* TODO */ }

        [RelayCommand]
        private void SaveAs() { /* TODO */ }

        [RelayCommand]
        private void Exit() { }

        [RelayCommand]
        private void Undo() { /* TODO */ }

        [RelayCommand]
        private void Redo() { /* TODO */ }

        [RelayCommand]
        private void Cut() { /* TODO */ }

        [RelayCommand]
        private void Copy() { /* TODO */ }

        [RelayCommand]
        private void Paste() { /* TODO */ }
    }
}
