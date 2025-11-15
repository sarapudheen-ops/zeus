use crate::sparkline::sparkline::Sparkline;
use crate::hyperlink::hyperlink::Hyperlink;
use crate::cell_formatting::cell_formatting::CellFormatting;
use crate::data_validation::data_validation::DataValidation;
use crate::cell_comment::cell_comment::CellComment;
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CellValue {
    Number(f64),
    String(String),
    Boolean(bool),
    Empty,
    Array(Vec<Vec<CellValue>>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub value: CellValue,
    pub formula: Option<String>,
    pub sparkline: Option<Sparkline>,
    pub hyperlink: Option<Hyperlink>,
    pub formatting: Option<CellFormatting>,
    pub data_validation: Option<DataValidation>,
    pub comment: Option<CellComment>,
}
