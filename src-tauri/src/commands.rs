use tauri::State;
use crate::data::{Cell, CellValue};
use crate::formula::autofill::{AutofillEngine, FillDirection, FillPattern};
use crate::pivot_table::pivot_table::PivotTable;
use crate::sparkline::sparkline::Sparkline;
use crate::hyperlink::hyperlink::Hyperlink;
use crate::page_layout::page_layout::PageLayout;
use crate::data_analysis::data_analysis::GoalSeekResult;
use std::collections::HashMap;
use std::sync::Mutex;

pub struct AppState {
    pub workbook: Mutex<Workbook>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Workbook {
    pub sheets: Vec<Sheet>,
    pub active_sheet_id: String,
    pub current_file_path: Option<String>,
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
pub fn create_pivot_table(sheet_id: String, pivot_table: PivotTable, state: State<AppState>) -> Result<(), String> {
    let mut workbook = state.workbook.lock().unwrap();
    let sheet = workbook
        .sheets
        .iter_mut()
        .find(|s| s.id == sheet_id)
        .ok_or("Sheet not found")?;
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
    // This is a placeholder for the goal seek implementation.
    Ok(GoalSeekResult {
        success: true,
        result: 0.0,
    })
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
