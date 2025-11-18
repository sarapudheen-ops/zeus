pub mod types;

use std::collections::HashMap;
use types::{CellData, EvaluationResult, SheetSnapshot, Value};

// A stub for parsing formulas. For now, it's a placeholder.
fn parse_formula(formula: &str) -> Result<String, String> {
    // In a real implementation, this would parse the formula into an AST.
    // For this skeleton, we'll just return the formula as a string.
    Ok(formula.to_string())
}

// A simple evaluator stub.
fn evaluate_formula(parsed_formula: &str, _sheet: &SheetSnapshot) -> Result<Value, String> {
    // This is a placeholder for the real evaluation logic.
    // For now, we'll return a fixed value.
    Ok(Value::String(format!("Evaluated: {}", parsed_formula)))
}

pub fn evaluate_sheet(sheet: SheetSnapshot) -> EvaluationResult {
    let mut values = HashMap::new();
    let mut errors = HashMap::new();

    for (cell_address, cell_data) in &sheet.cells {
        if let Some(formula) = &cell_data.formula {
            match parse_formula(formula) {
                Ok(parsed_formula) => {
                    match evaluate_formula(&parsed_formula, &sheet) {
                        Ok(value) => {
                            values.insert(cell_address.clone(), value);
                        }
                        Err(error) => {
                            errors.insert(cell_address.clone(), error);
                        }
                    }
                }
                Err(error) => {
                    errors.insert(cell_address.clone(), error);
                }
            }
        } else {
            // If there's no formula, the raw value is the final value.
            // We'll try to parse it as a number, otherwise it's a string.
            if let Ok(number) = cell_data.raw.parse::<f64>() {
                values.insert(cell_address.clone(), Value::Number(number));
            } else if let Ok(boolean) = cell_data.raw.parse::<bool>() {
                values.insert(cell_address.clone(), Value::Boolean(boolean));
            } else {
                values.insert(cell_address.clone(), Value::String(cell_data.raw.clone()));
            }
        }
    }

    EvaluationResult { values, errors }
}
