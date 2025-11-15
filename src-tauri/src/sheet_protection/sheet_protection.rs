use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheetProtection {
    pub enabled: bool,
    pub password: Option<String>,
}
