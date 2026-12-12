use jwalk::WalkDir;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};

/// Single file inside a duplicate group.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateFile {
    pub name: String,
    pub path: String,
    pub modified_at_ms: Option<u64>,
}

/// Group of byte-identical files.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateGroup {
    pub hash: String,
    pub size_bytes: u64,
    pub wasted_bytes: u64,
    pub files: Vec<DuplicateFile>,
}

/// Full result of scanning a directory for duplicates.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateScanResult {
    pub scanned_path: String,
    pub total_wasted_bytes: u64,
    pub group_count: usize,
    pub groups: Vec<DuplicateGroup>,
    pub duration_ms: u64,
}

fn get_modified_ms(path: &Path) -> Option<u64> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?;
    let dur = modified.duration_since(UNIX_EPOCH).ok()?;
    Some(dur.as_millis() as u64)
}

fn hash_file_sha256(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    Some(hex)
}

/// Finds byte-identical duplicate files inside `raw_path` (ignores files < 1 KB).
pub fn find_duplicates(raw_path: &str) -> Result<DuplicateScanResult, String> {
    let started = Instant::now();
    let root = PathBuf::from(raw_path);
    if !root.exists() || !root.is_dir() {
        return Err("Directory does not exist or is not accessible".to_string());
    }

    const MIN_BYTES: u64 = 1024;
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();

    for entry in WalkDir::new(&root).skip_hidden(true).into_iter().flatten() {
        let path = entry.path();
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() && meta.len() >= MIN_BYTES {
                by_size.entry(meta.len()).or_default().push(path);
            }
        }
    }

    // Only hash files whose size appears at least twice
    let candidates: Vec<(u64, PathBuf)> = by_size
        .into_iter()
        .filter(|(_, paths)| paths.len() >= 2)
        .flat_map(|(size, paths)| paths.into_iter().map(move |p| (size, p)))
        .collect();

    let hashed: Vec<(u64, String, PathBuf)> = candidates
        .into_par_iter()
        .filter_map(|(size, path)| {
            let hash = hash_file_sha256(&path)?;
            Some((size, hash, path))
        })
        .collect();

    let mut by_hash: HashMap<(u64, String), Vec<PathBuf>> = HashMap::new();
    for (size, hash, path) in hashed {
        by_hash.entry((size, hash)).or_default().push(path);
    }

    let mut groups: Vec<DuplicateGroup> = by_hash
        .into_iter()
        .filter_map(|((size, hash), mut paths)| {
            if paths.len() < 2 {
                return None;
            }
            paths.sort();
            let mut files: Vec<DuplicateFile> = paths
                .into_iter()
                .map(|p| {
                    let name = p
                        .file_name()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let modified_at_ms = get_modified_ms(&p);
                    DuplicateFile {
                        name,
                        path: p.to_string_lossy().to_string(),
                        modified_at_ms,
                    }
                })
                .collect();
            // Oldest copy first so UI keeps it unchecked by default
            files.sort_by_key(|f| f.modified_at_ms.unwrap_or(u64::MAX));
            let wasted_bytes = size.saturating_mul((files.len() - 1) as u64);
            Some(DuplicateGroup {
                hash,
                size_bytes: size,
                wasted_bytes,
                files,
            })
        })
        .collect();

    groups.sort_by(|a, b| b.wasted_bytes.cmp(&a.wasted_bytes));
    let total_wasted_bytes: u64 = groups.iter().map(|g| g.wasted_bytes).sum();
    let group_count = groups.len();
    // Cap returned groups to keep UI snappy
    groups.truncate(100);

    Ok(DuplicateScanResult {
        scanned_path: root.to_string_lossy().to_string(),
        total_wasted_bytes,
        group_count,
        groups,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}
