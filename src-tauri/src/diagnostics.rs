use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::thread;
use std::time::Duration;
use sysinfo::{DiskKind, Disks, Networks, ProcessesToUpdate, System};

/// Grouped application resource usage (combines helper/child processes).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppUsage {
    pub name: String,
    pub raw_name: String,
    pub process_count: usize,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

/// Network interface traffic snapshot.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSummary {
    pub name: String,
    pub rx_bytes_per_sec: u64,
    pub tx_bytes_per_sec: u64,
    pub total_rx_bytes: u64,
    pub total_tx_bytes: u64,
}

/// Snapshot of what is currently using CPU, RAM, and network.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivitySnapshot {
    pub top_memory: Vec<AppUsage>,
    pub top_cpu: Vec<AppUsage>,
    pub networks: Vec<NetworkSummary>,
    pub total_memory_bytes: u64,
    pub used_memory_bytes: u64,
    pub global_cpu_percent: f32,
}

/// Disk info for PC Passport.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub kind: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub is_removable: bool,
}

/// Physical SSD/HDD health summary (Windows Get-PhysicalDisk).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhysicalDiskHealth {
    pub name: String,
    pub media_type: String,
    pub health_status: String,
}

/// Battery info when available (laptops).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryInfo {
    pub charge_percent: Option<u32>,
    pub status: String,
    pub health_percent: Option<u32>,
    pub wear_percent: Option<u32>,
}

/// Hardware and OS summary for PC Passport.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PcPassport {
    pub host_name: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub uptime_seconds: u64,
    pub cpu_brand: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
    pub total_memory_bytes: u64,
    pub used_memory_bytes: u64,
    pub disks: Vec<DiskInfo>,
    pub physical_disks: Vec<PhysicalDiskHealth>,
    pub battery: Option<BatteryInfo>,
}

fn friendly_process_name(raw: &str) -> (String, String) {
    let clean = raw
        .strip_suffix(".exe")
        .or_else(|| raw.strip_suffix(".EXE"))
        .unwrap_or(raw);
    let lower = clean.to_ascii_lowercase();

    let friendly = match lower.as_str() {
        "svchost" | "runtimebroker" | "dllhost" | "conhost" | "csrss" | "services" | "lsass" => {
            "Windows System Services"
        }
        "chrome" => "Google Chrome",
        "msedge" | "msedgewebview2" => "Microsoft Edge / WebView2",
        "browser" => "Yandex Browser",
        "firefox" => "Mozilla Firefox",
        "telegram" => "Telegram Desktop",
        "discord" => "Discord",
        "whatsapp" => "WhatsApp",
        "code" => "Visual Studio Code",
        "explorer" => "Windows Explorer",
        "searchhost" | "searchindexer" => "Windows Search",
        "dwm" => "Desktop Window Manager",
        "steam" | "steamwebhelper" => "Steam",
        "docker" | "com.docker.backend" | "vmmem" | "vmmemwsl" => "Docker / WSL2",
        "node" => "Node.js",
        "rust-analyzer" => "Rust Analyzer",
        "cargo" | "rustc" => "Rust Compiler",
        "airpc" => "AirPC",
        _ => clean,
    };

    (friendly.to_string(), lower)
}

/// Measures grouped top-5 apps by RAM/CPU and network throughput over a short 250ms window.
pub fn collect_activity() -> ActivitySnapshot {
    let mut sys = System::new_all();
    let mut networks = Networks::new_with_refreshed_list();

    sys.refresh_cpu_usage();
    sys.refresh_processes(ProcessesToUpdate::All, true);

    thread::sleep(Duration::from_millis(250));

    sys.refresh_cpu_usage();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    networks.refresh(true);

    let cpu_count = sys.cpus().len().max(1) as f32;
    let mut grouped: HashMap<String, AppUsage> = HashMap::new();

    for proc_ in sys.processes().values() {
        let raw_name = proc_.name().to_string_lossy().to_string();
        if raw_name.is_empty() || raw_name.eq_ignore_ascii_case("System Idle Process") {
            continue;
        }
        let (friendly, key) = friendly_process_name(&raw_name);
        let mem = proc_.memory();
        let cpu = (proc_.cpu_usage() / cpu_count).clamp(0.0, 100.0);

        grouped
            .entry(friendly.clone())
            .and_modify(|entry| {
                entry.process_count += 1;
                entry.memory_bytes = entry.memory_bytes.saturating_add(mem);
                entry.cpu_percent = (entry.cpu_percent + cpu).min(100.0);
            })
            .or_insert(AppUsage {
                name: friendly,
                raw_name: key,
                process_count: 1,
                memory_bytes: mem,
                cpu_percent: cpu,
            });
    }

    let all_apps: Vec<AppUsage> = grouped.into_values().collect();

    let mut top_memory = all_apps.clone();
    top_memory.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes));
    top_memory.truncate(5);

    let mut top_cpu = all_apps;
    top_cpu.sort_by(|a, b| {
        b.cpu_percent
            .partial_cmp(&a.cpu_percent)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    top_cpu.truncate(5);

    let mut net_list: Vec<NetworkSummary> = networks
        .iter()
        .filter_map(|(name, data)| {
            let total_rx = data.total_received();
            let total_tx = data.total_transmitted();
            if total_rx == 0 && total_tx == 0 {
                return None;
            }
            Some(NetworkSummary {
                name: name.clone(),
                rx_bytes_per_sec: data.received().saturating_mul(4),
                tx_bytes_per_sec: data.transmitted().saturating_mul(4),
                total_rx_bytes: total_rx,
                total_tx_bytes: total_tx,
            })
        })
        .collect();

    net_list.sort_by(|a, b| {
        (b.rx_bytes_per_sec + b.tx_bytes_per_sec)
            .cmp(&(a.rx_bytes_per_sec + a.tx_bytes_per_sec))
            .then_with(|| (b.total_rx_bytes + b.total_tx_bytes).cmp(&(a.total_rx_bytes + a.total_tx_bytes)))
    });
    net_list.truncate(5);

    ActivitySnapshot {
        top_memory,
        top_cpu,
        networks: net_list,
        total_memory_bytes: sys.total_memory(),
        used_memory_bytes: sys.used_memory(),
        global_cpu_percent: sys.global_cpu_usage(),
    }
}

#[cfg(target_os = "windows")]
fn query_battery() -> Option<BatteryInfo> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let script = r#"
$bat = Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $bat) { return }
$health = $null
try {
  $full = (Get-CimInstance -Namespace root\wmi -ClassName BatteryFullChargedCapacity -ErrorAction SilentlyContinue | Select-Object -First 1).FullChargedCapacity
  $design = (Get-CimInstance -Namespace root\wmi -ClassName BatteryStaticData -ErrorAction SilentlyContinue | Select-Object -First 1).DesignedCapacity
  if ($full -and $design -and $design -gt 0) {
    $health = [math]::Min(100, [math]::Round(($full / $design) * 100))
  }
} catch {}
@{ charge = $bat.EstimatedChargeRemaining; status = $bat.BatteryStatus; health = $health } | ConvertTo-Json -Compress
"#;

    let output = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-Command", script])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() || text == "null" {
        return None;
    }
    let val: serde_json::Value = serde_json::from_str(&text).ok()?;
    let charge = val.get("charge").and_then(|v| v.as_u64()).map(|v| v.min(100) as u32);
    let status_code = val.get("status").and_then(|v| v.as_u64()).unwrap_or(0);
    let status = match status_code {
        2 => "AC / Charging",
        1 => "Discharging",
        3 => "Fully Charged",
        _ => "Battery Present",
    }
    .to_string();
    let health = val.get("health").and_then(|v| v.as_u64()).map(|v| v.min(100) as u32);
    let wear = health.map(|h| 100u32.saturating_sub(h));

    Some(BatteryInfo {
        charge_percent: charge,
        status,
        health_percent: health,
        wear_percent: wear,
    })
}

#[cfg(target_os = "macos")]
fn query_battery() -> Option<BatteryInfo> {
    use std::process::Command;
    let output = Command::new("ioreg")
        .args(["-rn", "AppleSmartBattery"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let parse_num = |key: &str| -> Option<u64> {
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with(&format!("\"{key}\"")) {
                if let Some((_, rhs)) = trimmed.split_once('=') {
                    return rhs.trim().parse::<u64>().ok();
                }
            }
        }
        None
    };
    let current = parse_num("CurrentCapacity");
    let max_cap = parse_num("MaxCapacity");
    let design = parse_num("DesignCapacity");
    let charge = match (current, max_cap) {
        (Some(c), Some(m)) if m > 0 => Some(((c * 100) / m).min(100) as u32),
        _ => None,
    };
    let health = match (max_cap, design) {
        (Some(m), Some(d)) if d > 0 => Some(((m * 100) / d).min(100) as u32),
        _ => None,
    };
    let wear = health.map(|h| 100u32.saturating_sub(h));
    let is_charging = text.contains("\"IsCharging\" = Yes");
    let status = if is_charging { "AC / Charging" } else { "Discharging / AC" }.to_string();
    Some(BatteryInfo {
        charge_percent: charge,
        status,
        health_percent: health,
        wear_percent: wear,
    })
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn query_battery() -> Option<BatteryInfo> {
    None
}

#[cfg(target_os = "windows")]
fn query_physical_disks() -> Vec<PhysicalDiskHealth> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let script = r#"
$disks = @(Get-PhysicalDisk -ErrorAction SilentlyContinue | ForEach-Object {
  @{ name = $_.FriendlyName; mediaType = "$($_.MediaType)"; healthStatus = "$($_.HealthStatus)" }
})
$disks | ConvertTo-Json -Compress
"#;

    let output = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-Command", script])
        .output();

    let Ok(out) = output else { return Vec::new() };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() || text == "null" {
        return Vec::new();
    }
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(&text);
    let Ok(val) = parsed else { return Vec::new() };

    let arr = match val {
        serde_json::Value::Array(a) => a,
        obj @ serde_json::Value::Object(_) => vec![obj],
        _ => return Vec::new(),
    };

    arr.into_iter()
        .filter_map(|item| {
            Some(PhysicalDiskHealth {
                name: item.get("name")?.as_str()?.to_string(),
                media_type: item.get("mediaType").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string(),
                health_status: item.get("healthStatus").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string(),
            })
        })
        .collect()
}

#[cfg(not(target_os = "windows"))]
fn query_physical_disks() -> Vec<PhysicalDiskHealth> {
    Vec::new()
}

/// Safely terminates a user application by its normalized process name.
/// Refuses to kill protected system processes.
pub fn kill_app_by_name(raw_name: &str) -> Result<usize, String> {
    let target = raw_name.trim().to_ascii_lowercase();
    const PROTECTED: &[&str] = &[
        "svchost",
        "runtimebroker",
        "dllhost",
        "conhost",
        "csrss",
        "services",
        "lsass",
        "winlogon",
        "dwm",
        "explorer",
        "searchhost",
        "searchindexer",
        "system",
        "smss",
        "wininit",
        "airpc",
        "kernel_task",
        "launchd",
        "systemd",
    ];
    if target.is_empty() || PROTECTED.contains(&target.as_str()) {
        return Err("Protected system process cannot be terminated".to_string());
    }

    let mut sys = System::new_all();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mut killed = 0usize;

    for proc_ in sys.processes().values() {
        let name = proc_.name().to_string_lossy().to_string();
        let clean = name
            .strip_suffix(".exe")
            .or_else(|| name.strip_suffix(".EXE"))
            .unwrap_or(&name)
            .to_ascii_lowercase();
        if clean == target && proc_.kill() {
            killed += 1;
        }
    }

    if killed == 0 {
        Err("No matching running processes found".to_string())
    } else {
        Ok(killed)
    }
}

/// Collects hardware, OS, disk, SSD health, and battery summary.
pub fn collect_passport() -> PcPassport {
    let mut sys = System::new_all();
    sys.refresh_memory();
    sys.refresh_cpu_all();

    let disks_raw = Disks::new_with_refreshed_list();
    let disks: Vec<DiskInfo> = disks_raw
        .iter()
        .map(|d| {
            let kind = match d.kind() {
                DiskKind::SSD => "SSD",
                DiskKind::HDD => "HDD",
                DiskKind::Unknown(_) => "Drive",
            }
            .to_string();
            DiskInfo {
                name: d.name().to_string_lossy().to_string(),
                mount_point: d.mount_point().to_string_lossy().to_string(),
                file_system: d.file_system().to_string_lossy().to_string(),
                kind,
                total_bytes: d.total_space(),
                available_bytes: d.available_space(),
                is_removable: d.is_removable(),
            }
        })
        .collect();

    let cpu_brand = sys
        .cpus()
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Unknown CPU".to_string());

    PcPassport {
        host_name: System::host_name().unwrap_or_else(|| "PC".to_string()),
        os_name: System::name().unwrap_or_else(|| std::env::consts::OS.to_string()),
        os_version: System::os_version().unwrap_or_default(),
        kernel_version: System::kernel_version().unwrap_or_default(),
        uptime_seconds: System::uptime(),
        cpu_brand,
        physical_cores: sys.physical_core_count().unwrap_or(0),
        logical_cores: sys.cpus().len(),
        total_memory_bytes: sys.total_memory(),
        used_memory_bytes: sys.used_memory(),
        disks,
        physical_disks: query_physical_disks(),
        battery: query_battery(),
    }
}
