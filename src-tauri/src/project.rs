use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const PROJECT_FORMAT: &str = "pixel-media-toolbox-edit-project";
const CURRENT_PROJECT_VERSION: u64 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentProject {
    path: String,
    name: String,
    updated_at: String,
}

fn data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("Unable to create project data folder: {error}"))?;
    Ok(dir)
}

fn autosave_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(data_dir(app)?.join("edit-studio-recovery.pmtproject"))
}

fn recent_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(data_dir(app)?.join("recent-projects.json"))
}

fn normalize_project_path(path: &str) -> PathBuf {
    let value = PathBuf::from(path);
    if value.extension().and_then(|value| value.to_str()) == Some("pmtproject") {
        value
    } else {
        value.with_extension("pmtproject")
    }
}

fn atomic_write(path: &Path, project: &Value) -> Result<(), String> {
    let parent = path.parent().ok_or("Project path has no parent folder")?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("Unable to create project folder: {error}"))?;
    let temp = parent.join(format!(
        ".{}.tmp",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("project")
    ));
    let bytes = serde_json::to_vec_pretty(project)
        .map_err(|error| format!("Unable to serialize project: {error}"))?;
    std::fs::write(&temp, bytes).map_err(|error| format!("Unable to save project: {error}"))?;
    if path.exists() {
        std::fs::remove_file(path)
            .map_err(|error| format!("Unable to replace existing project: {error}"))?;
    }
    std::fs::rename(&temp, path).map_err(|error| format!("Unable to finalize project: {error}"))
}

fn read_recent(app: &AppHandle) -> Vec<RecentProject> {
    let Ok(path) = recent_path(app) else {
        return Vec::new();
    };
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn remember(app: &AppHandle, path: &Path, project: &Value) -> Result<(), String> {
    let normalized = path.to_string_lossy().into_owned();
    let name = project
        .get("name")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .or_else(|| {
            path.file_stem()
                .and_then(|value| value.to_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| "Untitled Project".into());
    let updated_at = project
        .get("updatedAt")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let mut recent = read_recent(app);
    recent.retain(|item| {
        !item.path.eq_ignore_ascii_case(&normalized) && Path::new(&item.path).is_file()
    });
    recent.insert(
        0,
        RecentProject {
            path: normalized,
            name,
            updated_at,
        },
    );
    recent.truncate(8);
    let bytes = serde_json::to_vec_pretty(&recent).map_err(|error| error.to_string())?;
    std::fs::write(recent_path(app)?, bytes)
        .map_err(|error| format!("Unable to update recent projects: {error}"))
}

fn migrate_project(mut project: Value) -> Result<Value, String> {
    if project.get("format").and_then(Value::as_str) != Some(PROJECT_FORMAT) {
        return Err("This is not a Pixel Media Toolbox Edit Studio project".into());
    }
    let mut version = project.get("version").and_then(Value::as_u64).unwrap_or(0);
    if version > CURRENT_PROJECT_VERSION {
        return Err("This project was created by a newer unsupported version".into());
    }
    while version < CURRENT_PROJECT_VERSION {
        match version {
            0 => {
                project["version"] = Value::from(1);
                version = 1;
            }
            _ => {
                return Err(format!(
                    "No migration is available for project version {version}"
                ));
            }
        }
    }
    Ok(project)
}

#[tauri::command]
pub fn save_edit_project(app: AppHandle, path: String, project: Value) -> Result<String, String> {
    let project = migrate_project(project)?;
    let path = normalize_project_path(&path);
    atomic_write(&path, &project)?;
    remember(&app, &path, &project)?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn load_edit_project(app: AppHandle, path: String) -> Result<Value, String> {
    let path = normalize_project_path(&path);
    let bytes = std::fs::read(&path).map_err(|error| format!("Unable to open project: {error}"))?;
    let project: Value =
        serde_json::from_slice(&bytes).map_err(|error| format!("Invalid project file: {error}"))?;
    let project = migrate_project(project)?;
    remember(&app, &path, &project)?;
    Ok(project)
}

#[tauri::command]
pub fn autosave_edit_project(app: AppHandle, project: Value) -> Result<String, String> {
    let project = migrate_project(project)?;
    let path = autosave_path(&app)?;
    atomic_write(&path, &project)?;
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn recover_edit_project(app: AppHandle) -> Result<Option<Value>, String> {
    let path = autosave_path(&app)?;
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
    let project: Value = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    Ok(Some(migrate_project(project)?))
}

#[tauri::command]
pub fn clear_edit_recovery(app: AppHandle) -> Result<(), String> {
    let path = autosave_path(&app)?;
    if path.is_file() {
        std::fs::remove_file(path).map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn list_recent_projects(app: AppHandle) -> Vec<RecentProject> {
    read_recent(&app)
        .into_iter()
        .filter(|item| Path::new(&item.path).is_file())
        .collect()
}

#[tauri::command]
pub fn missing_project_media(paths: Vec<String>) -> Vec<String> {
    paths
        .into_iter()
        .filter(|path| !Path::new(path).is_file())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_extension_is_added_without_changing_existing_projects() {
        assert_eq!(
            normalize_project_path("demo")
                .extension()
                .and_then(|value| value.to_str()),
            Some("pmtproject")
        );
        assert_eq!(
            normalize_project_path("demo.pmtproject"),
            PathBuf::from("demo.pmtproject")
        );
    }

    #[test]
    fn rejects_non_project_json() {
        assert!(migrate_project(serde_json::json!({ "format": "other" })).is_err());
    }

    #[test]
    fn legacy_projects_use_the_explicit_migration_path() {
        let project = migrate_project(serde_json::json!({
            "format": PROJECT_FORMAT,
            "name": "Legacy"
        }))
        .unwrap();
        assert_eq!(project["version"], 1);
        assert!(
            migrate_project(serde_json::json!({
                "format": PROJECT_FORMAT,
                "version": 99
            }))
            .is_err()
        );
    }
}
