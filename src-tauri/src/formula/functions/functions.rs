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

pub fn sum(args: &[CellValue]) -> Result<CellValue, String> {
    let mut sum = 0.0;
    for arg in args {
        if let CellValue::Number(n) = arg {
            sum += n;
        }
    }
    Ok(CellValue::Number(sum))
}

pub fn average(args: &[CellValue]) -> Result<CellValue, String> {
    let mut sum = 0.0;
    let mut count = 0;
    for arg in args {
        if let CellValue::Number(n) = arg {
            sum += n;
            count += 1;
        }
    }
    Ok(CellValue::Number(sum / count as f64))
}

pub fn min(args: &[CellValue]) -> Result<CellValue, String> {
    let mut min = std::f64::MAX;
    for arg in args {
        if let CellValue::Number(n) = arg {
            if *n < min {
                min = *n;
            }
        }
    }
    Ok(CellValue::Number(min))
}

pub fn max(args: &[CellValue]) -> Result<CellValue, String> {
    let mut max = std::f64::MIN;
    for arg in args {
        if let CellValue::Number(n) = arg {
            if *n > max {
                max = *n;
            }
        }
    }
    Ok(CellValue::Number(max))
}

pub fn count(args: &[CellValue]) -> Result<CellValue, String> {
    let mut count = 0;
    for arg in args {
        if let CellValue::Number(_) = arg {
            count += 1;
        }
    }
    Ok(CellValue::Number(count as f64))
}

pub fn round(args: &[CellValue]) -> Result<CellValue, String> {
    if args.len() != 2 {
        return Err("ROUND requires 2 arguments".to_string());
    }
    let num = match args[0] {
        CellValue::Number(n) => n,
        _ => return Err("ROUND requires a number as the first argument".to_string()),
    };
    let digits = match args[1] {
        CellValue::Number(n) => n as i32,
        _ => return Err("ROUND requires a number as the second argument".to_string()),
    };
    let factor = 10.0f64.powi(digits);
    Ok(CellValue::Number((num * factor).round() / factor))
}

pub fn roundup(args: &[CellValue]) -> Result<CellValue, String> {
    if args.len() != 2 {
        return Err("ROUNDUP requires 2 arguments".to_string());
    }
    let num = match args[0] {
        CellValue::Number(n) => n,
        _ => return Err("ROUNDUP requires a number as the first argument".to_string()),
    };
    let digits = match args[1] {
        CellValue::Number(n) => n as i32,
        _ => return Err("ROUNDUP requires a number as the second argument".to_string()),
    };
    let factor = 10.0f64.powi(digits);
    Ok(CellValue::Number((num * factor).ceil() / factor))
}

pub fn rounddown(args: &[CellValue]) -> Result<CellValue, String> {
    if args.len() != 2 {
        return Err("ROUNDDOWN requires 2 arguments".to_string());
    }
    let num = match args[0] {
        CellValue::Number(n) => n,
        _ => return Err("ROUNDDOWN requires a number as the first argument".to_string()),
    };
    let digits = match args[1] {
        CellValue::Number(n) => n as i32,
        _ => return Err("ROUNDDOWN requires a number as the second argument".to_string()),
    };
    let factor = 10.0f64.powi(digits);
    Ok(CellValue::Number((num * factor).floor() / factor))
}

pub fn ceiling(args: &[CellValue]) -> Result<CellValue, String> {
    if args.len() != 1 {
        return Err("CEILING requires 1 argument".to_string());
    }
    let num = match args[0] {
        CellValue::Number(n) => n,
        _ => return Err("CEILING requires a number".to_string()),
    };
    Ok(CellValue::Number(num.ceil()))
}

pub fn floor(args: &[CellValue]) -> Result<CellValue, String> {
    if args.len() != 1 {
        return Err("FLOOR requires 1 argument".to_string());
    }
    let num = match args[0] {
        CellValue::Number(n) => n,
        _ => return Err("FLOOR requires a number".to_string()),
    };
    Ok(CellValue::Number(num.floor()))
}

pub fn trunc(args: &[CellValue]) -> Result<CellValue, String> {
    if args.len() != 1 {
        return Err("TRUNC requires 1 argument".to_string());
    }
    let num = match args[0] {
        CellValue::Number(n) => n,
        _ => return Err("TRUNC requires a number".to_string()),
    };
    Ok(CellValue::Number(num.trunc()))
}
