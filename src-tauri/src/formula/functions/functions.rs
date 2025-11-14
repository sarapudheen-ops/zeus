use crate::data::CellValue;

pub fn transpose(args: &[CellValue]) -> Result<CellValue, String> {
    if args.len() != 1 {
        return Err("TRANSPOSE requires exactly one argument".to_string());
    }

    match &args[0] {
        CellValue::Array(array) => {
            let rows = array.len();
            if rows == 0 {
                return Ok(CellValue::Array(vec![]));
            }
            let cols = array[0].len();
            let mut transposed = vec![vec![CellValue::Empty; rows]; cols];
            for r in 0..rows {
                for c in 0..cols {
                    transposed[c][r] = array[r][c].clone();
                }
            }
            Ok(CellValue::Array(transposed))
        }
        _ => Err("TRANSPOSE can only be used on an array or range".to_string()),
    }
}
