use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellComment {
    pub id: String,
    pub author: String,
    pub text: String,
    pub replies: Vec<CellComment>,
}
