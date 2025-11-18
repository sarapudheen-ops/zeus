use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CellAddress {
    pub row: u32,
    pub col: u32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CellData {
    pub raw: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SheetSnapshot {
    pub cells: HashMap<String, CellData>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Value {
    Number(f64),
    String(String),
    Boolean(bool),
    Null,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EvaluationResult {
    pub values: HashMap<String, Value>,
    pub errors: HashMap<String, String>,
}
