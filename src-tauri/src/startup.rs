use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// A user-level startup entry that can be safely enabled or disabled.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupEntry {
    pub id: String,
    pub name: String,
    pub command: String,
    pub source: String,
    pub enabled: bool,
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    const RUN_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const DISABLED_PATH: &str = r"Software\AirPC\DisabledStartup";

    pub fn list_entries() -> Vec<StartupEntry> {
        let mut entries = Vec::new();
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        if let Ok(run_key) = hkcu.open_subkey_with_flags(RUN_PATH, KEY_READ) {
            for (name, val) in run_key.enum_values().flatten() {
                entries.push(StartupEntry {
                    id: format!("reg:{name}"),
                    name,
                    command: val.to_string(),
                    source: "Registry (HKCU\\Run)".to_string(),
                    enabled: true,
                });
            }
        }

        if let Ok(dis_key) = hkcu.open_subkey_with_flags(DISABLED_PATH, KEY_READ) {
            for (name, val) in dis_key.enum_values().flatten() {
                entries.push(StartupEntry {
                    id: format!("reg:{name}"),
                    name,
                    command: val.to_string(),
                    source: "Registry (Paused by AirPC)".to_string(),
                    enabled: false,
                });
            }
        }

        // Also scan user Startup folder
        if let Some(appdata) = dirs::data_dir() {
            let startup_dir = appdata.join("Microsoft/Windows/Start Menu/Programs/Startup");
            if let Ok(dir_entries) = fs::read_dir(&startup_dir) {
                for entry in dir_entries.flatten() {
                    let path = entry.path();
                    if !path.is_file() {
                        continue;
                    }
                    let fname = entry.file_name().to_string_lossy().to_string();
                    if fname.eq_ignore_ascii_case("desktop.ini") {
                        continue;
                    }
                    let enabled = !fname.ends_with(".airpc-disabled");
                    let display_name = fname
                        .strip_suffix(".airpc-disabled")
                        .unwrap_or(&fname)
                        .to_string();
                    entries.push(StartupEntry {
                        id: format!("file:{}", path.to_string_lossy()),
                        name: display_name,
                        command: path.to_string_lossy().to_string(),
                        source: "Startup Folder".to_string(),
                        enabled,
                    });
                }
            }
        }

        entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        entries
    }

    pub fn set_enabled(id: &str, enable: bool) -> Result<(), String> {
        if let Some(name) = id.strip_prefix("reg:") {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let (run_key, _) = hkcu
                .create_subkey_with_flags(RUN_PATH, KEY_READ | KEY_WRITE)
                .map_err(|e| e.to_string())?;
            let (dis_key, _) = hkcu
                .create_subkey_with_flags(DISABLED_PATH, KEY_READ | KEY_WRITE)
                .map_err(|e| e.to_string())?;

            if enable {
                let val: String = dis_key.get_value(name).map_err(|e| e.to_string())?;
                run_key.set_value(name, &val).map_err(|e| e.to_string())?;
                dis_key.delete_value(name).map_err(|e| e.to_string())?;
            } else {
                let val: String = run_key.get_value(name).map_err(|e| e.to_string())?;
                dis_key.set_value(name, &val).map_err(|e| e.to_string())?;
                run_key.delete_value(name).map_err(|e| e.to_string())?;
            }
            return Ok(());
        }

        if let Some(raw_path) = id.strip_prefix("file:") {
            let path = PathBuf::from(raw_path);
            let fname = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| "Invalid startup file path".to_string())?;
            let new_path = if enable {
                let stripped = fname.strip_suffix(".airpc-disabled").unwrap_or(fname);
                path.with_file_name(stripped)
            } else if !fname.ends_with(".airpc-disabled") {
                path.with_file_name(format!("{fname}.airpc-disabled"))
            } else {
                path.clone()
            };
            if new_path != path {
                fs::rename(&path, &new_path).map_err(|e| e.to_string())?;
            }
            return Ok(());
        }

        Err("Unknown startup entry id".to_string())
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::*;

    fn startup_dir() -> Option<PathBuf> {
        #[cfg(target_os = "macos")]
        return dirs::home_dir().map(|h| h.join("Library/LaunchAgents"));
        #[cfg(not(target_os = "macos"))]
        return dirs::config_dir().map(|c| c.join("autostart"));
    }

    pub fn list_entries() -> Vec<StartupEntry> {
        let mut entries = Vec::new();
        let Some(dir) = startup_dir() else {
            return entries;
        };
        let Ok(read) = fs::read_dir(&dir) else {
            return entries;
        };
        for entry in read.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let fname = entry.file_name().to_string_lossy().to_string();
            let enabled = !fname.ends_with(".airpc-disabled");
            let name = fname
                .strip_suffix(".airpc-disabled")
                .unwrap_or(&fname)
                .to_string();
            entries.push(StartupEntry {
                id: format!("file:{}", path.to_string_lossy()),
                name,
                command: path.to_string_lossy().to_string(),
                source: dir.to_string_lossy().to_string(),
                enabled,
            });
        }
        entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        entries
    }

    pub fn set_enabled(id: &str, enable: bool) -> Result<(), String> {
        let Some(raw_path) = id.strip_prefix("file:") else {
            return Err("Unknown startup entry id".to_string());
        };
        let path = PathBuf::from(raw_path);
        let fname = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| "Invalid startup file path".to_string())?;
        let new_path = if enable {
            path.with_file_name(fname.strip_suffix(".airpc-disabled").unwrap_or(fname))
        } else if !fname.ends_with(".airpc-disabled") {
            path.with_file_name(format!("{fname}.airpc-disabled"))
        } else {
            path.clone()
        };
        if new_path != path {
            fs::rename(&path, &new_path).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

pub fn list_startup_entries() -> Vec<StartupEntry> {
    platform::list_entries()
}

pub fn toggle_startup_entry(id: String, enable: bool) -> Result<Vec<StartupEntry>, String> {
    platform::set_enabled(&id, enable)?;
    Ok(platform::list_entries())
}
