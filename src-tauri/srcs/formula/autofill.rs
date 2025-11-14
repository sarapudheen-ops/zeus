use crate::data::{Cell, CellValue};

#[derive(Debug, PartialEq)]
pub enum FillPattern {
    NumericSequence(f64),
    DateSequence,
    TextPattern,
    Copy,
}

#[derive(Debug, PartialEq)]
pub enum FillDirection {
    Down,
    Right,
    Up,
    Left,
}

pub struct AutofillEngine;

impl AutofillEngine {
    pub fn detect_pattern(cells: &[Cell]) -> FillPattern {
        if cells.len() < 2 {
            return FillPattern::Copy;
        }

        let mut numbers = Vec::new();
        for cell in cells {
            if let CellValue::Number(n) = cell.value {
                numbers.push(n);
            }
        }

        if numbers.len() == cells.len() {
            let mut diffs = Vec::new();
            for i in 1..numbers.len() {
                diffs.push(numbers[i] - numbers[i-1]);
            }

            if diffs.iter().all(|&d| d == diffs[0]) {
                return FillPattern::NumericSequence(diffs[0]);
            }
        }

        FillPattern::Copy
    }
}
