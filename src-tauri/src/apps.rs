use serde::{Deserialize, Serialize};

/// Installed application entry discovered from the OS registry / package list.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub install_date: String,
    pub estimated_bytes: u64,
    pub uninstall_string: String,
}

#[cfg(target_os = "windows")]
mod platform {
    use super::*;
    use std::collections::HashSet;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;

    const UNINSTALL_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
    const UNINSTALL_WOW64: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    fn read_apps_from_key(root: &RegKey, sub_path: &str, seen: &mut HashSet<String>, out: &mut Vec<InstalledApp>) {
        let Ok(uninstall_key) = root.open_subkey_with_flags(sub_path, KEY_READ) else {
            return;
        };
        for sub_name in uninstall_key.enum_keys().flatten() {
            let Ok(app_key) = uninstall_key.open_subkey_with_flags(&sub_name, KEY_READ) else {
                continue;
            };
            let sys_comp: u32 = app_key.get_value("SystemComponent").unwrap_or(0);
            if sys_comp == 1 {
                continue;
            }
            let Ok(name) = app_key.get_value::<String, _>("DisplayName") else {
                continue;
            };
            let trimmed = name.trim().to_string();
            if trimmed.is_empty() {
                continue;
            }
            let uninstall_string: String = app_key
                .get_value("UninstallString")
                .or_else(|_| app_key.get_value("QuietUninstallString"))
                .unwrap_or_default();
            if uninstall_string.trim().is_empty() {
                continue;
            }

            let key_id = trimmed.to_ascii_lowercase();
            if !seen.insert(key_id) {
                continue;
            }

            let publisher: String = app_key.get_value("Publisher").unwrap_or_default();
            let version: String = app_key.get_value("DisplayVersion").unwrap_or_default();
            let raw_date: String = app_key.get_value("InstallDate").unwrap_or_default();
            let install_date = if raw_date.len() == 8 {
                format!("{}-{}-{}", &raw_date[0..4], &raw_date[4..6], &raw_date[6..8])
            } else {
                raw_date
            };
            let size_kb: u32 = app_key.get_value("EstimatedSize").unwrap_or(0);

            out.push(InstalledApp {
                id: format!("{sub_path}\\{sub_name}"),
                name: trimmed,
                publisher: publisher.trim().to_string(),
                version: version.trim().to_string(),
                install_date,
                estimated_bytes: (size_kb as u64).saturating_mul(1024),
                uninstall_string,
            });
        }
    }

    pub fn list_apps() -> Vec<InstalledApp> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        read_apps_from_key(&hklm, UNINSTALL_PATH, &mut seen, &mut out);
        read_apps_from_key(&hklm, UNINSTALL_WOW64, &mut seen, &mut out);
        read_apps_from_key(&hkcu, UNINSTALL_PATH, &mut seen, &mut out);

        out.sort_by(|a, b| {
            b.estimated_bytes
                .cmp(&a.estimated_bytes)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        out
    }

    pub fn launch_uninstaller(cmd: &str) -> Result<(), String> {
        let trimmed = cmd.trim();
        if trimmed.is_empty() {
            return Err("No uninstaller command available".to_string());
        }
        Command::new("cmd")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["/C", trimmed])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use super::*;

    pub fn list_apps() -> Vec<InstalledApp> {
        Vec::new()
    }

    pub fn launch_uninstaller(_cmd: &str) -> Result<(), String> {
        Err("App uninstaller is currently supported on Windows only".to_string())
    }
}

pub fn list_installed_apps() -> Vec<InstalledApp> {
    platform::list_apps()
}

pub fn uninstall_app(uninstall_string: &str) -> Result<(), String> {
    platform::launch_uninstaller(uninstall_string)
}
