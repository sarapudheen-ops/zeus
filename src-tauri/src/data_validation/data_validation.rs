use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataValidation {
    pub rule: ValidationRule,
    pub allow_blank: bool,
    pub show_input_message: bool,
    pub show_error_alert: bool,
    pub prompt_title: String,
    pub prompt_body: String,
    pub error_title: String,
    pub error_body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationRule {
    WholeNumber,
    Decimal,
    List(Vec<String>),
    Date,
    Time,
    TextLength,
    Custom,
}
