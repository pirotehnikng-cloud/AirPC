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

    // Telegram Desktop: only media cache subfolders inside tdata (never session keys).
    if let Some(ref base) = appdata {
        let tdata = base.join("Telegram Desktop").join("tdata");
        push_if_exists(&mut out, "Telegram Desktop (Media Cache)", Some(tdata.join("user_data")));
        push_if_exists(&mut out, "Telegram Desktop (Media Cache #2)", Some(tdata.join("user_data#2")));
        push_if_exists(&mut out, "Telegram Desktop (Temp)", Some(tdata.join("temp")));

        // Discord caches
        let discord = base.join("discord");
        push_if_exists(&mut out, "Discord (Cache)", Some(discord.join("Cache")));
        push_if_exists(&mut out, "Discord (Code Cache)", Some(discord.join("Code Cache")));
        push_if_exists(&mut out, "Discord (GPU Cache)", Some(discord.join("GPUCache")));
    }

    if let Some(ref base) = cache {
        let tg_mac = base.join("ru.keepcoder.Telegram");
        push_if_exists(&mut out, "Telegram macOS (Cache)", Some(tg_mac));
        let discord_mac = base.join("com.hnc.Discord");
        push_if_exists(&mut out, "Discord macOS (Cache)", Some(discord_mac));
    }

    if let Some(ref base) = local {
        // WhatsApp Desktop (Electron / WebView cache)
        push_if_exists(
            &mut out,
            "WhatsApp (Cache)",
            Some(base.join("WhatsApp").join("Cache")),
        );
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

    // macOS Chromium caches
    if let Some(ref base) = cache {
        push_if_exists(&mut out, "Google Chrome (macOS Cache)", Some(base.join("Google/Chrome")));
        push_if_exists(&mut out, "Microsoft Edge (macOS Cache)", Some(base.join("Microsoft Edge")));
        push_if_exists(&mut out, "Yandex Browser (macOS Cache)", Some(base.join("Yandex/YandexBrowser")));
    }

    // Firefox cache2 across profiles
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

fn installer_candidates() -> Vec<Candidate> {
    let mut out = Vec::new();
    let Some(downloads) = dirs::download_dir() else {
        return out;
    };
    let Ok(entries) = fs::read_dir(&downloads) else {
        return out;
    };

    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(30 * 24 * 60 * 60))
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

        // Scan common project folders (depth <= 3) for node_modules and Rust target/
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
                if fname == "node_modules" || (fname == "target" && p.parent().map(|par| par.join("Cargo.toml").exists()).unwrap_or(false)) {
                    let label = p
                        .strip_prefix(h)
                        .unwrap_or(&p)
                        .to_string_lossy()
                        .to_string();
                    out.push(Candidate {
                        name: label,
                        path: p,
                    });
                }
            }
        }
    }

    out
}

/// Scans all safe categories and returns sizes & items.
pub fn scan_all(include_devtools: bool) -> ScanResult {
    let started = Instant::now();

    let mut specs: Vec<(&str, Vec<Candidate>, bool)> = vec![
        ("messengers", messenger_candidates(), false),
        ("browsers", browser_candidates(), false),
        ("installers", installer_candidates(), false),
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
/// Locked or missing paths are skipped gracefully and reported in `skipped_paths`.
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
