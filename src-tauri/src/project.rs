use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const PROJECT_FORMAT: &str = "pixel-media-toolbox-edit-project";
const CURRENT_PROJECT_VERSION: u64 = 2;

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
            1 => {
                migrate_v1_to_v2(&mut project);
                project["version"] = Value::from(2);
                version = 2;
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

fn migrate_v1_to_v2(project: &mut Value) {
    if let Some(clips) = project.get_mut("visualTrack").and_then(Value::as_array_mut) {
        let mut cursor = 0.0_f64;
        for (index, clip) in clips.iter_mut().enumerate() {
            let duration = clip
                .get("duration")
                .and_then(Value::as_f64)
                .unwrap_or(3.0)
                .max(0.3);
            let source_start = clip
                .get("sourceIn")
                .and_then(Value::as_f64)
                .unwrap_or(0.0)
                .max(0.0);
            let source_media_duration = clip
                .get("sourceDuration")
                .and_then(Value::as_f64)
                .or_else(|| clip.get("sourceOut").and_then(Value::as_f64))
                .unwrap_or(duration)
                .max(duration);
            if index > 0 {
                let transition = clip
                    .get("transition")
                    .and_then(Value::as_str)
                    .unwrap_or("cut");
                let explicit = clip
                    .get("transitionDuration")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                let automatic: f64 = match transition {
                    "cut" => 0.0,
                    "dissolve" | "crossfade" => 0.45,
                    _ => 0.35,
                };
                let overlap =
                    (if explicit > 0.0 { explicit } else { automatic }).min(duration / 3.0);
                cursor = (cursor - overlap).max(0.0);
            }
            clip["timelineStart"] = Value::from(cursor);
            clip["timelineDuration"] = Value::from(duration);
            clip["sourceStart"] = Value::from(source_start);
            clip["sourceMediaDuration"] = Value::from(source_media_duration);
            cursor += duration;
        }
    }
    let volume = project
        .get("musicVolume")
        .and_then(Value::as_f64)
        .unwrap_or(0.72);
    let source_start = project
        .get("musicTrimStart")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    let fade_in = project
        .get("musicFadeIn")
        .and_then(Value::as_f64)
        .unwrap_or(0.4);
    let fade_out = project
        .get("musicFadeOut")
        .and_then(Value::as_f64)
        .unwrap_or(1.0);
    let visual_duration = project
        .get("visualTrack")
        .and_then(Value::as_array)
        .and_then(|clips| clips.last())
        .and_then(|clip| {
            Some(clip.get("timelineStart")?.as_f64()? + clip.get("timelineDuration")?.as_f64()?)
        })
        .unwrap_or(0.0);
    let old_music = project
        .get_mut("musicTrack")
        .and_then(Value::as_array_mut)
        .map(std::mem::take)
        .unwrap_or_default();
    let music: Vec<Value> = old_music
        .into_iter()
        .enumerate()
        .filter_map(|(index, item)| {
            item.as_str().map(|source| {
                serde_json::json!({
                    "id": format!("migrated-music-{index}"),
                    "source": source,
                    "timelineStart": 0.0,
                    "timelineDuration": visual_duration,
                    "sourceStart": source_start,
                    "sourceDuration": visual_duration,
                    "volume": volume,
                    "fadeIn": fade_in,
                    "fadeOut": fade_out
                })
            })
        })
        .collect();
    project["musicTrack"] = Value::Array(music);
    if let Some(object) = project.as_object_mut() {
        object.remove("musicVolume");
        object.remove("musicTrimStart");
        object.remove("musicFadeIn");
        object.remove("musicFadeOut");
    }
}

fn project_data_only(mut project: Value) -> Value {
    if let Some(object) = project.as_object_mut() {
        object.remove("autoEditState");
    }
    if let Some(clips) = project.get_mut("visualTrack").and_then(Value::as_array_mut) {
        for clip in clips {
            if let Some(object) = clip.as_object_mut() {
                object.remove("thumbnailPath");
                object.remove("score");
                object.remove("reason");
            }
        }
    }
    project
}

#[tauri::command]
pub fn save_edit_project(app: AppHandle, path: String, project: Value) -> Result<String, String> {
    let project = project_data_only(migrate_project(project)?);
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
    let project = project_data_only(migrate_project(project)?);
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
        assert_eq!(project["version"], 2);
        assert!(
            migrate_project(serde_json::json!({
                "format": PROJECT_FORMAT,
                "version": 99
            }))
            .is_err()
        );
    }

    #[test]
    fn v1_music_and_timeline_are_migrated_without_derived_cache() {
        let project = migrate_project(serde_json::json!({
            "format": PROJECT_FORMAT,
            "version": 1,
            "visualTrack": [{"duration": 4.0, "sourceIn": 2.0, "sourceOut": 6.0, "sourceDuration": 20.0}],
            "musicTrack": ["music.mp3"],
            "musicVolume": 0.5,
            "musicTrimStart": 1.0,
            "musicFadeIn": 0.2,
            "musicFadeOut": 0.8
        })).unwrap();
        assert_eq!(project["version"], 2);
        assert_eq!(project["visualTrack"][0]["timelineStart"], 0.0);
        assert_eq!(project["visualTrack"][0]["sourceStart"], 2.0);
        assert_eq!(project["musicTrack"][0]["source"], "music.mp3");
        assert_eq!(project["musicTrack"][0]["volume"], 0.5);
    }

    #[test]
    fn saved_project_excludes_regeneratable_analysis() {
        let project = project_data_only(serde_json::json!({
            "format": PROJECT_FORMAT,
            "version": 2,
            "autoEditState": {"beats": [1, 2]},
            "visualTrack": [{"thumbnailPath": "cache.jpg", "score": 1, "reason": "derived", "suggestedIns": [2]}]
        }));
        assert!(project.get("autoEditState").is_none());
        assert!(project["visualTrack"][0].get("thumbnailPath").is_none());
        assert_eq!(project["visualTrack"][0]["suggestedIns"][0], 2);
    }
}
