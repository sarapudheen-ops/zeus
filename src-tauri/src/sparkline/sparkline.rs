use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sparkline {
    pub data_range: String,
    pub sparkline_type: SparklineType,
    pub options: SparklineOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SparklineType {
    Line,
    Column,
    WinLoss,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SparklineOptions {
    pub line_color: String,
    pub fill_color: String,
    pub negative_color: String,
    pub high_point_color: String,
    pub low_point_color: String,
}
