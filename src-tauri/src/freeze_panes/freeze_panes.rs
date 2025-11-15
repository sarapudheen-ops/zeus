use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreezePanes {
    pub row: u32,
    pub column: u32,
}
