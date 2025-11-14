#![cfg_attr(
  all(not(debug_assertions), target_os = "windows"),
  windows_subsystem = "windows"
)]

use app::commands::{AppState, Workbook};
use std::collections::HashMap;
use std::sync::Mutex;

fn main() {
  let state = AppState {
      workbook: Mutex::new(Workbook {
          sheets: HashMap::new(),
      }),
  };

  tauri::Builder::default()
    .manage(state)
    .invoke_handler(tauri::generate_handler![
        app::commands::fill_range,
        app::commands::autofill_cells,
        app::commands::fill_range_with_type
    ])
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
