use jwalk::WalkDir;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// A single cleanable file or directory inside a category.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanableItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub is_dir: bool,
    pub modified_at_ms: Option<u64>,
}

/// A logical category of safe-to-clean items.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryScan {
    pub id: String,
    pub total_bytes: u64,
    pub items: Vec<CleanableItem>,
    pub optional: bool,
}

/// Full scan report returned to the frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub categories: Vec<CategoryScan>,
    pub total_bytes: u64,
    pub scan_duration_ms: u64,
}

/// Result of moving selected paths to the OS trash.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanResult {
    pub freed_bytes: u64,
    pub deleted_count: usize,
    pub skipped_paths: Vec<String>,
    pub duration_ms: u64,
}

/// Summary of the OS Recycle Bin / Trash.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashInfo {
    pub size_bytes: u64,
    pub item_count: u64,
    pub supported: bool,
}

/// Entry inside the Disk Analyzer view.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzedEntry {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub file_count: u64,
    pub is_dir: bool,
    pub modified_at_ms: Option<u64>,
}

/// Result of analyzing immediate children of a directory or drive.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryAnalysis {
    pub current_path: String,
    pub parent_path: Option<String>,
    pub total_bytes: u64,
    pub entries: Vec<AnalyzedEntry>,
    pub duration_ms: u64,
}

/// Quick-pick folder/drive entry for Disk Analyzer.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickPath {
    pub label: String,
    pub path: String,
}

/// Result of scanning for the Top 50 largest individual files.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LargeFilesResult {
    pub scanned_path: String,
    pub min_mb: u64,
    pub total_bytes: u64,
    pub files: Vec<AnalyzedEntry>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone)]
struct Candidate {
    name: String,
    path: PathBuf,
}

/// Calculates total size in bytes and file count for a file or directory using jwalk.
fn measure_path(path: &Path) -> (u64, u64, bool) {
    if !path.exists() {
        return (0, 0, false);
    }
    if path.is_file() {
        let len = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        return (len, 1, false);
    }

    let mut total_bytes = 0u64;
    let mut file_count = 0u64;
    for entry in WalkDir::new(path).skip_hidden(false).into_iter().flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                total_bytes = total_bytes.saturating_add(meta.len());
                file_count = file_count.saturating_add(1);
            }
        }
    }
    (total_bytes, file_count, true)
}

/// Returns last-modified timestamp in Unix milliseconds if available.
fn get_modified_ms(path: &Path) -> Option<u64> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    let dur = modified.duration_since(UNIX_EPOCH).ok()?;
    Some(dur.as_millis() as u64)
}

/// Measures a list of candidate paths in parallel and keeps only non-empty existing items.
fn collect_items(category_id: &str, candidates: Vec<Candidate>) -> Vec<CleanableItem> {
    let mut items: Vec<CleanableItem> = candidates
        .into_par_iter()
        .filter_map(|cand| {
            let (size_bytes, file_count, is_dir) = measure_path(&cand.path);
            if size_bytes == 0 && file_count == 0 {
                return None;
            }
            let path_str = cand.path.to_string_lossy().to_string();
            let modified_at_ms = get_modified_ms(&cand.path);
            Some(CleanableItem {
                id: format!("{category_id}:{path_str}"),
                name: cand.name,
                path: path_str,
                size_bytes,
                file_count,
                is_dir,
                modified_at_ms,
            })
        })
        .collect();

    items.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    items
}

fn push_if_exists(out: &mut Vec<Candidate>, name: &str, path: Option<PathBuf>) {
    if let Some(p) = path {
        if p.exists() {
            out.push(Candidate {
                name: name.to_string(),
                path: p,
            });
        }
    }
}

fn messenger_candidates() -> Vec<Candidate> {
    let mut out = Vec::new();
    let appdata = dirs::data_dir();
    let local = dirs::data_local_dir();
    let cache = dirs::cache_dir();

    if let Some(ref base) = appdata {
        let tdata = base.join("Telegram Desktop").join("tdata");
        push_if_exists(&mut out, "Telegram Desktop (Media Cache)", Some(tdata.join("user_data")));
        push_if_exists(&mut out, "Telegram Desktop (Media Cache #2)", Some(tdata.join("user_data#2")));
        push_if_exists(&mut out, "Telegram Desktop (Temp)", Some(tdata.join("temp")));

        let discord = base.join("discord");
        push_if_exists(&mut out, "Discord (Cache)", Some(discord.join("Cache")));
        push_if_exists(&mut out, "Discord (Code Cache)", Some(discord.join("Code Cache")));
        push_if_exists(&mut out, "Discord (GPU Cache)", Some(discord.join("GPUCache")));
    }

    if let Some(ref base) = cache {
        push_if_exists(&mut out, "Telegram macOS (Cache)", Some(base.join("ru.keepcoder.Telegram")));
        push_if_exists(&mut out, "Discord macOS (Cache)", Some(base.join("com.hnc.Discord")));
    }

    if let Some(ref base) = local {
        push_if_exists(&mut out, "WhatsApp (Cache)", Some(base.join("WhatsApp").join("Cache")));
    }

    out
}

fn browser_candidates() -> Vec<Candidate> {
    let mut out = Vec::new();
    let local = dirs::data_local_dir();
    let appdata = dirs::data_dir();
    let cache = dirs::cache_dir();

    let chromium_browsers = [
        ("Google Chrome", &["Google", "Chrome", "User Data", "Default"][..]),
        ("Microsoft Edge", &["Microsoft", "Edge", "User Data", "Default"][..]),
        ("Yandex Browser", &["Yandex", "YandexBrowser", "User Data", "Default"][..]),
        ("Brave", &["BraveSoftware", "Brave-Browser", "User Data", "Default"][..]),
    ];

    if let Some(ref base) = local {
        for (label, segments) in &chromium_browsers {
            let mut profile = base.clone();
            for seg in *segments {
                profile.push(seg);
            }
            push_if_exists(&mut out, &format!("{label} (Cache)"), Some(profile.join("Cache")));
            push_if_exists(&mut out, &format!("{label} (Code Cache)"), Some(profile.join("Code Cache")));
            push_if_exists(&mut out, &format!("{label} (GPU Cache)"), Some(profile.join("GPUCache")));
        }
    }

    if let Some(ref base) = cache {
        push_if_exists(&mut out, "Google Chrome (macOS Cache)", Some(base.join("Google/Chrome")));
        push_if_exists(&mut out, "Microsoft Edge (macOS Cache)", Some(base.join("Microsoft Edge")));
        push_if_exists(&mut out, "Yandex Browser (macOS Cache)", Some(base.join("Yandex/YandexBrowser")));
    }

    let firefox_roots = [
        local.as_ref().map(|p| p.join("Mozilla/Firefox/Profiles")),
        appdata.as_ref().map(|p| p.join("Mozilla/Firefox/Profiles")),
        cache.as_ref().map(|p| p.join("Firefox/Profiles")),
    ];
    for root in firefox_roots.into_iter().flatten() {
        if let Ok(entries) = fs::read_dir(&root) {
            for entry in entries.flatten() {
                let cache2 = entry.path().join("cache2");
                if cache2.exists() {
                    let prof_name = entry.file_name().to_string_lossy().to_string();
                    push_if_exists(&mut out, &format!("Firefox ({prof_name})"), Some(cache2));
                }
            }
        }
    }

    out
}

fn installer_candidates(min_days: u64) -> Vec<Candidate> {
    let mut out = Vec::new();
    let Some(downloads) = dirs::download_dir() else {
        return out;
    };
    let Ok(entries) = fs::read_dir(&downloads) else {
        return out;
    };

    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(min_days * 24 * 60 * 60))
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let extensions = ["exe", "msi", "dmg", "pkg", "iso", "zip", "rar", "7z"];

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !extensions.contains(&ext.as_str()) {
            continue;
        }
        let modified = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::now());
        if modified <= cutoff {
            let name = entry.file_name().to_string_lossy().to_string();
            out.push(Candidate { name, path });
        }
    }

    out
}

fn system_temp_candidates() -> Vec<Candidate> {
    let mut out = Vec::new();
    let temp = std::env::temp_dir();
    if let Ok(entries) = fs::read_dir(&temp) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            out.push(Candidate {
                name: format!("Temp: {name}"),
                path,
            });
        }
    }

    #[cfg(target_os = "macos")]
    if let Some(home) = dirs::home_dir() {
        push_if_exists(&mut out, "macOS User Logs", Some(home.join("Library/Logs")));
    }

    out
}

fn game_candidates() -> Vec<Candidate> {
    let mut out = Vec::new();
    let local = dirs::data_local_dir();
    let home = dirs::home_dir();

    if let Some(ref base) = local {
        // DirectX / NVIDIA / AMD Shader Caches
        push_if_exists(&mut out, "DirectX Shader Cache (D3DSCache)", Some(base.join("D3DSCache")));
        push_if_exists(&mut out, "NVIDIA DXCache", Some(base.join("NVIDIA/DXCache")));
        push_if_exists(&mut out, "NVIDIA GLCache", Some(base.join("NVIDIA/GLCache")));
        push_if_exists(&mut out, "AMD DxCache", Some(base.join("AMD/DxCache")));
        push_if_exists(&mut out, "AMD GLCache", Some(base.join("AMD/GLCache")));
        // Steam & Epic web/shader caches
        push_if_exists(&mut out, "Steam Web Cache", Some(base.join("Steam/htmlcache")));
        push_if_exists(&mut out, "Epic Games Web Cache", Some(base.join("EpicGamesLauncher/Saved/webcache")));
        push_if_exists(&mut out, "Epic Games Web Cache (4147)", Some(base.join("EpicGamesLauncher/Saved/webcache_4147")));
        push_if_exists(&mut out, "Epic Games Web Cache (4430)", Some(base.join("EpicGamesLauncher/Saved/webcache_4430")));
    }

    #[cfg(target_os = "windows")]
    {
        let steam_paths = [
            PathBuf::from(r"C:\Program Files (x86)\Steam"),
            PathBuf::from(r"D:\Steam"),
        ];
        for steam in steam_paths {
            push_if_exists(
                &mut out,
                "Steam Shader Cache",
                Some(steam.join("steamapps/shadercache")),
            );
            push_if_exists(&mut out, "Steam Depot Cache", Some(steam.join("depotcache")));
        }
    }

    #[cfg(target_os = "macos")]
    if let Some(ref h) = home {
        push_if_exists(
            &mut out,
            "Steam Shader Cache (macOS)",
            Some(h.join("Library/Application Support/Steam/steamapps/shadercache")),
        );
    }

    let _ = home;
    out
}

fn devtools_candidates() -> Vec<Candidate> {
    let mut out = Vec::new();
    let local = dirs::data_local_dir();
    let home = dirs::home_dir();

    if let Some(ref base) = local {
        push_if_exists(&mut out, "npm cache", Some(base.join("npm-cache")));
        push_if_exists(&mut out, "pip cache", Some(base.join("pip/Cache")));
    }
    if let Some(ref h) = home {
        push_if_exists(&mut out, "npm cache (~/.npm)", Some(h.join(".npm/_cacache")));
        push_if_exists(&mut out, "Cargo registry cache", Some(h.join(".cargo/registry/cache")));

        let roots = ["Projects", "projects", "dev", "code", "src", "Documents", "Desktop"];
        for folder in roots {
            let root = h.join(folder);
            if !root.exists() {
                continue;
            }
            for entry in WalkDir::new(&root).max_depth(3).into_iter().flatten() {
                let p = entry.path();
                if !p.is_dir() {
                    continue;
                }
                let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                if fname == "node_modules"
                    || (fname == "target"
                        && p.parent().map(|par| par.join("Cargo.toml").exists()).unwrap_or(false))
                {
                    let label = p
                        .strip_prefix(h)
                        .unwrap_or(&p)
                        .to_string_lossy()
                        .to_string();
                    out.push(Candidate { name: label, path: p });
                }
            }
        }
    }

    out
}

/// Scans all safe categories and returns sizes & items.
pub fn scan_all(include_devtools: bool, min_installer_days: u64) -> ScanResult {
    let started = Instant::now();

    let mut specs: Vec<(&str, Vec<Candidate>, bool)> = vec![
        ("messengers", messenger_candidates(), false),
        ("browsers", browser_candidates(), false),
        ("installers", installer_candidates(min_installer_days), false),
        ("games", game_candidates(), false),
        ("system", system_temp_candidates(), false),
    ];

    if include_devtools {
        specs.push(("devtools", devtools_candidates(), true));
    }

    let categories: Vec<CategoryScan> = specs
        .into_iter()
        .map(|(id, candidates, optional)| {
            let items = collect_items(id, candidates);
            let total_bytes = items.iter().map(|i| i.size_bytes).sum();
            CategoryScan {
                id: id.to_string(),
                total_bytes,
                items,
                optional,
            }
        })
        .collect();

    let total_bytes = categories.iter().map(|c| c.total_bytes).sum();
    let scan_duration_ms = started.elapsed().as_millis() as u64;

    ScanResult {
        categories,
        total_bytes,
        scan_duration_ms,
    }
}

/// Moves the specified paths into the OS Recycle Bin / Trash.
pub fn clean_paths(paths: Vec<String>) -> CleanResult {
    let started = Instant::now();
    let mut freed_bytes = 0u64;
    let mut deleted_count = 0usize;
    let mut skipped_paths = Vec::new();

    for raw in paths {
        let path = PathBuf::from(&raw);
        if !path.exists() {
            continue;
        }
        let (size, _, _) = measure_path(&path);
        match trash::delete(&path) {
            Ok(()) => {
                freed_bytes = freed_bytes.saturating_add(size);
                deleted_count += 1;
            }
            Err(_) => {
                skipped_paths.push(raw);
            }
        }
    }

    CleanResult {
        freed_bytes,
        deleted_count,
        skipped_paths,
        duration_ms: started.elapsed().as_millis() as u64,
    }
}

/// Reveals a file or folder inside the OS file manager.
pub fn reveal_in_folder(raw_path: &str) -> Result<(), String> {
    use std::process::Command;
    let path = PathBuf::from(raw_path);
    if !path.exists() {
        return Err("Path no longer exists".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .args(["/select,", &path.to_string_lossy()])
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-R", &path.to_string_lossy()])
            .spawn()
            .map_err(|e| e.to_string())?;
        return Ok(());
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let target = if path.is_dir() {
            path
        } else {
            path.parent().map(PathBuf::from).unwrap_or(path)
        };
        Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

/// Returns quick-pick paths (Home, Downloads, Desktop, and mounted drives) for Disk Analyzer.
pub fn get_quick_paths() -> Vec<QuickPath> {
    let mut out = Vec::new();
    if let Some(h) = dirs::home_dir() {
        out.push(QuickPath {
            label: "Home".to_string(),
            path: h.to_string_lossy().to_string(),
        });
    }
    if let Some(d) = dirs::download_dir() {
        out.push(QuickPath {
            label: "Downloads".to_string(),
            path: d.to_string_lossy().to_string(),
        });
    }
    if let Some(desk) = dirs::desktop_dir() {
        out.push(QuickPath {
            label: "Desktop".to_string(),
            path: desk.to_string_lossy().to_string(),
        });
    }
    let disks = sysinfo::Disks::new_with_refreshed_list();
    for disk in disks.iter() {
        let mount = disk.mount_point().to_string_lossy().to_string();
        if !out.iter().any(|p| p.path == mount) {
            out.push(QuickPath {
                label: mount.clone(),
                path: mount,
            });
        }
    }
    out
}

/// Measures immediate children of a directory/drive and returns the Top 20 heaviest entries.
pub fn analyze_directory(raw_path: &str) -> Result<DirectoryAnalysis, String> {
    let started = Instant::now();
    let dir = PathBuf::from(raw_path);
    if !dir.exists() || !dir.is_dir() {
        return Err("Directory does not exist or is not accessible".to_string());
    }

    let read = fs::read_dir(&dir).map_err(|e| e.to_string())?;
    let children: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();

    let mut entries: Vec<AnalyzedEntry> = children
        .into_par_iter()
        .filter_map(|p| {
            let name = p.file_name()?.to_string_lossy().to_string();
            let (size_bytes, file_count, is_dir) = measure_path(&p);
            if size_bytes == 0 && file_count == 0 {
                return None;
            }
            Some(AnalyzedEntry {
                name,
                path: p.to_string_lossy().to_string(),
                size_bytes,
                file_count,
                is_dir,
                modified_at_ms: get_modified_ms(&p),
            })
        })
        .collect();

    let total_bytes: u64 = entries.iter().map(|e| e.size_bytes).sum();
    entries.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    entries.truncate(20);

    let parent_path = dir.parent().map(|p| p.to_string_lossy().to_string());

    Ok(DirectoryAnalysis {
        current_path: dir.to_string_lossy().to_string(),
        parent_path,
        total_bytes,
        entries,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}

/// Scans `raw_path` recursively and returns the Top 50 largest individual files >= `min_mb`.
pub fn find_large_files(raw_path: &str, min_mb: u64) -> Result<LargeFilesResult, String> {
    let started = Instant::now();
    let dir = PathBuf::from(raw_path);
    if !dir.exists() || !dir.is_dir() {
        return Err("Directory does not exist or is not accessible".to_string());
    }

    let min_bytes = min_mb.max(1).saturating_mul(1024 * 1024);
    let mut files: Vec<AnalyzedEntry> = Vec::new();

    for entry in WalkDir::new(&dir).skip_hidden(true).into_iter().flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() && meta.len() >= min_bytes {
                let p = entry.path();
                let name = p
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                files.push(AnalyzedEntry {
                    name,
                    path: p.to_string_lossy().to_string(),
                    size_bytes: meta.len(),
                    file_count: 1,
                    is_dir: false,
                    modified_at_ms: get_modified_ms(&p),
                });
            }
        }
    }

    files.sort_by(|a, b| b.size_bytes.cmp(&a.size_bytes));
    files.truncate(50);
    let total_bytes = files.iter().map(|f| f.size_bytes).sum();

    Ok(LargeFilesResult {
        scanned_path: dir.to_string_lossy().to_string(),
        min_mb,
        total_bytes,
        files,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}

/// Queries the OS Recycle Bin size and item count (Windows supported via PowerShell COM).
#[cfg(target_os = "windows")]
pub fn get_trash_info() -> TrashInfo {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let script = r#"
$shell = New-Object -ComObject Shell.Application
$bin = $shell.NameSpace(0xA)
$items = @($bin.Items())
$size = 0
foreach ($i in $items) {
  try { $size += [int64]$i.Size } catch {}
}
@{ sizeBytes = $size; itemCount = $items.Count } | ConvertTo-Json -Compress
"#;

    let output = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-Command", script])
        .output();

    if let Ok(out) = output {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(txt.trim()) {
                return TrashInfo {
                    size_bytes: val.get("sizeBytes").and_then(|v| v.as_u64()).unwrap_or(0),
                    item_count: val.get("itemCount").and_then(|v| v.as_u64()).unwrap_or(0),
                    supported: true,
                };
            }
        }
    }

    TrashInfo {
        size_bytes: 0,
        item_count: 0,
        supported: true,
    }
}

#[cfg(target_os = "macos")]
pub fn get_trash_info() -> TrashInfo {
    let Some(home) = dirs::home_dir() else {
        return TrashInfo {
            size_bytes: 0,
            item_count: 0,
            supported: false,
        };
    };
    let trash_dir = home.join(".Trash");
    if !trash_dir.exists() {
        return TrashInfo {
            size_bytes: 0,
            item_count: 0,
            supported: true,
        };
    }
    let item_count = fs::read_dir(&trash_dir)
        .map(|rd| rd.flatten().count() as u64)
        .unwrap_or(0);
    let (size_bytes, _, _) = measure_path(&trash_dir);
    TrashInfo {
        size_bytes,
        item_count,
        supported: true,
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn get_trash_info() -> TrashInfo {
    TrashInfo {
        size_bytes: 0,
        item_count: 0,
        supported: false,
    }
}

/// Empties the OS Recycle Bin (Windows supported via Clear-RecycleBin).
#[cfg(target_os = "windows")]
pub fn empty_trash() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let status = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "-NoProfile",
            "-Command",
            "Clear-RecycleBin -Force -ErrorAction SilentlyContinue",
        ])
        .status()
        .map_err(|e| e.to_string())?;

    if status.success() {
        Ok(())
    } else {
        Err("Failed to empty Recycle Bin".to_string())
    }
}

#[cfg(target_os = "macos")]
pub fn empty_trash() -> Result<(), String> {
    use std::process::Command;
    let status = Command::new("osascript")
        .args(["-e", "tell application \"Finder\" to empty the trash"])
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("Failed to empty Trash".to_string())
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn empty_trash() -> Result<(), String> {
    Err("Emptying Trash directly is currently supported on Windows and macOS".to_string())
}
