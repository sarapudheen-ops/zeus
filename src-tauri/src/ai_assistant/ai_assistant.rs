pub fn suggest_formula(query: &str) -> String {
    if query.contains("average") {
        "AVERAGE(A1:A10)".to_string()
    } else if query.contains("sum") {
        "SUM(A1:A10)".to_string()
    } else {
        "".to_string()
    }
}
