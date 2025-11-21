namespace SpreadsheetApp.Models
{
    public class Worksheet
    {
        public Cell[,] Cells { get; set; }

        public Worksheet(int rows, int columns)
        {
            Cells = new Cell[rows, columns];
            for (int i = 0; i < rows; i++)
            {
                for (int j = 0; j < columns; j++)
                {
                    Cells[i, j] = new Cell();
                }
            }
        }
    }
}
