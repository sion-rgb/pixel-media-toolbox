use crate::types::{CacheStatus, MediaInfo};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const CACHE_MAX_AGE: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const CACHE_MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;
const MANAGED_DIRECTORIES: [&str; 3] = ["edit-studio-proxies", "montage", "pdf-previews"];

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct ProbeKey {
    source: String,
    source_size: u64,
    source_modified: u128,
    probe: String,
    probe_size: u64,
    probe_modified: u128,
}

#[derive(Debug, Clone)]
struct FileIdentity {
    normalized: String,
    size: u64,
    modified: u128,
}

static MEDIA_INFO: OnceLock<Mutex<HashMap<ProbeKey, MediaInfo>>> = OnceLock::new();

fn modified_nanos(metadata: &std::fs::Metadata) -> u128 {
    metadata
        .modified()
        .ok()
        .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
        .map(|value| value.as_nanos())
        .unwrap_or_default()
}

fn normalized_path(path: &Path) -> String {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let value = resolved.to_string_lossy().replace('\\', "/");
    if cfg!(windows) {
        value.to_ascii_lowercase()
    } else {
        value
    }
}

fn identity(path: &Path) -> Result<FileIdentity, String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("Unable to inspect {}: {error}", path.display()))?;
    Ok(FileIdentity {
        normalized: normalized_path(path),
        size: metadata.len(),
        modified: modified_nanos(&metadata),
    })
}

fn probe_key(source: &Path, probe: &Path) -> Result<ProbeKey, String> {
    let source = identity(source)?;
    let probe = identity(probe)?;
    Ok(ProbeKey {
        source: source.normalized,
        source_size: source.size,
        source_modified: source.modified,
        probe: probe.normalized,
        probe_size: probe.size,
        probe_modified: probe.modified,
    })
}

pub fn media_info(source: &Path, probe: &Path) -> Option<MediaInfo> {
    let key = probe_key(source, probe).ok()?;
    MEDIA_INFO
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .ok()?
        .get(&key)
        .cloned()
}

pub fn store_media_info(source: &Path, probe: &Path, info: &MediaInfo) {
    let Ok(key) = probe_key(source, probe) else {
        return;
    };
    if let Ok(mut cache) = MEDIA_INFO.get_or_init(|| Mutex::new(HashMap::new())).lock() {
        cache.retain(|candidate, _| candidate.source != key.source || candidate == &key);
        cache.insert(key, info.clone());
    }
}

pub fn file_signature(path: &Path, namespace: &str) -> Result<String, String> {
    let identity = identity(path)?;
    let mut hash = Sha256::new();
    hash.update(namespace.as_bytes());
    hash.update(identity.normalized.as_bytes());
    hash.update(identity.size.to_le_bytes());
    hash.update(identity.modified.to_le_bytes());
    Ok(hex::encode(hash.finalize()))
}

pub fn hardware_cache_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .join("hardware-inventory-v3.json"))
}

fn managed_roots(cache_root: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    MANAGED_DIRECTORIES
        .iter()
        .map(|directory| cache_root.join(directory))
}

fn files_under(root: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let mut pending = vec![root.to_path_buf()];
    let mut files = Vec::new();
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_dir() {
                pending.push(path);
            } else if metadata.is_file() {
                files.push((
                    path,
                    metadata.len(),
                    metadata.modified().unwrap_or(UNIX_EPOCH),
                ));
            }
        }
    }
    files
}

pub fn maintain(cache_root: &Path) {
    let now = SystemTime::now();
    let mut files = managed_roots(cache_root)
        .flat_map(|root| files_under(&root))
        .collect::<Vec<_>>();
    for (path, _, modified) in &files {
        if now
            .duration_since(*modified)
            .is_ok_and(|age| age > CACHE_MAX_AGE)
        {
            let _ = std::fs::remove_file(path);
        }
    }
    files = managed_roots(cache_root)
        .flat_map(|root| files_under(&root))
        .collect();
    let mut total = files.iter().map(|(_, size, _)| size).sum::<u64>();
    if total > CACHE_MAX_BYTES {
        files.sort_by_key(|(_, _, modified)| *modified);
        for (path, size, _) in files {
            if total <= CACHE_MAX_BYTES {
                break;
            }
            if std::fs::remove_file(path).is_ok() {
                total = total.saturating_sub(size);
            }
        }
    }
}

fn status_for(cache_root: &Path) -> CacheStatus {
    let files = managed_roots(cache_root)
        .flat_map(|root| files_under(&root))
        .collect::<Vec<_>>();
    CacheStatus {
        bytes: files.iter().map(|(_, size, _)| size).sum(),
        files: files.len(),
        media_entries: MEDIA_INFO
            .get()
            .and_then(|cache| cache.lock().ok().map(|cache| cache.len()))
            .unwrap_or_default(),
    }
}

#[tauri::command]
pub fn cache_status(app: AppHandle) -> Result<CacheStatus, String> {
    let root = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?;
    Ok(status_for(&root))
}

#[tauri::command]
pub fn clear_cache(app: AppHandle) -> Result<CacheStatus, String> {
    let root = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?;
    for directory in managed_roots(&root) {
        if directory.is_dir() {
            std::fs::remove_dir_all(&directory)
                .map_err(|error| format!("Unable to clear {}: {error}", directory.display()))?;
        }
    }
    let hardware = root.join("hardware-inventory-v3.json");
    if hardware.is_file() {
        std::fs::remove_file(&hardware)
            .map_err(|error| format!("Unable to clear hardware cache: {error}"))?;
    }
    if let Some(cache) = MEDIA_INFO.get()
        && let Ok(mut cache) = cache.lock()
    {
        cache.clear();
    }
    Ok(status_for(&root))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn signature_changes_with_file_metadata() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("clip.bin");
        std::fs::write(&path, b"one").unwrap();
        let first = file_signature(&path, "preview-v1").unwrap();
        std::fs::write(&path, b"changed-size").unwrap();
        let second = file_signature(&path, "preview-v1").unwrap();
        assert_ne!(first, second);
    }

    #[test]
    fn media_probe_cache_invalidates_when_source_changes() {
        let directory = tempdir().unwrap();
        let source = directory.path().join("clip.bin");
        let probe = directory.path().join("ffprobe.exe");
        std::fs::write(&source, b"one").unwrap();
        std::fs::write(&probe, b"probe-version-one").unwrap();
        let info = MediaInfo {
            path: source.to_string_lossy().into_owned(),
            size: 3,
            ..MediaInfo::default()
        };
        store_media_info(&source, &probe, &info);
        assert_eq!(media_info(&source, &probe).unwrap().size, 3);
        std::fs::write(&source, b"changed-size").unwrap();
        assert!(media_info(&source, &probe).is_none());
    }

    #[test]
    fn maintenance_removes_only_managed_old_files() {
        let directory = tempdir().unwrap();
        let managed = directory.path().join("montage");
        let unrelated = directory.path().join("user-project.pmtproject");
        std::fs::create_dir_all(&managed).unwrap();
        std::fs::write(managed.join("cache.bin"), b"cache").unwrap();
        std::fs::write(&unrelated, b"project").unwrap();
        maintain(directory.path());
        assert!(unrelated.is_file());
    }
}
