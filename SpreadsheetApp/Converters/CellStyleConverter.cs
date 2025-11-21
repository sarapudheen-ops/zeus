using Avalonia.Data.Converters;
using System;
using System.Globalization;
using Avalonia.Media;

namespace SpreadsheetApp.Converters
{
    public class CellStyleConverter : IValueConverter
    {
        public object? Convert(object? value, Type targetType, object? parameter, CultureInfo culture)
        {
            // This is a placeholder. A real implementation would convert cell properties
            // (like font weight, background color, etc.) into Avalonia styles.
            return Brushes.Transparent;
        }

        public object? ConvertBack(object? value, Type targetType, object? parameter, CultureInfo culture)
        {
            throw new NotImplementedException();
        }
    }
}
