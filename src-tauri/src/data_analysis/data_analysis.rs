use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoalSeekResult {
    pub success: bool,
    pub result: f64,
}
