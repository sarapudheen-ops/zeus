using CommunityToolkit.Mvvm.ComponentModel;
using SpreadsheetApp.Models;
using System.Collections.ObjectModel;

namespace SpreadsheetApp.Views.ViewModels
{
    public partial class SpreadsheetViewModel : ObservableObject
    {
        private readonly Worksheet _worksheet;

        public ObservableCollection<CellViewModel> Cells { get; } = new();

        public SpreadsheetViewModel(Worksheet worksheet)
        {
            _worksheet = worksheet;
            // In a real application, you would populate the Cells collection
            // from the worksheet model.
        }
    }
}
