use crate::data::CellValue;
use crate::formula::functions::functions::{transpose, sum, average, min, max, count, round, roundup, rounddown, ceiling, floor, trunc};
use std::collections::HashMap;

pub type FunctionImpl = fn(&[CellValue]) -> Result<CellValue, String>;

pub struct FunctionRegistry {
    functions: HashMap<String, FunctionImpl>,
}

impl FunctionRegistry {
    pub fn new() -> Self {
        let mut functions: HashMap<String, FunctionImpl> = HashMap::new();
        functions.insert("TRANSPOSE".to_string(), transpose);
        functions.insert("SUM".to_string(), sum);
        functions.insert("AVERAGE".to_string(), average);
        functions.insert("MIN".to_string(), min);
        functions.insert("MAX".to_string(), max);
        functions.insert("COUNT".to_string(), count);
        functions.insert("ROUND".to_string(), round);
        functions.insert("ROUNDUP".to_string(), roundup);
        functions.insert("ROUNDDOWN".to_string(), rounddown);
        functions.insert("CEILING".to_string(), ceiling);
        functions.insert("FLOOR".to_string(), floor);
        functions.insert("TRUNC".to_string(), trunc);
        Self { functions }
    }

    pub fn call(&self, name: &str, args: &[CellValue]) -> Result<CellValue, String> {
        if let Some(func) = self.functions.get(name) {
            func(args)
        } else {
            Err(format!("Function '{}' not found", name))
        }
    }
}
