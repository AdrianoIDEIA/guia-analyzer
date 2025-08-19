mod commands;
mod models;

use commands::{load_file, get_rows, get_kpis, AppState};
use std::sync::Mutex;

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            load_file,
            get_rows,
            get_kpis
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}