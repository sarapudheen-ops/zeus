#![cfg_attr(
  all(not(debug_assertions), target_os = "windows"),
  windows_subsystem = "windows"
)]

mod engine;
use app::commands::{AppState, Sheet, Workbook};
use std::collections::HashMap;
use std::sync::Mutex;

#[tauri::command]
fn evaluate_sheet_cmd(sheet: engine::types::SheetSnapshot) -> engine::types::EvaluationResult {
    engine::evaluate_sheet(sheet)
}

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
      }),
  };

  tauri::Builder::default()
    .manage(state)
    .invoke_handler(tauri::generate_handler![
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
        evaluate_sheet_cmd
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
