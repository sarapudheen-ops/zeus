#![cfg_attr(
  all(not(debug_assertions), target_os = "windows"),
  windows_subsystem = "windows"
)]

use app::commands::{AppState, Sheet, Workbook};
use std::collections::HashMap;
use std::sync::Mutex;

fn main() {
  let initial_sheet = Sheet {
      id: uuid::Uuid::new_v4().to_string(),
      name: "Sheet1".to_string(),
      cells: HashMap::new(),
      hidden: false,
      tab_color: None,
      pivot_tables: vec![],
      spill_ranges: vec![],
      page_layout: app::page_layout::page_layout::PageLayout {
          orientation: app::page_layout::page_layout::PageOrientation::Portrait,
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
          size: app::page_layout::page_layout::PageSize::A4,
          margins: app::page_layout::page_layout::Margins {
              top: 1.0,
              bottom: 1.0,
              left: 1.0,
              right: 1.0,
          },
      },
  };
  let active_sheet_id = initial_sheet.id.clone();
  let state = AppState {
      workbook: Mutex::new(Workbook {
          sheets: vec![initial_sheet],
          active_sheet_id,
          current_file_path: None,
          undo_stack: vec![],
          redo_stack: vec![],
      }),
      clipboard: Mutex::new(app::commands::Clipboard::default()),
      custom_function_manager: Mutex::new(app::custom_functions::custom_functions::CustomFunctionManager::new()),
  };

  tauri::Builder::default()
    .manage(state)
    .invoke_handler(tauri::generate_handler![
        app::ask_my_data::ask_my_data,
        app::commands::fill_range,
        app::commands::autofill_cells,
        app::commands::fill_range_with_type,
        app::commands::rename_sheet,
        app::commands::reorder_sheets,
        app::commands::duplicate_sheet,
        app::commands::hide_sheet,
        app::commands::unhide_sheet,
        app::commands::set_sheet_tab_color,
        app::commands::get_workbook,
        app::commands::save_workbook,
        app::commands::load_workbook,
        app::commands::create_pivot_table,
        app::commands::update_pivot_table,
        app::commands::delete_pivot_table,
        app::commands::get_spill_ranges,
        app::commands::add_sparkline,
        app::commands::delete_sparkline,
        app::commands::add_hyperlink,
        app::commands::delete_hyperlink,
        app::commands::set_page_layout,
        app::commands::print_sheet,
        app::commands::goal_seek,
        app::commands::calculate_data_table,
        app::commands::set_cell_formatting,
        app::commands::set_data_validation,
        app::commands::sort_range,
        app::commands::filter_range,
        app::commands::find,
        app::commands::replace,
        app::commands::insert_rows,
        app::commands::delete_rows,
        app::commands::insert_columns,
        app::commands::delete_columns,
        app::commands::set_row_height,
        app::commands::set_column_width,
        app::commands::hide_rows,
        app::commands::unhide_rows,
        app::commands::hide_columns,
        app::commands::unhide_columns,
        app::commands::add_chart,
        app::commands::delete_chart,
        app::commands::set_freeze_panes,
        app::commands::protect_sheet,
        app::commands::unprotect_sheet,
        app::commands::suggest_formula,
        app::commands::get_sheet_data,
        app::commands::get_cell,
        app::commands::get_range,
        app::commands::add_comment,
        app::commands::reply_to_comment,
        app::commands::import_excel,
        app::commands::export_excel,
        app::commands::import_csv,
        app::commands::export_csv,
        app::commands::set_cell_value,
        app::commands::undo,
        app::commands::redo,
        app::commands::copy,
        app::commands::cut,
        app::commands::paste,
        app::commands::evaluate_formula,
        app::commands::get_cell_accessibility_info,
        app::commands::add_custom_function,
        app::commands::execute_custom_function
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
