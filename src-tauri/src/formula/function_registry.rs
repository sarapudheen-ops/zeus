use crate::data::CellValue;
use crate::formula::functions::functions::transpose;
use std::collections::HashMap;

pub type FunctionImpl = fn(&[CellValue]) -> Result<CellValue, String>;

pub struct FunctionRegistry {
    functions: HashMap<String, FunctionImpl>,
}

impl FunctionRegistry {
    pub fn new() -> Self {
        let mut functions: HashMap<String, FunctionImpl> = HashMap::new();
        functions.insert("TRANSPOSE".to_string(), transpose);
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
