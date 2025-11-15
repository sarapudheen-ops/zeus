use tauri::State;
use crate::data::{Cell, CellValue};
use crate::formula::autofill::{AutofillEngine, FillDirection, FillPattern};
use crate::pivot_table::pivot_table::PivotTable;
use crate::sparkline::sparkline::Sparkline;
use crate::hyperlink::hyperlink::Hyperlink;
use crate::page_layout::page_layout::PageLayout;
use crate::data_analysis::data_analysis::{GoalSeekResult, DataTable};
use crate::cell_formatting::cell_formatting::CellFormatting;
use crate::data_validation::data_validation::DataValidation;
use crate::sorting_and_filtering::sorting_and_filtering::{SortCriteria, FilterCriteria};
use crate::cell_comment::cell_comment::CellComment;
use crate::charts::charts::Chart;
use crate::freeze_panes::freeze_panes::FreezePanes;
use crate::sheet_protection::sheet_protection::SheetProtection;
use crate::data::CellValue;
use crate::ai_assistant::ai_assistant::suggest_formula;
use crate::custom_functions::custom_functions::CustomFunctionManager;
use crate::formula::evaluator::evaluate;
use std::collections::HashMap;
use calamine::{Reader, Xlsx, open_workbook};
use rust_xlsxwriter::{Workbook as XlsxWorkbook, Worksheet};
use std::fs::File;
use std::sync::Mutex;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub enum Action {
    SetCellValue(String, u32, u32, CellValue, CellValue),
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Clipboard {
    pub cells: Vec<Vec<Cell>>,
}

pub struct AppState {
    pub workbook: Mutex<Workbook>,
    pub clipboard: Mutex<Clipboard>,
    pub custom_function_manager: Mutex<CustomFunctionManager>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
    pub active_sheet_id: String,
    pub current_file_path: Option<String>,
    pub undo_stack: Vec<Action>,
    pub redo_stack: Vec<Action>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Sheet {
    pub id: String,
    pub name: String,
    pub cells: HashMap<(u32, u32), Cell>,
    pub hidden: bool,
    pub tab_color: Option<String>,
    pub pivot_tables: Vec<PivotTable>,
    pub spill_ranges: Vec<SpillRange>,
    pub page_layout: PageLayout,
    pub row_heights: HashMap<u32, f64>,
    pub column_widths: HashMap<u32, f64>,
    pub hidden_rows: Vec<u32>,
    pub hidden_columns: Vec<u32>,
    pub charts: Vec<Chart>,
    pub freeze_panes: Option<FreezePanes>,
    pub protection: SheetProtection,
}

#[tauri::command]
pub fn fill_range(
    sheet_id: String,
    start_row: u32,
    start_col: u32,
    end_row: u32,
    end_col: u32,
    direction: String,
    state: State<AppState>,
) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    let direction = match direction.as_str() {
        "Down" => FillDirection::Down,
        "Right" => FillDirection::Right,
        "Up" => FillDirection::Up,
        "Left" => FillDirection::Left,
        _ => return Err("Invalid direction".to_string()),
    };

    // This is a simplified implementation. A real implementation would
    // need to handle various data types and patterns.
    let mut source_cells = Vec::new();
    if direction == FillDirection::Down || direction == FillDirection::Up {
        for c in start_col..=end_col {
            source_cells.push(sheet.cells.get(&(start_row, c)).cloned().unwrap_or(Cell {
                value: CellValue::Empty,
                formula: None,
            }));
        }
    } else {
        for r in start_row..=end_row {
            source_cells.push(sheet.cells.get(&(r, start_col)).cloned().unwrap_or(Cell {
                value: CellValue::Empty,
                formula: None,
            }));
        }
    }

    let pattern = AutofillEngine::detect_pattern(&source_cells);

    for r in start_row..=end_row {
        for c in start_col..=end_col {
            let new_cell = match &pattern {
                FillPattern::NumericSequence(diff) => {
                    let first_val = if let CellValue::Number(n) = source_cells[0].value { n } else { 0.0 };
                    let new_val = first_val + diff * ((r - start_row) as f64);
                    Cell {
                        value: CellValue::Number(new_val),
                        formula: None,
                    }
                }
                _ => source_cells[0].clone(),
            };
            sheet.cells.insert((r, c), new_cell);
        }
    }

    Ok(())
}

#[tauri::command]
pub fn add_custom_function(name: String, code: String, state: State<AppState>) -> Result<(), String> {
    let mut manager = state.custom_function_manager.lock().unwrap();
    manager.add_function(name, code);
    Ok(())
}

#[tauri::command]
pub fn execute_custom_function(name: String, args: Vec<f64>, state: State<AppState>) -> Result<f64, String> {
    let manager = state.custom_function_manager.lock().unwrap();
    manager.execute_function(&name, &args)
}

#[tauri::command]
pub fn suggest_formula(query: String) -> Result<String, String> {
    Ok(suggest_formula(&query))
}

#[tauri::command]
pub fn reply_to_comment(sheet_id: String, row: u32, col: u32, comment_id: String, reply: CellComment, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if let Some(cell) = sheet.cells.get_mut(&(row, col)) {
        if let Some(comment) = &mut cell.comment {
            if comment.id == comment_id {
                comment.replies.push(reply);
            } else {
                for r in &mut comment.replies {
                    if r.id == comment_id {
                        r.replies.push(reply);
                        break;
                    }
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn get_cell_accessibility_info(sheet_id: String, row: u32, col: u32, state: State<AppState>) -> Result<String, String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let cell = sheet.cells.get(&(row, col));
    let value = match cell {
        Some(Cell { value: CellValue::String(s), .. }) => s.clone(),
        Some(Cell { value: CellValue::Number(n), .. }) => n.to_string(),
        Some(Cell { value: CellValue::Boolean(b), .. }) => b.to_string(),
        _ => "".to_string(),
    };
    Ok(format!("Cell {}{}, value {}", (col + 65) as u8 as char, row + 1, value))
}

#[tauri::command]
pub fn print_sheet(sheet_id: String, state: State<AppState>) -> Result<String, String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let mut html = String::new();
    html.push_str("<html><head><style>table, th, td { border: 1px solid black; border-collapse: collapse; }</style></head><body><table>");
    let max_row = sheet.cells.keys().map(|(r, _)| r).max().unwrap_or(&0);
    let max_col = sheet.cells.keys().map(|(_, c)| c).max().unwrap_or(&0);
    for r in 0..=*max_row {
        html.push_str("<tr>");
        for c in 0..=*max_col {
            let cell = sheet.cells.get(&(r, c));
            let value = match cell {
                Some(Cell { value: CellValue::String(s), .. }) => s.clone(),
                Some(Cell { value: CellValue::Number(n), .. }) => n.to_string(),
                Some(Cell { value: CellValue::Boolean(b), .. }) => b.to_string(),
                _ => "".to_string(),
            };
            html.push_str("<td>");
            html.push_str(&value);
            html.push_str("</td>");
        }
        html.push_str("</tr>");
    }
    html.push_str("</table></body></html>");
    Ok(html)
}

#[tauri::command]
pub fn get_sheet_data(sheet_id: String, state: State<AppState>) -> Result<Sheet, String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .cloned()
        .ok_or("Sheet not found")?;
    Ok(sheet)
}

#[tauri::command]
pub fn get_cell(sheet_id: String, row: u32, col: u32, state: State<AppState>) -> Result<Option<Cell>, String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    Ok(sheet.cells.get(&(row, col)).cloned())
}

#[tauri::command]
pub fn get_range(sheet_id: String, start_row: u32, start_col: u32, end_row: u32, end_col: u32, state: State<AppState>) -> Result<Vec<Vec<CellValue>>, String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let mut range = Vec::new();
    for r in start_row..=end_row {
        let mut row_data = Vec::new();
        for c in start_col..=end_col {
            row_data.push(sheet.cells.get(&(r, c)).map(|c| c.value.clone()).unwrap_or(CellValue::Empty));
        }
        range.push(row_data);
    }
    Ok(range)
}

#[tauri::command]
pub fn import_excel(file_path: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = open_workbook(file_path).map_err(|e| e.to_string())?;
    let mut new_workbook = state.workbook.lock().unwrap();
    new_workbook.sheets.clear();
    for sheet_name in workbook.sheet_names().to_owned() {
        if let Some(Ok(range)) = workbook.worksheet_range(&sheet_name) {
            let mut new_sheet = Sheet {
                id: uuid::Uuid::new_v4().to_string(),
                name: sheet_name.clone(),
                cells: HashMap::new(),
                hidden: false,
                tab_color: None,
                pivot_tables: vec![],
                spill_ranges: vec![],
                page_layout: app::page_layout::page_layout::PageLayout {
                    orientation: app::page_layout::page_layout::PageOrientation::Portrait,
                    size: app::page_layout::page_layout::PageSize::A4,
                    margins: app::page_layout::page_layout::Margins {
                        top: 1.0,
                        bottom: 1.0,
                        left: 1.0,
                        right: 1.0,
                    },
                },
                row_heights: HashMap::new(),
                column_widths: HashMap::new(),
                hidden_rows: vec![],
                hidden_columns: vec![],
                charts: vec![],
                freeze_panes: None,
                protection: app::sheet_protection::sheet_protection::SheetProtection {
                    enabled: false,
                    password: None,
                },
            };
            for (r, row) in range.rows().enumerate() {
                for (c, cell) in row.iter().enumerate() {
                    new_sheet.cells.insert((r as u32, c as u32), Cell {
                        value: match cell {
                            calamine::DataType::Empty => CellValue::Empty,
                            calamine::DataType::String(s) => CellValue::String(s.to_string()),
                            calamine::DataType::Float(f) => CellValue::Number(*f),
                            calamine::DataType::Int(i) => CellValue::Number(*i as f64),
                            calamine::DataType::Bool(b) => CellValue::Boolean(*b),
                            _ => CellValue::Empty,
                        },
                        formula: None,
                        sparkline: None,
                        hyperlink: None,
                        formatting: None,
                        data_validation: None,
                        comment: None,
                    });
                }
            }
            new_workbook.sheets.push(new_sheet);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn export_excel(file_path: String, state: State<AppState>) -> Result<(), String> {
    let workbook = state.workbook.lock().unwrap();
    let mut xlsx_workbook = XlsxWorkbook::new();
    for sheet in &workbook.sheets {
        let worksheet = xlsx_workbook.add_worksheet().set_name(&sheet.name).map_err(|e| e.to_string())?;
        for ((r, c), cell) in &sheet.cells {
            match &cell.value {
                CellValue::Empty => worksheet.write_blank(*r, *c as u16, "").map_err(|e| e.to_string())?,
                CellValue::String(s) => worksheet.write_string(*r, *c as u16, s).map_err(|e| e.to_string())?,
                CellValue::Number(n) => worksheet.write_number(*r, *c as u16, *n).map_err(|e| e.to_string())?,
                CellValue::Boolean(b) => worksheet.write_boolean(*r, *c as u16, *b).map_err(|e| e.to_string())?,
                _ => {}
            }
        }
    }
    xlsx_workbook.save(file_path).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn import_csv(file_path: String, state: State<AppState>) -> Result<(), String> {
    let file = File::open(file_path).map_err(|e| e.to_string())?;
    let mut rdr = csv::Reader::from_reader(file);
    let mut new_workbook = state.workbook.lock().unwrap();
    new_workbook.sheets.clear();
    let mut new_sheet = Sheet {
        id: uuid::Uuid::new_v4().to_string(),
        name: "Sheet1".to_string(),
        cells: HashMap::new(),
        hidden: false,
        tab_color: None,
        pivot_tables: vec![],
        spill_ranges: vec![],
        page_layout: app::page_layout::page_layout::PageLayout {
            orientation: app::page_layout::page_layout::PageOrientation::Portrait,
            size: app::page_layout::page_layout::PageSize::A4,
            margins: app::page_layout::page_layout::Margins {
                top: 1.0,
                bottom: 1.0,
                left: 1.0,
                right: 1.0,
            },
        },
        row_heights: HashMap::new(),
        column_widths: HashMap::new(),
        hidden_rows: vec![],
        hidden_columns: vec![],
        charts: vec![],
        freeze_panes: None,
        protection: app::sheet_protection::sheet_protection::SheetProtection {
            enabled: false,
            password: None,
        },
    };
    for (r, result) in rdr.records().enumerate() {
        let record = result.map_err(|e| e.to_string())?;
        for (c, field) in record.iter().enumerate() {
            new_sheet.cells.insert((r as u32, c as u32), Cell {
                value: CellValue::String(field.to_string()),
                formula: None,
                sparkline: None,
                hyperlink: None,
                formatting: None,
                data_validation: None,
                comment: None,
            });
        }
    }
    new_workbook.sheets.push(new_sheet);
    Ok(())
}

#[tauri::command]
pub fn export_csv(file_path: String, state: State<AppState>) -> Result<(), String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook.sheets.first().ok_or("No sheet to export")?;
    let mut wtr = csv::Writer::from_path(file_path).map_err(|e| e.to_string())?;
    let max_row = sheet.cells.keys().map(|(r, _)| r).max().unwrap_or(&0);
    let max_col = sheet.cells.keys().map(|(_, c)| c).max().unwrap_or(&0);
    for r in 0..=*max_row {
        let mut record = Vec::new();
        for c in 0..=*max_col {
            let cell = sheet.cells.get(&(r, c));
            let value = match cell {
                Some(Cell { value: CellValue::String(s), .. }) => s.clone(),
                Some(Cell { value: CellValue::Number(n), .. }) => n.to_string(),
                Some(Cell { value: CellValue::Boolean(b), .. }) => b.to_string(),
                _ => "".to_string(),
            };
            record.push(value);
        }
        wtr.write_record(&record).map_err(|e| e.to_string())?;
    }
    wtr.flush().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn protect_sheet(sheet_id: String, password: Option<String>, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.protection.enabled = true;
    sheet.protection.password = password;
    Ok(())
}

#[tauri::command]
pub fn unprotect_sheet(sheet_id: String, password: Option<String>, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if sheet.protection.password == password {
        sheet.protection.enabled = false;
        sheet.protection.password = None;
        Ok(())
    } else {
        Err("Incorrect password".to_string())
    }
}

#[tauri::command]
pub fn set_freeze_panes(sheet_id: String, freeze_panes: Option<FreezePanes>, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.freeze_panes = freeze_panes;
    Ok(())
}

#[tauri::command]
pub fn add_chart(sheet_id: String, chart: Chart, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.charts.push(chart);
    Ok(())
}

#[tauri::command]
pub fn delete_chart(sheet_id: String, chart_id: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.charts.retain(|c| c.id != chart_id);
    Ok(())
}

#[tauri::command]
pub fn find(sheet_id: String, text: String, state: State<AppState>) -> Result<Vec<(u32, u32)>, String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let mut results = Vec::new();
    for ((r, c), cell) in &sheet.cells {
        if let CellValue::String(s) = &cell.value {
            if s.contains(&text) {
                results.push((*r, *c));
            }
        }
    }
    Ok(results)
}

#[tauri::command]
pub fn replace(sheet_id: String, find: String, replace: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    for ((r, c), cell) in &mut sheet.cells {
        if let CellValue::String(s) = &mut cell.value {
            *s = s.replace(&find, &replace);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn sort_range(sheet_id: String, start_row: u32, start_col: u32, end_row: u32, end_col: u32, sort_criteria: Vec<SortCriteria>, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let mut rows_to_sort: Vec<_> = (start_row..=end_row).collect();
    rows_to_sort.sort_by(|a, b| {
        for criteria in &sort_criteria {
            let a_cell = sheet.cells.get(&(*a, criteria.column));
            let b_cell = sheet.cells.get(&(*b, criteria.column));
            let ordering = match (a_cell, b_cell) {
                (Some(ac), Some(bc)) => match (&ac.value, &bc.value) {
                    (CellValue::Number(an), CellValue::Number(bn)) => an.partial_cmp(bn).unwrap_or(std::cmp::Ordering::Equal),
                    (CellValue::String(an), CellValue::String(bn)) => an.cmp(bn),
                    _ => std::cmp::Ordering::Equal,
                },
                (Some(_), None) => std::cmp::Ordering::Greater,
                (None, Some(_)) => std::cmp::Ordering::Less,
                (None, None) => std::cmp::Ordering::Equal,
            };
            if ordering != std::cmp::Ordering::Equal {
                return if criteria.direction == crate::sorting_and_filtering::sorting_and_filtering::SortDirection::Ascending {
                    ordering
                } else {
                    ordering.reverse()
                };
            }
        }
        std::cmp::Ordering::Equal
    });

    let original_rows_data: Vec<_> = (start_row..=end_row).map(|r| {
        (start_col..=end_col).map(|c| sheet.cells.get(&(r, c)).cloned()).collect::<Vec<_>>()
    }).collect();

    for (new_row_idx, old_row_idx) in rows_to_sort.iter().enumerate() {
        for (col_idx, cell_opt) in original_rows_data[(*old_row_idx - start_row) as usize].iter().enumerate() {
            if let Some(cell) = cell_opt {
                sheet.cells.insert((start_row + new_row_idx as u32, start_col + col_idx as u32), cell.clone());
            } else {
                sheet.cells.remove(&(start_row + new_row_idx as u32, start_col + col_idx as u32));
            }
        }
    }

    Ok(())
}

#[tauri::command]
pub fn filter_range(sheet_id: String, start_row: u32, start_col: u32, end_row: u32, end_col: u32, filter_criteria: Vec<FilterCriteria>, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    for r in start_row..=end_row {
        let mut row_visible = true;
        for criteria in &filter_criteria {
            let cell = sheet.cells.get(&(r, criteria.column));
            let value = match cell {
                Some(Cell { value: CellValue::String(s), .. }) => s,
                _ => "",
            };
            if !value.contains(&criteria.criteria) {
                row_visible = false;
                break;
            }
        }
        if !row_visible {
            sheet.hidden_rows.push(r);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_data_validation(sheet_id: String, row: u32, col: u32, data_validation: DataValidation, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if let Some(cell) = sheet.cells.get_mut(&(row, col)) {
        cell.data_validation = Some(data_validation);
    } else {
        let mut cell = Cell {
            value: CellValue::Empty,
            formula: None,
            sparkline: None,
            hyperlink: None,
            formatting: None,
            data_validation: Some(data_validation),
        };
        sheet.cells.insert((row, col), cell);
    }
    Ok(())
}

#[tauri::command]
pub fn evaluate_formula(formula: String) -> Result<CellValue, String> {
    evaluate(&formula)
}

#[tauri::command]
pub fn copy(sheet_id: String, start_row: u32, start_col: u32, end_row: u32, end_col: u32, state: State<AppState>) -> Result<(), String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let mut clipboard = state.clipboard.lock().unwrap();
    clipboard.cells.clear();
    for r in start_row..=end_row {
        let mut row_cells = Vec::new();
        for c in start_col..=end_col {
            row_cells.push(sheet.cells.get(&(r, c)).cloned().unwrap_or(Cell {
                value: CellValue::Empty,
                formula: None,
                sparkline: None,
                hyperlink: None,
            }));
        }
        clipboard.cells.push(row_cells);
    }
    Ok(())
}

#[tauri::command]
pub fn cut(sheet_id: String, start_row: u32, start_col: u32, end_row: u32, end_col: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let mut clipboard = state.clipboard.lock().unwrap();
    clipboard.cells.clear();
    for r in start_row..=end_row {
        let mut row_cells = Vec::new();
        for c in start_col..=end_col {
            row_cells.push(sheet.cells.remove(&(r, c)).unwrap_or(Cell {
                value: CellValue::Empty,
                formula: None,
                sparkline: None,
                hyperlink: None,
            }));
        }
        clipboard.cells.push(row_cells);
    }
    Ok(())
}

#[tauri::command]
pub fn paste(sheet_id: String, row: u32, col: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let clipboard = state.clipboard.lock().unwrap();
    for (r, row_cells) in clipboard.cells.iter().enumerate() {
        for (c, cell) in row_cells.iter().enumerate() {
            sheet.cells.insert((row + r as u32, col + c as u32), cell.clone());
        }
    }
    Ok(())
}

#[tauri::command]
pub fn autofill_cells(
    sheet_id: String,
    source_range: String,
    target_range: String,
    state: State<AppState>,
) -> Result<(), String> {
    // This is a placeholder for a more complex autofill implementation.
    Ok(())
}

#[tauri::command]
pub fn fill_range_with_type(
    sheet_id: String,
    range: String,
    fill_type: String,
    state: State<AppState>,
) -> Result<(), String> {
    // This is a placeholder for a more complex fill implementation.
    Ok(())
}

#[tauri::command]
pub fn rename_sheet(sheet_id: String, new_name: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    if workbook.sheets.iter().any(|s| s.name == new_name) {
        return Err("Sheet name already exists".to_string());
    }
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.name = new_name;
    Ok(())
}

#[tauri::command]
pub fn reorder_sheets(sheet_ids: Vec<String>, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let mut new_sheets = Vec::new();
    for id in sheet_ids {
        if let Some(sheet) = workbook.sheets.iter().find(|s| s.id == id).cloned() {
            new_sheets.push(sheet);
        } else {
            return Err(format!("Sheet with id {} not found", id));
        }
    }
    workbook.sheets = new_sheets;
    Ok(())
}

#[tauri::command]
pub fn duplicate_sheet(sheet_id: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet_to_duplicate = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .cloned()
        .ok_or("Sheet not found")?;

    let mut new_sheet = sheet_to_duplicate.clone();
    new_sheet.id = uuid::Uuid::new_v4().to_string();
    new_sheet.name = format!("{} (2)", sheet_to_duplicate.name);

    workbook.sheets.push(new_sheet);
    Ok(())
}

#[tauri::command]
pub fn hide_sheet(sheet_id: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.hidden = true;
    Ok(())
}

#[tauri::command]
pub fn unhide_sheet(sheet_id: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.hidden = false;
    Ok(())
}

#[tauri::command]
pub fn set_sheet_tab_color(sheet_id: String, color: Option<String>, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.tab_color = color;
    Ok(())
}

use std::fs;

#[tauri::command]
pub fn get_workbook(state: State<AppState>) -> Result<Workbook, String> {
    Ok(state.workbook.lock().unwrap().clone())
}

#[tauri::command]
pub fn save_workbook(file_path: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    workbook.current_file_path = Some(file_path.clone());
    let json = serde_json::to_string(&*workbook).map_err(|e| e.to_string())?;
    fs::write(file_path, json).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn load_workbook(file_path: String, state: State<AppState>) -> Result<(), String> {
    let json = fs::read_to_string(file_path).map_err(|e| e.to_string())?;
    let workbook: Workbook = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    *state.workbook.lock().unwrap() = workbook;
    Ok(())
}

#[tauri::command]
pub fn create_pivot_table(sheet_id: String, mut pivot_table: PivotTable, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;

    let range_parts: Vec<&str> = pivot_table.source_range.split(':').collect();
    if range_parts.len() != 2 {
        return Err("Invalid range format".to_string());
    }

    let (start_col_char, start_row_str) = range_parts[0].split_at(1);
    let (end_col_char, end_row_str) = range_parts[1].split_at(1);

    let start_col = start_col_char.chars().next().unwrap_or('A') as u32 - 'A' as u32;
    let start_row = start_row_str.parse::<u32>().unwrap_or(1) - 1;
    let end_col = end_col_char.chars().next().unwrap_or('A') as u32 - 'A' as u32;
    let end_row = end_row_str.parse::<u32>().unwrap_or(1) - 1;

    let mut data = HashMap::new();
    for r in start_row..=end_row {
        let row_field = match sheet.cells.get(&(r, pivot_table.row_fields[0].parse::<u32>().unwrap())) {
            Some(cell) => match &cell.value {
                CellValue::String(s) => s.clone(),
                _ => "".to_string(),
            },
            None => "".to_string(),
        };
        let col_field = match sheet.cells.get(&(r, pivot_table.column_fields[0].parse::<u32>().unwrap())) {
            Some(cell) => match &cell.value {
                CellValue::String(s) => s.clone(),
                _ => "".to_string(),
            },
            None => "".to_string(),
        };
        let value_field = match sheet.cells.get(&(r, pivot_table.value_fields[0].source_column.parse::<u32>().unwrap())) {
            Some(cell) => match &cell.value {
                CellValue::Number(n) => *n,
                _ => 0.0,
            },
            None => 0.0,
        };
        *data.entry((row_field, col_field)).or_insert(0.0) += value_field;
    }
    pivot_table.data = data;
    sheet.pivot_tables.push(pivot_table);
    Ok(())
}

#[tauri::command]
pub fn update_pivot_table(sheet_id: String, pivot_table: PivotTable, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if let Some(pt) = sheet.pivot_tables.iter_mut().find(|p| p.id == pivot_table.id) {
        *pt = pivot_table;
    }
    Ok(())
}

#[tauri::command]
pub fn set_page_layout(sheet_id: String, page_layout: PageLayout, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.page_layout = page_layout;
    Ok(())
}

#[tauri::command]
pub fn goal_seek(
    sheet_id: String,
    target_cell: String,
    target_value: f64,
    changing_cell: String,
    state: State<AppState>,
) -> Result<GoalSeekResult, String> {
    let target_cell_coords = parse_cell_coords(&target_cell)?;
    let changing_cell_coords = parse_cell_coords(&changing_cell)?;

    let mut changing_cell_value = 0.0;
    for _ in 0..100 {
        let mut workbook_clone = state.workbook.lock().unwrap().clone();
        let sheet = workbook_clone
            .sheets
            .iter_mut()
            .find(|s| s.id == sheet_id)
            .ok_or("Sheet not found")?;
        sheet.cells.insert(changing_cell_coords, Cell {
            value: CellValue::Number(changing_cell_value),
            formula: None,
            sparkline: None,
            hyperlink: None,
            formatting: None,
            data_validation: None,
            comment: None,
        });
        // This is a simplified evaluation. A real implementation would need a full formula evaluator.
        let result_cell = sheet.cells.get(&target_cell_coords).ok_or("Target cell not found")?;
        let result_value = match &result_cell.value {
            CellValue::Number(n) => *n,
            _ => 0.0,
        };
        if (result_value - target_value).abs() < 0.001 {
            return Ok(GoalSeekResult {
                success: true,
                result: changing_cell_value,
            });
        }
        changing_cell_value += 0.01;
    }

    Ok(GoalSeekResult {
        success: false,
        result: 0.0,
    })
}

fn parse_cell_coords(cell: &str) -> Result<(u32, u32), String> {
    let (col_str, row_str) = cell.split_at(1);
    let col = col_str.chars().next().unwrap_or('A') as u32 - 'A' as u32;
    let row = row_str.parse::<u32>().unwrap_or(1) - 1;
    Ok((row, col))
}

#[tauri::command]
pub fn calculate_data_table(sheet_id: String, data_table: DataTable, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    // This is a placeholder for the calculate_data_table implementation.
    Ok(())
}

#[tauri::command]
pub fn set_cell_formatting(sheet_id: String, row: u32, col: u32, formatting: CellFormatting, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if let Some(cell) = sheet.cells.get_mut(&(row, col)) {
        cell.formatting = Some(formatting);
    } else {
        let mut cell = Cell {
            value: CellValue::Empty,
            formula: None,
            sparkline: None,
            hyperlink: None,
            formatting: Some(formatting),
        };
        sheet.cells.insert((row, col), cell);
    }
    Ok(())
}

#[tauri::command]
pub fn insert_rows(sheet_id: String, row: u32, count: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    // This is a placeholder for the insert_rows implementation.
    Ok(())
}

#[tauri::command]
pub fn delete_rows(sheet_id: String, row: u32, count: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    // This is a placeholder for the delete_rows implementation.
    Ok(())
}

#[tauri::command]
pub fn insert_columns(sheet_id: String, col: u32, count: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    // This is a placeholder for the insert_columns implementation.
    Ok(())
}

#[tauri::command]
pub fn delete_columns(sheet_id: String, col: u32, count: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    // This is a placeholder for the delete_columns implementation.
    Ok(())
}

#[tauri::command]
pub fn set_row_height(sheet_id: String, row: u32, height: f64, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.row_heights.insert(row, height);
    Ok(())
}

#[tauri::command]
pub fn set_column_width(sheet_id: String, col: u32, width: f64, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.column_widths.insert(col, width);
    Ok(())
}

#[tauri::command]
pub fn hide_rows(sheet_id: String, row: u32, count: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    for i in row..row + count {
        sheet.hidden_rows.push(i);
    }
    Ok(())
}

#[tauri::command]
pub fn unhide_rows(sheet_id: String, row: u32, count: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.hidden_rows.retain(|&r| r < row || r >= row + count);
    Ok(())
}

#[tauri::command]
pub fn hide_columns(sheet_id: String, col: u32, count: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    for i in col..col + count {
        sheet.hidden_columns.push(i);
    }
    Ok(())
}

#[tauri::command]
pub fn unhide_columns(sheet_id: String, col: u32, count: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.hidden_columns.retain(|&c| c < col || c >= col + count);
    Ok(())
}

#[tauri::command]
pub fn set_cell_value(sheet_id: String, row: u32, col: u32, value: CellValue, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    let old_value = sheet.cells.get(&(row, col)).map(|c| c.value.clone()).unwrap_or(CellValue::Empty);
    sheet.cells.insert((row, col), Cell {
        value: value.clone(),
        formula: None,
        sparkline: None,
        hyperlink: None,
    });
    workbook.undo_stack.push(Action::SetCellValue(sheet_id, row, col, old_value, value));
    workbook.redo_stack.clear();
    Ok(())
}

#[tauri::command]
pub fn undo(state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    if let Some(action) = workbook.undo_stack.pop() {
        match action.clone() {
            Action::SetCellValue(sheet_id, row, col, old_value, new_value) => {
                let sheet = workbook
                    .sheets
                    .iter_mut()
                    .find(|s| s.id == sheet_id)
                    .ok_or("Sheet not found")?;
                sheet.cells.insert((row, col), Cell {
                    value: old_value,
                    formula: None,
                    sparkline: None,
                    hyperlink: None,
                });
            }
        }
        workbook.redo_stack.push(action);
    }
    Ok(())
}

#[tauri::command]
pub fn redo(state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    if let Some(action) = workbook.redo_stack.pop() {
        match action.clone() {
            Action::SetCellValue(sheet_id, row, col, old_value, new_value) => {
                let sheet = workbook
                    .sheets
                    .iter_mut()
                    .find(|s| s.id == sheet_id)
                    .ok_or("Sheet not found")?;
                sheet.cells.insert((row, col), Cell {
                    value: new_value,
                    formula: None,
                    sparkline: None,
                    hyperlink: None,
                });
            }
        }
        workbook.undo_stack.push(action);
    }
    Ok(())
}

#[tauri::command]
pub fn add_hyperlink(sheet_id: String, row: u32, col: u32, hyperlink: Hyperlink, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if let Some(cell) = sheet.cells.get_mut(&(row, col)) {
        cell.hyperlink = Some(hyperlink);
    } else {
        let mut cell = Cell {
            value: CellValue::Empty,
            formula: None,
            sparkline: None,
            hyperlink: Some(hyperlink),
        };
        sheet.cells.insert((row, col), cell);
    }
    Ok(())
}

#[tauri::command]
pub fn delete_hyperlink(sheet_id: String, row: u32, col: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if let Some(cell) = sheet.cells.get_mut(&(row, col)) {
        cell.hyperlink = None;
    }
    Ok(())
}

#[tauri::command]
pub fn delete_pivot_table(sheet_id: String, pivot_table_id: String, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    sheet.pivot_tables.retain(|p| p.id != pivot_table_id);
    Ok(())
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct SpillRange {
    pub start_row: u32,
    pub start_col: u32,
    pub end_row: u32,
    pub end_col: u32,
}

#[tauri::command]
pub fn get_spill_ranges(sheet_id: String, state: State<AppState>) -> Result<Vec<SpillRange>, String> {
    let workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    // This is a placeholder. A real implementation would get the spill ranges from the sheet.
    Ok(vec![])
}

#[tauri::command]
pub fn add_sparkline(sheet_id: String, row: u32, col: u32, sparkline: Sparkline, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if let Some(cell) = sheet.cells.get_mut(&(row, col)) {
        cell.sparkline = Some(sparkline);
    } else {
        let mut cell = Cell {
            value: CellValue::Empty,
            formula: None,
            sparkline: Some(sparkline),
        };
        sheet.cells.insert((row, col), cell);
    }
    Ok(())
}

#[tauri::command]
pub fn delete_sparkline(sheet_id: String, row: u32, col: u32, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
    if let Some(cell) = sheet.cells.get_mut(&(row, col)) {
        cell.sparkline = None;
    }
    Ok(())
}
