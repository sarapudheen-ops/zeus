using System.Collections.Generic;

namespace SpreadsheetApp.Models
{
    public class Workbook
    {
        public List<Worksheet> Worksheets { get; set; }

        public Workbook()
        {
            Worksheets = new List<Worksheet>
            {
                new Worksheet(100, 26) // Default to 100 rows and 26 columns (A-Z)
            };
        }
    }
}
