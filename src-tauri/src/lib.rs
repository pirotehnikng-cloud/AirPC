mod scanner;

use scanner::{clean_paths, scan_all, CleanResult, ScanResult};

#[tauri::command]
async fn scan_storage(include_devtools: bool) -> Result<ScanResult, String> {
    tauri::async_runtime::spawn_blocking(move || scan_all(include_devtools))
        .await
        .map_err(|e| format!("Scan task failed: {e}"))
}

#[tauri::command]
async fn clean_selected(paths: Vec<String>) -> Result<CleanResult, String> {
    tauri::async_runtime::spawn_blocking(move || clean_paths(paths))
        .await
        .map_err(|e| format!("Clean task failed: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![scan_storage, clean_selected])
        .run(tauri::generate_context!())
        .expect("error while running AirPC");
}
