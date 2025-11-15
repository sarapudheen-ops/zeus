use crate::data::CellValue;
use crate::formula::parser::{FormulaParser, Rule};
use pest::Parser;

pub fn evaluate(formula: &str) -> Result<CellValue, String> {
    let pairs = FormulaParser::parse(Rule::formula, formula).map_err(|e| e.to_string())?;
    let pair = pairs.into_iter().next().unwrap();
    let expr = pair.into_inner().next().unwrap();
    eval_expr(expr)
}

fn eval_expr(pair: pest::iterators::Pair<Rule>) -> Result<CellValue, String> {
    let mut result = 0.0;
    let mut op = '+';
    for term in pair.into_inner() {
        match term.as_rule() {
            Rule::infix => {
                let mut term_result = 0.0;
                let mut term_op = '+';
                for factor in term.into_inner() {
                    match factor.as_rule() {
                        Rule::primary => {
                            let primary = factor.into_inner().next().unwrap();
                            let value = match primary.as_rule() {
                                Rule::number => primary.as_str().parse::<f64>().unwrap(),
                                _ => return Err("Unsupported primary expression".to_string()),
                            };
                            match term_op {
                                '+' => term_result += value,
                                '-' => term_result -= value,
                                _ => unreachable!(),
                            }
                        }
                        Rule::add | Rule::subtract => term_op = factor.as_str().chars().next().unwrap(),
                        _ => unreachable!(),
                    }
                }
                match op {
                    '+' => result += term_result,
                    '-' => result -= term_result,
                    '*' => result *= term_result,
                    '/' => result /= term_result,
                    _ => unreachable!(),
                }
            }
            Rule::multiply | Rule::divide => op = term.as_str().chars().next().unwrap(),
            _ => unreachable!(),
        }
    }
    Ok(CellValue::Number(result))
}
