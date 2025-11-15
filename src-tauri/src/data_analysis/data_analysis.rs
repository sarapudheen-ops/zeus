use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalSeekResult {
    pub success: bool,
    pub result: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataTable {
    pub table_range: String,
    pub row_input: String,
    pub col_input: String,
}
