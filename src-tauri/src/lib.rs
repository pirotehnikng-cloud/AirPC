mod diagnostics;
mod scanner;
mod startup;

use diagnostics::{collect_activity, collect_passport, ActivitySnapshot, PcPassport};
use scanner::{clean_paths, scan_all, CleanResult, ScanResult};
use startup::{list_startup_entries, toggle_startup_entry, StartupEntry};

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

#[tauri::command]
async fn get_system_activity() -> Result<ActivitySnapshot, String> {
    tauri::async_runtime::spawn_blocking(collect_activity)
        .await
        .map_err(|e| format!("Activity task failed: {e}"))
}

#[tauri::command]
async fn get_startup_entries() -> Result<Vec<StartupEntry>, String> {
    tauri::async_runtime::spawn_blocking(list_startup_entries)
        .await
        .map_err(|e| format!("Startup list failed: {e}"))
}

#[tauri::command]
async fn set_startup_enabled(id: String, enable: bool) -> Result<Vec<StartupEntry>, String> {
    tauri::async_runtime::spawn_blocking(move || toggle_startup_entry(id, enable))
        .await
        .map_err(|e| format!("Startup toggle failed: {e}"))?
}

#[tauri::command]
async fn get_pc_passport() -> Result<PcPassport, String> {
    tauri::async_runtime::spawn_blocking(collect_passport)
        .await
        .map_err(|e| format!("Passport task failed: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan_storage,
            clean_selected,
            get_system_activity,
            get_startup_entries,
            set_startup_enabled,
            get_pc_passport
        ])
        .run(tauri::generate_context!())
        .expect("error while running AirPC");
}
