use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hyperlink {
    pub display: String,
    pub url: String,
}
