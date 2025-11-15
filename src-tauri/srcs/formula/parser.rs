use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "formula/grammar.pest"]
pub struct FormulaParser;
