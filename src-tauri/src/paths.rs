use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

fn dev_resources() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources")
}

pub fn resource_root(app: &AppHandle) -> PathBuf {
    let bundled = app.path().resource_dir().ok().map(|p| p.join("resources"));
    bundled.filter(|p| p.exists()).unwrap_or_else(dev_resources)
}

pub fn tool_path(app: &AppHandle, custom: &str, relative: &str) -> Result<PathBuf, String> {
    if !custom.trim().is_empty() {
        let path = PathBuf::from(custom);
        if path.is_file() { return Ok(path); }
        return Err(format!("Configured tool path does not exist: {}", path.display()));
    }
    let path = resource_root(app).join("tools").join(relative);
    if path.is_file() { Ok(path) } else { Err(format!("Bundled tool is missing: {}", path.display())) }
}

pub fn unique_output(path: &Path) -> PathBuf {
    if !path.exists() { return path.to_path_buf(); }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("output");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    for n in 2..10_000 {
        let name = if ext.is_empty() { format!("{stem}_{n}") } else { format!("{stem}_{n}.{ext}") };
        let candidate = parent.join(name);
        if !candidate.exists() { return candidate; }
    }
    parent.join(format!("{stem}_unique.{ext}"))
}

pub fn default_output(input: &Path, suffix: &str, extension: &str, folder: Option<&str>) -> Result<PathBuf, String> {
    if !input.is_file() { return Err(format!("Input file does not exist: {}", input.display())); }
    let parent = match folder.filter(|s| !s.trim().is_empty()) {
        Some(folder) => PathBuf::from(folder),
        None => input.parent().unwrap_or_else(|| Path::new(".")).join("Pixel Media Output"),
    };
    std::fs::create_dir_all(&parent).map_err(|e| format!("Unable to create output folder: {e}"))?;
    let stem = input.file_stem().and_then(|s| s.to_str()).unwrap_or("output");
    let ext = extension.trim_start_matches('.');
    let filename = if ext.is_empty() { format!("{stem}_{suffix}") } else { format!("{stem}_{suffix}.{ext}") };
    Ok(unique_output(&parent.join(filename)))
}

pub fn ensure_output(path: &Path) -> Result<PathBuf, String> {
    let parent = path.parent().ok_or_else(|| "Output path has no parent folder".to_string())?;
    std::fs::create_dir_all(parent).map_err(|e| format!("Unable to create output folder: {e}"))?;
    if parent.metadata().map(|m| m.permissions().readonly()).unwrap_or(false) {
        return Err("Output folder is read-only".into());
    }
    Ok(unique_output(path))
}

#[tauri::command]
pub fn suggest_output(input: String, suffix: String, extension: String, folder: Option<String>) -> Result<String, String> {
    default_output(Path::new(&input), &suffix, &extension, folder.as_deref())
        .map(|p| p.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn safe_name_never_overwrites() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("測試 file.jpg");
        std::fs::write(&input, b"x").unwrap();
        let out_dir = dir.path().join("out");
        let first = default_output(&input, "web", "webp", Some(out_dir.to_str().unwrap())).unwrap();
        std::fs::write(&first, b"x").unwrap();
        let second = default_output(&input, "web", "webp", Some(out_dir.to_str().unwrap())).unwrap();
        assert!(second.ends_with("測試 file_web_2.webp"));
    }

    #[test]
    fn preserves_unicode_and_spaces() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("日本語 한글 image.png");
        std::fs::write(&input, b"x").unwrap();
        let output = default_output(&input, "compressed", "png", None).unwrap();
        assert!(output.to_string_lossy().contains("日本語 한글 image_compressed.png"));
    }
}
