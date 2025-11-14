use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotTable {
    pub id: String,
    pub source_range: String,
    pub row_fields: Vec<String>,
    pub column_fields: Vec<String>,
    pub value_fields: Vec<ValueField>,
    pub filter_fields: Vec<FilterField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValueField {
    pub source_column: String,
    pub aggregation: AggregationType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AggregationType {
    Sum,
    Count,
    Average,
    Min,
    Max,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterField {
    pub source_column: String,
    pub filter_values: Vec<String>,
}
