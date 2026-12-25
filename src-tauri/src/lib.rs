mod apps;
mod diagnostics;
mod duplicates;
mod scanner;
mod startup;

use apps::{list_installed_apps, uninstall_app, InstalledApp};
use diagnostics::{
    collect_activity, collect_detailed_specs, collect_passport, kill_app_by_name,
    ActivitySnapshot, DetailedPassport, PcPassport,
};
use duplicates::{find_duplicates, DuplicateScanResult};
use scanner::{
    analyze_directory, clean_paths, empty_trash, find_large_files, get_quick_paths,
    get_trash_info, reveal_in_folder, scan_all, CleanResult, DirectoryAnalysis, LargeFilesResult,
    QuickPath, ScanResult, TrashInfo,
};
use startup::{list_startup_entries, toggle_startup_entry, StartupEntry};

#[tauri::command]
async fn scan_storage(
    include_devtools: bool,
    min_installer_days: Option<u64>,
) -> Result<ScanResult, String> {
    let days = min_installer_days.unwrap_or(30);
    tauri::async_runtime::spawn_blocking(move || scan_all(include_devtools, days))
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
async fn reveal_path(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || reveal_in_folder(&path))
        .await
        .map_err(|e| format!("Reveal task failed: {e}"))?
}

#[tauri::command]
async fn get_quick_analyzer_paths() -> Result<Vec<QuickPath>, String> {
    tauri::async_runtime::spawn_blocking(get_quick_paths)
        .await
        .map_err(|e| format!("Quick paths failed: {e}"))
}

#[tauri::command]
async fn analyze_path(path: String) -> Result<DirectoryAnalysis, String> {
    tauri::async_runtime::spawn_blocking(move || analyze_directory(&path))
        .await
        .map_err(|e| format!("Analyze task failed: {e}"))?
}

#[tauri::command]
async fn scan_large_files(path: String, min_mb: Option<u64>) -> Result<LargeFilesResult, String> {
    let mb = min_mb.unwrap_or(100);
    tauri::async_runtime::spawn_blocking(move || find_large_files(&path, mb))
        .await
        .map_err(|e| format!("Large files scan failed: {e}"))?
}

#[tauri::command]
async fn scan_duplicates(path: String) -> Result<DuplicateScanResult, String> {
    tauri::async_runtime::spawn_blocking(move || find_duplicates(&path))
        .await
        .map_err(|e| format!("Duplicate scan failed: {e}"))?
}

#[tauri::command]
async fn fetch_trash_info() -> Result<TrashInfo, String> {
    tauri::async_runtime::spawn_blocking(get_trash_info)
        .await
        .map_err(|e| format!("Trash info failed: {e}"))
}

#[tauri::command]
async fn empty_os_trash() -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(empty_trash)
        .await
        .map_err(|e| format!("Empty trash failed: {e}"))?
}

#[tauri::command]
async fn get_system_activity() -> Result<ActivitySnapshot, String> {
    tauri::async_runtime::spawn_blocking(collect_activity)
        .await
        .map_err(|e| format!("Activity task failed: {e}"))
}

#[tauri::command]
async fn kill_app(raw_name: String) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || kill_app_by_name(&raw_name))
        .await
        .map_err(|e| format!("Kill app failed: {e}"))?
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
async fn get_installed_apps() -> Result<Vec<InstalledApp>, String> {
    tauri::async_runtime::spawn_blocking(list_installed_apps)
        .await
        .map_err(|e| format!("Installed apps failed: {e}"))
}

#[tauri::command]
async fn run_app_uninstaller(uninstall_string: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || uninstall_app(&uninstall_string))
        .await
        .map_err(|e| format!("Uninstall launch failed: {e}"))?
}

#[tauri::command]
async fn get_pc_passport() -> Result<PcPassport, String> {
    tauri::async_runtime::spawn_blocking(collect_passport)
        .await
        .map_err(|e| format!("Passport task failed: {e}"))
}

#[tauri::command]
async fn get_detailed_passport() -> Result<DetailedPassport, String> {
    tauri::async_runtime::spawn_blocking(collect_detailed_specs)
        .await
        .map_err(|e| format!("Detailed passport failed: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan_storage,
            clean_selected,
            reveal_path,
            get_quick_analyzer_paths,
            analyze_path,
            scan_large_files,
            scan_duplicates,
            fetch_trash_info,
            empty_os_trash,
            get_system_activity,
            kill_app,
            get_startup_entries,
            set_startup_enabled,
            get_installed_apps,
            run_app_uninstaller,
            get_pc_passport,
            get_detailed_passport
        ])
        .run(tauri::generate_context!())
        .expect("error while running AirPC");
}
