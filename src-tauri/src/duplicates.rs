use crate::types::DuplicateItem;
use image::imageops::FilterType;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn hash_file(path: &Path) -> Result<String, String> {
    let bytes =
        std::fs::read(path).map_err(|e| format!("Unable to read {}: {e}", path.display()))?;
    Ok(hex::encode(Sha256::digest(bytes)))
}
fn perceptual(path: &Path) -> Option<u64> {
    let image = image::open(path)
        .ok()?
        .grayscale()
        .resize_exact(8, 8, FilterType::Triangle)
        .to_luma8();
    let average = image.pixels().map(|p| p.0[0] as u64).sum::<u64>() / 64;
    Some(image.pixels().enumerate().fold(0u64, |hash, (index, p)| {
        if p.0[0] as u64 >= average {
            hash | (1u64 << index)
        } else {
            hash
        }
    }))
}
fn image_file(path: &Path) -> bool {
    path.extension().and_then(|v| v.to_str()).is_some_and(|v| {
        matches!(
            v.to_ascii_lowercase().as_str(),
            "jpg" | "jpeg" | "png" | "webp" | "avif" | "bmp" | "gif" | "tif" | "tiff"
        )
    })
}

#[tauri::command]
pub async fn analyze_duplicates(paths: Vec<String>) -> Result<Vec<DuplicateItem>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut files = Vec::new();
        for value in paths {
            let path = PathBuf::from(value);
            if path.is_dir() {
                for entry in std::fs::read_dir(path).map_err(|e| e.to_string())? {
                    let p = entry.map_err(|e| e.to_string())?.path();
                    if p.is_file() && image_file(&p) {
                        files.push(p)
                    }
                }
            } else if path.is_file() {
                files.push(path)
            }
        }
        if files.len() > 10_000 {
            return Err("Duplicate scan is limited to 10,000 images at a time.".into());
        }
        let mut records = Vec::new();
        for path in files {
            let exact = hash_file(&path)?;
            let phash = perceptual(&path);
            let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            records.push((path, size, exact, phash));
        }
        let mut exact_groups: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, (_, _, hash, _)) in records.iter().enumerate() {
            exact_groups.entry(hash.clone()).or_default().push(i)
        }
        let mut assigned = vec![None; records.len()];
        let mut group = 0usize;
        let mut similarity = vec!["visual"; records.len()];
        for indexes in exact_groups.values().filter(|v| v.len() > 1) {
            group += 1;
            for i in indexes {
                assigned[*i] = Some(group);
                similarity[*i] = "exact";
            }
        }
        for i in 0..records.len() {
            if assigned[i].is_some() {
                continue;
            }
            let Some(a) = records[i].3 else { continue };
            let mut matches = vec![i];
            for j in i + 1..records.len() {
                if assigned[j].is_none() {
                    if let Some(b) = records[j].3 {
                        if (a ^ b).count_ones() <= 6 {
                            matches.push(j)
                        }
                    }
                }
            }
            if matches.len() > 1 {
                group += 1;
                for index in matches {
                    assigned[index] = Some(group)
                }
            }
        }
        Ok(records
            .into_iter()
            .enumerate()
            .filter_map(|(i, (path, size, exact, phash))| {
                assigned[i].map(|group| DuplicateItem {
                    path: path.to_string_lossy().into_owned(),
                    size,
                    exact_hash: exact,
                    perceptual_hash: phash.map(|v| format!("{v:016x}")),
                    group,
                    similarity: similarity[i].into(),
                })
            })
            .collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn move_duplicate(path: String, folder: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let source = PathBuf::from(&path);
        let destination_dir = PathBuf::from(&folder);
        if !source.is_file() {
            return Err("Duplicate file no longer exists.".into());
        }
        std::fs::create_dir_all(&destination_dir).map_err(|e| e.to_string())?;
        let mut target =
            destination_dir.join(source.file_name().ok_or("Invalid duplicate filename")?);
        let mut counter = 2;
        while target.exists() {
            let stem = source
                .file_stem()
                .and_then(|v| v.to_str())
                .unwrap_or("duplicate");
            let ext = source.extension().and_then(|v| v.to_str()).unwrap_or("");
            target = destination_dir.join(format!(
                "{stem}-{counter}{}",
                if ext.is_empty() {
                    String::new()
                } else {
                    format!(".{ext}")
                }
            ));
            counter += 1;
        }
        std::fs::rename(&source, &target)
            .or_else(|_| {
                std::fs::copy(&source, &target)?;
                std::fs::remove_file(&source)
            })
            .map_err(|e| format!("Unable to move duplicate: {e}"))?;
        Ok(target.to_string_lossy().into_owned())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn delete_duplicate(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let target = PathBuf::from(path);
        if !target.is_file() {
            return Err("Duplicate file no longer exists.".into());
        }
        std::fs::remove_file(target).map_err(|e| format!("Unable to delete duplicate: {e}"))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn list_watch_files(folder: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let root = PathBuf::from(folder);
        if !root.is_dir() {
            return Err("Watch folder is unavailable.".into());
        }
        let mut files = std::fs::read_dir(root)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .map(|v| v.path())
            .filter(|p| p.is_file())
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        files.sort();
        Ok(files)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_image_extensions() {
        assert!(image_file(Path::new("a.webp")));
        assert!(!image_file(Path::new("a.mp4")));
    }
}
