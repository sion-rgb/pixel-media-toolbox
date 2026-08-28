use crate::design;
use crate::document;
use crate::download;
use crate::hardware;
use crate::paths::{ensure_output, managed_tool_path, tool_path};
use crate::pdf_tools;
use crate::subtitles;
use crate::types::{
    AudioStream, EditTextClip, JobRequest, JobResult, MediaInfo, MontageClip, ProgressPayload,
    ToolStatus,
};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;

pub struct ProcessState {
    cancelled: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl ProcessState {
    pub fn new() -> Self {
        Self {
            cancelled: Mutex::new(HashMap::new()),
        }
    }
    pub(crate) fn token(&self, id: &str) -> Arc<AtomicBool> {
        let token = Arc::new(AtomicBool::new(false));
        if let Ok(mut jobs) = self.cancelled.lock() {
            jobs.insert(id.to_string(), token.clone());
        }
        token
    }
    pub(crate) fn finish(&self, id: &str) {
        if let Ok(mut jobs) = self.cancelled.lock() {
            jobs.remove(id);
        }
    }
}

#[tauri::command]
pub fn cancel_job(job_id: String, state: tauri::State<'_, ProcessState>) -> bool {
    state
        .cancelled
        .lock()
        .ok()
        .and_then(|jobs| jobs.get(&job_id).cloned())
        .map(|token| {
            token.store(true, Ordering::SeqCst);
            true
        })
        .unwrap_or(false)
}

fn parse_ratio(value: &str) -> Option<f64> {
    let (a, b) = value.split_once(':')?;
    Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?)
}

fn parse_fps(value: &str) -> Option<f64> {
    if let Some((n, d)) = value.split_once('/') {
        let n = n.parse::<f64>().ok()?;
        let d = d.parse::<f64>().ok()?;
        if d != 0.0 {
            return Some(n / d);
        }
    }
    value.parse().ok()
}

pub fn inspect_media_sync(ffprobe: &Path, path: &Path) -> Result<MediaInfo, String> {
    if !path.is_file() {
        return Err(format!("Media file does not exist: {}", path.display()));
    }
    let output = std::process::Command::new(ffprobe)
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .output()
        .map_err(|e| format!("Unable to start FFprobe: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "FFprobe failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let value: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Invalid FFprobe response: {e}"))?;
    let streams = value
        .get("streams")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let video = streams
        .iter()
        .find(|s| s.get("codec_type").and_then(Value::as_str) == Some("video"));
    let audio_streams: Vec<AudioStream> = streams
        .iter()
        .filter(|s| s.get("codec_type").and_then(Value::as_str) == Some("audio"))
        .map(|s| AudioStream {
            index: s.get("index").and_then(Value::as_u64).unwrap_or(0) as u32,
            codec: s
                .get("codec_name")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_string(),
            channels: s.get("channels").and_then(Value::as_u64).map(|v| v as u32),
            language: s
                .pointer("/tags/language")
                .and_then(Value::as_str)
                .map(str::to_string),
        })
        .collect();
    let format = value.get("format").cloned().unwrap_or(Value::Null);
    let duration = format
        .get("duration")
        .and_then(Value::as_str)
        .and_then(|s| s.parse().ok())
        .or_else(|| {
            video
                .and_then(|v| v.get("duration"))
                .and_then(Value::as_str)
                .and_then(|s| s.parse().ok())
        })
        .unwrap_or(0.0);
    let rotation = video
        .and_then(|v| {
            v.pointer("/tags/rotate")
                .and_then(Value::as_str)
                .and_then(|s| s.parse().ok())
        })
        .or_else(|| {
            video
                .and_then(|v| v.get("side_data_list"))
                .and_then(Value::as_array)
                .and_then(|list| {
                    list.iter()
                        .find_map(|d| d.get("rotation").and_then(Value::as_i64).map(|n| n as i32))
                })
        });
    let format_name = format
        .get("format_name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let frame_count = video.and_then(|stream| {
        stream
            .get("nb_frames")
            .and_then(Value::as_str)
            .and_then(|value| value.parse::<u64>().ok())
            .or_else(|| stream.get("nb_frames").and_then(Value::as_u64))
    });
    let pixel_format = video
        .and_then(|stream| stream.get("pix_fmt"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let image_container = format_name.split(',').any(|name| {
        name.contains("image2")
            || name.ends_with("_pipe")
            || matches!(name, "avif" | "heif" | "jpegxl" | "ico")
    });
    let animation_container = format_name
        .split(',')
        .any(|name| matches!(name, "gif" | "apng") || name.contains("webp"));
    let is_animated =
        video.is_some() && animation_container && (frame_count.unwrap_or(0) > 1 || duration > 0.25);
    let media_type = if video.is_none() && !audio_streams.is_empty() {
        "audio"
    } else if is_animated {
        "animation"
    } else if video.is_some() && image_container {
        "image"
    } else if video.is_some() {
        "video"
    } else {
        "unknown"
    };
    let metadata_count = format
        .get("tags")
        .and_then(Value::as_object)
        .map_or(0, serde_json::Map::len)
        + streams
            .iter()
            .filter_map(|stream| stream.get("tags").and_then(Value::as_object))
            .map(serde_json::Map::len)
            .sum::<usize>();
    Ok(MediaInfo {
        path: path.to_string_lossy().into_owned(),
        media_type: media_type.into(),
        duration,
        width: video
            .and_then(|v| v.get("width"))
            .and_then(Value::as_u64)
            .map(|v| v as u32),
        height: video
            .and_then(|v| v.get("height"))
            .and_then(Value::as_u64)
            .map(|v| v as u32),
        video_codec: video
            .and_then(|v| v.get("codec_name"))
            .and_then(Value::as_str)
            .map(str::to_string),
        audio_codec: audio_streams.first().map(|s| s.codec.clone()),
        fps: video
            .and_then(|v| v.get("avg_frame_rate"))
            .and_then(Value::as_str)
            .and_then(parse_fps),
        bitrate: format
            .get("bit_rate")
            .and_then(Value::as_str)
            .and_then(|s| s.parse().ok()),
        rotation,
        container: (!format_name.is_empty()).then(|| format_name.to_string()),
        profile: video
            .and_then(|v| v.get("profile"))
            .and_then(Value::as_str)
            .map(str::to_string),
        pixel_format: video
            .and_then(|v| v.get("pix_fmt"))
            .and_then(Value::as_str)
            .map(str::to_string),
        bit_depth: video
            .and_then(|v| v.get("bits_per_raw_sample"))
            .and_then(|value| {
                value
                    .as_str()
                    .and_then(|value| value.parse::<u8>().ok())
                    .or_else(|| value.as_u64().map(|value| value as u8))
            })
            .or_else(|| {
                video
                    .and_then(|v| v.get("pix_fmt"))
                    .and_then(Value::as_str)
                    .and_then(|value| value.contains("10").then_some(10))
            }),
        color_primaries: video
            .and_then(|v| v.get("color_primaries"))
            .and_then(Value::as_str)
            .map(str::to_string),
        color_transfer: video
            .and_then(|v| v.get("color_transfer"))
            .and_then(Value::as_str)
            .map(str::to_string),
        color_space: video
            .and_then(|v| v.get("color_space"))
            .and_then(Value::as_str)
            .map(str::to_string),
        hdr_kind: video.and_then(detect_hdr_kind),
        is_hdr: video.and_then(detect_hdr_kind).is_some(),
        has_alpha: pixel_format.contains("rgba")
            || pixel_format.contains("bgra")
            || pixel_format.contains("yuva")
            || pixel_format.contains("gbrap")
            || pixel_format.starts_with("ya"),
        is_animated,
        frame_count,
        metadata_count,
        audio_streams,
        size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
    })
}

#[tauri::command]
pub async fn inspect_media(
    app: AppHandle,
    path: String,
    ffprobe_path: Option<String>,
) -> Result<MediaInfo, String> {
    let ffprobe = tool_path(
        &app,
        ffprobe_path.as_deref().unwrap_or(""),
        "ffmpeg/ffprobe.exe",
    )?;
    tauri::async_runtime::spawn_blocking(move || inspect_media_sync(&ffprobe, Path::new(&path)))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn generate_preview_proxy(
    app: AppHandle,
    path: String,
    quality: String,
    ffmpeg_path: Option<String>,
) -> Result<String, String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let input = PathBuf::from(&path);
    if !input.is_file() {
        return Err(format!("Preview source is missing: {path}"));
    }
    let ffmpeg = tool_path(
        &app,
        ffmpeg_path.as_deref().unwrap_or(""),
        "ffmpeg/ffmpeg.exe",
    )?;
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .join("edit-studio-proxies");
    std::fs::create_dir_all(&cache)
        .map_err(|error| format!("Unable to create preview cache: {error}"))?;
    let modified = std::fs::metadata(&input)
        .ok()
        .and_then(|metadata| metadata.modified().ok());
    let mut hasher = DefaultHasher::new();
    input.hash(&mut hasher);
    modified.hash(&mut hasher);
    quality.hash(&mut hasher);
    let output = cache.join(format!("{:016x}.mp4", hasher.finish()));
    if output.is_file() && std::fs::metadata(&output).is_ok_and(|value| value.len() > 4096) {
        return Ok(output.to_string_lossy().into_owned());
    }
    let height = match quality.as_str() {
        "low" => 360,
        "medium" => 540,
        "high" => 1080,
        _ => 720,
    };
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = std::process::Command::new(ffmpeg);
        command
            .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
            .arg(&input)
            .args([
                "-vf",
                &format!("scale=-2:{height}:force_original_aspect_ratio=decrease"),
                "-an",
                "-c:v",
                "libx264",
                "-preset",
                "ultrafast",
                "-crf",
                "30",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ])
            .arg(&output);
        #[cfg(windows)]
        command.creation_flags(0x08000000);
        let result = command
            .output()
            .map_err(|error| format!("Unable to start preview proxy: {error}"))?;
        if !result.status.success() {
            let _ = std::fs::remove_file(&output);
            return Err(format!(
                "Preview proxy failed: {}",
                String::from_utf8_lossy(&result.stderr).trim()
            ));
        }
        Ok(output.to_string_lossy().into_owned())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn generate_preview_thumbnail(
    app: AppHandle,
    path: String,
    ffmpeg_path: Option<String>,
) -> Result<String, String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let input = PathBuf::from(&path);
    if !input.is_file() {
        return Err(format!("Preview source is missing: {path}"));
    }
    let ffmpeg = tool_path(
        &app,
        ffmpeg_path.as_deref().unwrap_or(""),
        "ffmpeg/ffmpeg.exe",
    )?;
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .join("edit-studio-proxies");
    std::fs::create_dir_all(&cache)
        .map_err(|error| format!("Unable to create thumbnail cache: {error}"))?;
    let mut hasher = DefaultHasher::new();
    input.hash(&mut hasher);
    std::fs::metadata(&input)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .hash(&mut hasher);
    let output = cache.join(format!("{:016x}.jpg", hasher.finish()));
    if output.is_file() && std::fs::metadata(&output).is_ok_and(|value| value.len() > 512) {
        return Ok(output.to_string_lossy().into_owned());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = std::process::Command::new(ffmpeg);
        command
            .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
            .arg(&input)
            .args([
                "-vf",
                "scale=320:180:force_original_aspect_ratio=decrease,pad=320:180:(ow-iw)/2:(oh-ih)/2",
                "-frames:v",
                "1",
                "-q:v",
                "3",
            ])
            .arg(&output);
        #[cfg(windows)]
        command.creation_flags(0x08000000);
        let result = command
            .output()
            .map_err(|error| format!("Unable to start preview thumbnail: {error}"))?;
        if !result.status.success() {
            let _ = std::fs::remove_file(&output);
            return Err(format!(
                "Preview thumbnail failed: {}",
                String::from_utf8_lossy(&result.stderr).trim()
            ));
        }
        Ok(output.to_string_lossy().into_owned())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn generate_preview_audio(
    app: AppHandle,
    path: String,
    ffmpeg_path: Option<String>,
) -> Result<String, String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let input = PathBuf::from(&path);
    if !input.is_file() {
        return Err(format!("Preview audio is missing: {path}"));
    }
    let ffmpeg = tool_path(
        &app,
        ffmpeg_path.as_deref().unwrap_or(""),
        "ffmpeg/ffmpeg.exe",
    )?;
    let cache = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .join("edit-studio-proxies");
    std::fs::create_dir_all(&cache)
        .map_err(|error| format!("Unable to create audio preview cache: {error}"))?;
    let mut hasher = DefaultHasher::new();
    input.hash(&mut hasher);
    std::fs::metadata(&input)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .hash(&mut hasher);
    let output = cache.join(format!("{:016x}.mp3", hasher.finish()));
    if output.is_file() && std::fs::metadata(&output).is_ok_and(|value| value.len() > 1024) {
        return Ok(output.to_string_lossy().into_owned());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let mut command = std::process::Command::new(ffmpeg);
        command
            .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
            .arg(&input)
            .args(["-vn", "-c:a", "libmp3lame", "-b:a", "128k"])
            .arg(&output);
        #[cfg(windows)]
        command.creation_flags(0x08000000);
        let result = command
            .output()
            .map_err(|error| format!("Unable to start audio preview: {error}"))?;
        if !result.status.success() {
            let _ = std::fs::remove_file(&output);
            return Err(format!(
                "Audio preview failed: {}",
                String::from_utf8_lossy(&result.stderr).trim()
            ));
        }
        Ok(output.to_string_lossy().into_owned())
    })
    .await
    .map_err(|error| error.to_string())?
}

fn version_line(path: &Path, arg: &str) -> Option<String> {
    let output = std::process::Command::new(path).arg(arg).output().ok()?;
    let text = if output.stdout.is_empty() {
        &output.stderr
    } else {
        &output.stdout
    };
    String::from_utf8_lossy(text)
        .lines()
        .next()
        .map(str::to_string)
}

fn ffmpeg_component_names(path: &Path, flag: &str) -> Vec<String> {
    let Ok(output) = std::process::Command::new(path)
        .args(["-hide_banner", flag])
        .output()
    else {
        return Vec::new();
    };
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    let mut names: Vec<String> = text
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let flags = fields.next()?;
            let name = fields.next()?;
            (flags.len() >= 2 && !flags.starts_with('-') && name != "=").then(|| name.to_string())
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

fn detect_hdr_kind(video: &Value) -> Option<String> {
    let transfer = video
        .get("color_transfer")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let primaries = video
        .get("color_primaries")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match transfer {
        "smpte2084" => Some("HDR10 / PQ".into()),
        "arib-std-b67" => Some("HLG".into()),
        _ if primaries == "bt2020" => Some("BT.2020".into()),
        _ => None,
    }
}

#[tauri::command]
pub async fn detect_tools(app: AppHandle, refresh: Option<bool>) -> Result<ToolStatus, String> {
    let ffmpeg = tool_path(&app, "", "ffmpeg/ffmpeg.exe")?;
    let ffprobe = tool_path(&app, "", "ffmpeg/ffprobe.exe")?;
    let exif = tool_path(&app, "", "exiftool/exiftool.exe")?;
    let yt_dlp = managed_tool_path(&app, "", "yt-dlp.exe", "downloader/yt-dlp.exe")?;
    let deno = tool_path(&app, "", "downloader/deno.exe")?;
    let qpdf = tool_path(&app, "", "pdf/qpdf/qpdf.exe")?;
    let pdfium = tool_path(&app, "", "pdf/pdfium/pdfium.dll")?;
    tauri::async_runtime::spawn_blocking(move || {
        let inventory = hardware::inventory(&ffmpeg, refresh.unwrap_or(false));
        let scheduler = hardware::scheduler_status(&inventory);
        let media_encoders = ffmpeg_component_names(&ffmpeg, "-encoders");
        let media_muxers = ffmpeg_component_names(&ffmpeg, "-muxers");
        ToolStatus {
            ffmpeg: version_line(&ffmpeg, "-version"),
            ffprobe: version_line(&ffprobe, "-version"),
            exiftool: version_line(&exif, "-ver"),
            yt_dlp: version_line(&yt_dlp, "--version"),
            deno: version_line(&deno, "--version"),
            qpdf: version_line(&qpdf, "--version"),
            pdfium: pdfium
                .is_file()
                .then(|| "PDFium chromium/7881 (dynamic library)".into()),
            hardware_encoders: inventory
                .capabilities
                .iter()
                .filter(|item| item.usable)
                .map(|item| item.label.clone())
                .collect(),
            hardware_capabilities: inventory.capabilities,
            hardware_decoders: inventory.decoders,
            hardware_devices: inventory.devices,
            scheduler,
            media_encoders,
            media_muxers,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn read_metadata(
    app: AppHandle,
    path: String,
    exiftool_path: Option<String>,
) -> Result<Value, String> {
    let exif = tool_path(
        &app,
        exiftool_path.as_deref().unwrap_or(""),
        "exiftool/exiftool.exe",
    )?;
    tauri::async_runtime::spawn_blocking(move || {
        let output = std::process::Command::new(exif)
            .args(["-json", "-G1", "-n", "-charset", "filename=UTF8"])
            .arg(&path)
            .output()
            .map_err(|e| format!("Unable to start ExifTool: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "ExifTool failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let parsed: Value = serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
        Ok(parsed
            .as_array()
            .and_then(|a| a.first())
            .cloned()
            .unwrap_or(json!({})))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn opt_str<'a>(req: &'a JobRequest, key: &str, default: &'a str) -> &'a str {
    req.options
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or(default)
}
fn opt_f64(req: &JobRequest, key: &str, default: f64) -> f64 {
    req.options
        .get(key)
        .and_then(Value::as_f64)
        .unwrap_or(default)
}
fn opt_u64(req: &JobRequest, key: &str, default: u64) -> u64 {
    req.options
        .get(key)
        .and_then(Value::as_u64)
        .unwrap_or(default)
}

fn quality_crf(quality: &str) -> &'static str {
    match quality {
        "small" | "smaller" => "30",
        "high" | "high-quality" => "18",
        _ => "23",
    }
}
fn image_quality(quality: &str) -> &'static str {
    match quality {
        "small" | "smaller" => "55",
        "high" | "high-quality" => "90",
        _ => "78",
    }
}

fn requested_codec(req: &JobRequest, default: &str) -> String {
    match opt_str(req, "codec", default) {
        "h265" | "x265" => "hevc".into(),
        "h264" | "hevc" | "av1" | "vp9" => opt_str(req, "codec", default).into(),
        _ => default.into(),
    }
}

fn cpu_encoder(codec: &str) -> &'static str {
    match codec {
        "hevc" => "libx265",
        "av1" => "libsvtav1",
        "vp9" => "libvpx-vp9",
        _ => "libx264",
    }
}

fn select_hardware_encoder(
    app: &AppHandle,
    req: &JobRequest,
    codec: &str,
) -> Result<Option<String>, String> {
    if codec == "vp9" || opt_str(req, "hardwareEncoder", "auto") == "cpu" {
        return Ok(None);
    }
    let ffmpeg = tool_path(app, opt_str(req, "ffmpegPath", ""), "ffmpeg/ffmpeg.exe")?;
    let requested = opt_str(req, "hardwareEncoder", "auto");
    let excluded: HashSet<String> = req
        .options
        .get("hardwareExcludeDevices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect();
    Ok(hardware::assign_encoder(
        &ffmpeg,
        &req.job_id,
        requested,
        codec,
        &req.action,
        &excluded,
    )
    .map(|selection| selection.encoder))
}

fn push_video_encoder(
    args: &mut Vec<OsString>,
    req: &JobRequest,
    encoder: &str,
    quality: &str,
    hdr: bool,
) {
    push(args, &["-c:v", encoder]);
    for value in hardware::encoder_device_args(&req.job_id, encoder) {
        args.push(value.into());
    }
    if encoder.ends_with("_nvenc") {
        push(args, &["-cq", quality, "-preset", "p5"]);
    } else if encoder.ends_with("_qsv") || encoder.ends_with("_amf") {
        push(args, &["-global_quality", quality]);
    } else if encoder == "libsvtav1" {
        push(args, &["-crf", quality, "-preset", "8"]);
    } else {
        push(args, &["-crf", quality, "-preset", "medium"]);
    }
    if hdr {
        if encoder.ends_with("_nvenc") || encoder.ends_with("_qsv") || encoder.ends_with("_amf") {
            push(args, &["-pix_fmt", "p010le"]);
        } else {
            push(args, &["-pix_fmt", "yuv420p10le"]);
        }
        push(
            args,
            &[
                "-color_primaries",
                "bt2020",
                "-color_trc",
                "smpte2084",
                "-colorspace",
                "bt2020nc",
            ],
        );
    }
}

fn container_accepts(container: &str, video: Option<&str>, audio: Option<&str>) -> bool {
    match container {
        "mp4" | "mov" | "m4v" => {
            matches!(
                video,
                None | Some("h264" | "hevc" | "av1" | "mpeg4" | "prores")
            ) && matches!(audio, None | Some("aac" | "alac" | "mp3" | "ac3" | "eac3"))
        }
        "webm" => {
            matches!(video, None | Some("vp8" | "vp9" | "av1"))
                && matches!(audio, None | Some("opus" | "vorbis"))
        }
        "mkv" => true,
        _ => false,
    }
}

fn smart_copy_allowed(req: &JobRequest, info: Option<&MediaInfo>, output: &Path) -> bool {
    if !req
        .options
        .get("smartCopy")
        .and_then(Value::as_bool)
        .unwrap_or(true)
    {
        return false;
    }
    let container = output
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    info.is_some_and(|info| {
        container_accepts(
            &container,
            info.video_codec.as_deref(),
            info.audio_codec.as_deref(),
        ) && opt_str(req, "codec", "auto") == "auto"
            && req
                .options
                .get("advancedResolution")
                .and_then(Value::as_str)
                .is_none_or(|v| v == "keep")
            && req.options.get("fps").is_none()
            && req
                .options
                .get("videoBitrate")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
    })
}

fn hdr_filter(req: &JobRequest, info: Option<&MediaInfo>) -> Option<String> {
    let is_hdr = info.is_some_and(|value| value.is_hdr);
    if !is_hdr || opt_str(req, "hdrMode", "preserve") != "sdr" {
        return None;
    }
    Some("zscale=t=linear:npl=100,format=gbrpf32le,tonemap=tonemap=hable:desat=0,zscale=p=bt709:t=bt709:m=bt709:r=tv,format=yuv420p".into())
}

struct PreparedJob {
    args: Vec<OsString>,
    output: PathBuf,
    duration: f64,
    hardware_encoder: Option<String>,
    cleanup: Vec<PathBuf>,
}

fn push(args: &mut Vec<OsString>, values: &[&str]) {
    args.extend(values.iter().map(OsString::from));
}

fn build_resize_filter(req: &JobRequest) -> String {
    let preset = opt_str(req, "resolution", "1080p");
    let ratio = opt_str(req, "ratio", "16:9");
    let mode = opt_str(req, "mode", "fit");
    let height = match preset {
        "4k" => 2160,
        "1440p" => 1440,
        "720p" => 720,
        _ => 1080,
    };
    let width =
        ((height as f64 * parse_ratio(ratio).unwrap_or(16.0 / 9.0)) / 2.0).round() as i32 * 2;
    match mode {
        "crop" | "fill" => format!(
            "scale={width}:{height}:force_original_aspect_ratio=increase,crop={width}:{height}"
        ),
        _ => format!(
            "scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color=black"
        ),
    }
}

fn ass_time(seconds: f64) -> String {
    let total = (seconds.max(0.0) * 100.0).round() as u64;
    format!(
        "{}:{:02}:{:02}.{:02}",
        total / 360_000,
        (total / 6_000) % 60,
        (total / 100) % 60,
        total % 100
    )
}

fn ass_color(hex: &str, opacity: f64) -> String {
    let value = hex.trim_start_matches('#');
    let (r, g, b) = if value.len() >= 6 {
        (&value[0..2], &value[2..4], &value[4..6])
    } else {
        ("FF", "FF", "FF")
    };
    let alpha = ((1.0 - opacity.clamp(0.0, 1.0)) * 255.0).round() as u8;
    format!("&H{alpha:02X}{b}{g}{r}")
}

fn ass_escape_text(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('{', "\\{")
        .replace('}', "\\}")
        .replace("\r\n", "\\N")
        .replace(['\r', '\n'], "\\N")
}

fn write_text_track_ass(
    output: &Path,
    clips: &[EditTextClip],
    width: u32,
    height: u32,
) -> Result<PathBuf, String> {
    let path = output
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!(
            ".pmt-{}-text.ass",
            output
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or("edit-studio")
                .replace(|value: char| !value.is_ascii_alphanumeric(), "")
        ));
    let mut ass = format!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: {width}\nPlayResY: {height}\nScaledBorderAndShadow: yes\nWrapStyle: 2\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n"
    );
    for (index, clip) in clips.iter().enumerate() {
        let font = if clip.font_family.trim().is_empty() {
            "Microsoft JhengHei"
        } else {
            clip.font_family.as_str()
        };
        let border_style = if clip.background { 3 } else { 1 };
        ass.push_str(&format!(
            "Style: Text{index},{font},{},{},&H00FFFFFF,&H00000000,&H88000000,{},{},0,0,100,100,0,0,{border_style},{},{},5,20,20,20,1\n",
            clip.font_size.clamp(12.0, 240.0),
            ass_color(&clip.color, clip.opacity),
            if clip.bold { -1 } else { 0 },
            if clip.italic { -1 } else { 0 },
            clip.outline.clamp(0.0, 12.0),
            clip.shadow.clamp(0.0, 12.0),
        ));
    }
    ass.push_str("\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n");
    for (index, clip) in clips.iter().enumerate() {
        let x = (clip.x.clamp(0.0, 1.0) * width as f64).round();
        let y = (clip.y.clamp(0.0, 1.0) * height as f64).round();
        let alignment = match clip.align.as_str() {
            "left" => 4,
            "right" => 6,
            _ => 5,
        };
        let fade_in = (clip.fade_in.max(0.0) * 1000.0).round() as u64;
        let fade_out = (clip.fade_out.max(0.0) * 1000.0).round() as u64;
        let motion = match clip.animation.as_str() {
            "slide" => format!(
                "\\move({},{x},{x},{y},0,{})",
                (x - width as f64 * 0.08).round(),
                fade_in.max(350)
            ),
            "pop" => format!(
                "\\pos({x},{y})\\fscx70\\fscy70\\t(0,{},\\fscx100\\fscy100)",
                fade_in.max(280)
            ),
            _ => format!("\\pos({x},{y})"),
        };
        let fade = if clip.animation == "none" && fade_in == 0 && fade_out == 0 {
            String::new()
        } else {
            format!("\\fad({fade_in},{fade_out})")
        };
        ass.push_str(&format!(
            "Dialogue: 0,{},{},Text{index},,0,0,0,,{{\\an{alignment}{motion}{fade}}}{}\n",
            ass_time(clip.start),
            ass_time(clip.start + clip.duration.max(0.1)),
            ass_escape_text(&clip.text)
        ));
    }
    std::fs::write(&path, ass.as_bytes())
        .map_err(|error| format!("Unable to prepare Text Track: {error}"))?;
    Ok(path)
}

fn subtitle_filter_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .replace(':', "\\:")
        .replace('\'', "\\'")
}

fn prepare_photo_video(app: Option<&AppHandle>, req: &JobRequest) -> Result<PreparedJob, String> {
    if let Some(value) = req.options.get("timeline")
        && value.is_array()
    {
        let timeline: Vec<MontageClip> = serde_json::from_value(value.clone())
            .map_err(|error| format!("Invalid Smart Montage draft: {error}"))?;
        if !timeline.is_empty() {
            return prepare_smart_montage(app, req, &timeline);
        }
    }
    let image_count = opt_u64(req, "imageCount", req.inputs.len() as u64) as usize;
    if image_count < 1 || image_count > req.inputs.len() {
        return Err("Photo Video needs at least one image".into());
    }
    let output = ensure_output(Path::new(
        req.output.as_ref().ok_or("No output path was provided")?,
    ))?;
    let duration = opt_f64(req, "slideDuration", 3.0).clamp(0.3, 60.0);
    let transition_duration = opt_f64(req, "transitionDuration", 0.5).clamp(0.1, duration / 2.0);
    let (width, height) = opt_str(req, "size", "1920x1080")
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
        .unwrap_or((1920, 1080));
    let mut args: Vec<OsString> = vec!["-hide_banner".into(), "-y".into()];
    for image in req.inputs.iter().take(image_count) {
        push(
            &mut args,
            &["-loop", "1", "-t", &duration.to_string(), "-i"],
        );
        args.push(image.into());
    }
    for audio in req.inputs.iter().skip(image_count) {
        push(&mut args, &["-i"]);
        args.push(audio.into());
    }
    let fit = opt_str(req, "fit", "fit");
    let requested_motion = opt_str(req, "kenBurns", "none");
    let motion = if requested_motion == "none" && opt_str(req, "transition", "fade") == "slow-zoom"
    {
        "zoom-in"
    } else {
        requested_motion
    };
    let mut filters = String::new();
    for i in 0..image_count {
        let base = if fit == "fill" {
            format!(
                "scale={width}:{height}:force_original_aspect_ratio=increase,crop={width}:{height}"
            )
        } else if fit == "blur" {
            format!(
                "split[fg{i}][bg{i}];[bg{i}]scale={width}:{height}:force_original_aspect_ratio=increase,crop={width}:{height},boxblur=24[bb{i}];[fg{i}]scale={width}:{height}:force_original_aspect_ratio=decrease[ff{i}];[bb{i}][ff{i}]overlay=(W-w)/2:(H-h)/2"
            )
        } else {
            format!(
                "scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color=black"
            )
        };
        let zoom = match motion {
            "zoom-in" => format!(
                ",zoompan=z='min(zoom+0.00045,1.09)':d={}:s={}x{}:fps=30",
                (duration * 30.0).round(),
                width,
                height
            ),
            "zoom-out" => format!(
                ",zoompan=z='if(eq(on,1),1.09,max(1.0,zoom-0.00045))':d={}:s={}x{}:fps=30",
                (duration * 30.0).round(),
                width,
                height
            ),
            "pan-left" => format!(
                ",zoompan=z=1.08:x='(iw-iw/zoom)*(1-on/{})':y='(ih-ih/zoom)/2':d={}:s={}x{}:fps=30",
                (duration * 30.0).round(),
                (duration * 30.0).round(),
                width,
                height
            ),
            "pan-right" => format!(
                ",zoompan=z=1.08:x='(iw-iw/zoom)*on/{}':y='(ih-ih/zoom)/2':d={}:s={}x{}:fps=30",
                (duration * 30.0).round(),
                (duration * 30.0).round(),
                width,
                height
            ),
            "random" if i % 2 == 0 => format!(
                ",zoompan=z='min(zoom+0.00035,1.07)':d={}:s={}x{}:fps=30",
                (duration * 30.0).round(),
                width,
                height
            ),
            "random" => format!(
                ",zoompan=z=1.07:x='(iw-iw/zoom)*on/{}':y='(ih-ih/zoom)/2':d={}:s={}x{}:fps=30",
                (duration * 30.0).round(),
                (duration * 30.0).round(),
                width,
                height
            ),
            _ => String::new(),
        };
        filters.push_str(&format!(
            "[{i}:v]{base}{zoom},setsar=1,fps=30,format=yuv420p[v{i}];"
        ));
    }
    let transition = match opt_str(req, "transition", "fade") {
        "slide" => "slideright",
        "dissolve" => "dissolve",
        "crossfade" => "fade",
        "slow-zoom" => "fade",
        "none" => "none",
        _ => "fade",
    };
    if image_count == 1 {
        filters.push_str("[v0]null[vout];");
    } else if transition == "none" {
        for i in 0..image_count {
            filters.push_str(&format!("[v{i}]"));
        }
        filters.push_str(&format!("concat=n={image_count}:v=1:a=0[vout];"));
    } else {
        let mut previous = "v0".to_string();
        for i in 1..image_count {
            let label = format!("vx{i}");
            let offset = i as f64 * duration - i as f64 * transition_duration;
            filters.push_str(&format!("[{previous}][v{i}]xfade=transition={transition}:duration={transition_duration}:offset={offset}[{label}];"));
            previous = label;
        }
        filters.push_str(&format!("[{previous}]null[vout];"));
    }
    let audio_count = req.inputs.len() - image_count;
    if audio_count > 0 {
        for i in image_count..req.inputs.len() {
            filters.push_str(&format!("[{i}:a]"));
        }
        filters.push_str(&format!("concat=n={audio_count}:v=0:a=1[aout];"));
    }
    if filters.ends_with(';') {
        filters.pop();
    }
    push(&mut args, &["-filter_complex", &filters, "-map", "[vout]"]);
    if audio_count > 0 {
        push(&mut args, &["-map", "[aout]", "-shortest"]);
    }
    let hardware_encoder = app
        .map(|app| select_hardware_encoder(app, req, "h264"))
        .transpose()?
        .flatten();
    let encoder = hardware_encoder.as_deref().unwrap_or("libx264");
    push_video_encoder(
        &mut args,
        req,
        encoder,
        quality_crf(opt_str(req, "quality", "balanced")),
        false,
    );
    push(&mut args, &["-pix_fmt", "yuv420p", "-r", "30"]);
    if audio_count > 0 {
        push(&mut args, &["-c:a", "aac", "-b:a", "192k"]);
    }
    push(
        &mut args,
        &["-movflags", "+faststart", "-progress", "pipe:1", "-nostats"],
    );
    args.push(output.as_os_str().into());
    Ok(PreparedJob {
        args,
        output,
        duration: image_count as f64 * duration,
        hardware_encoder,
        cleanup: Vec::new(),
    })
}

fn prepare_smart_montage(
    app: Option<&AppHandle>,
    req: &JobRequest,
    timeline: &[MontageClip],
) -> Result<PreparedJob, String> {
    let output = ensure_output(Path::new(
        req.output.as_ref().ok_or("No output path was provided")?,
    ))?;
    let (width, height) = opt_str(req, "size", "1920x1080")
        .split_once('x')
        .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
        .unwrap_or((1920, 1080));
    let ffprobe = if let Some(app) = app {
        tool_path(app, opt_str(req, "ffprobePath", ""), "ffmpeg/ffprobe.exe")?
    } else {
        let path = PathBuf::from(opt_str(req, "ffprobePath", ""));
        if !path.is_file() {
            return Err("Smart Montage test runtime needs FFprobe".into());
        }
        path
    };
    let music_paths: Vec<String> = req
        .options
        .get("musicPaths")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let text_clips: Vec<EditTextClip> = req
        .options
        .get("textClips")
        .cloned()
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| format!("Invalid Text Track: {error}"))?
        .unwrap_or_default();
    let mut cleanup = Vec::new();
    let mut args: Vec<OsString> = vec!["-hide_banner".into(), "-y".into()];
    let mut source_infos = Vec::new();
    for clip in timeline {
        if !Path::new(&clip.source).is_file() {
            return Err(format!("Draft media is missing: {}", clip.source));
        }
        if clip.kind == "photo" {
            push(
                &mut args,
                &[
                    "-loop",
                    "1",
                    "-t",
                    &clip.duration.max(0.3).to_string(),
                    "-i",
                ],
            );
            args.push(clip.source.clone().into());
            source_infos.push(None);
        } else {
            let source_span = (clip.source_out - clip.source_in)
                .max(clip.duration.max(0.3) * clip.speed.clamp(0.5, 4.0));
            push(
                &mut args,
                &[
                    "-ss",
                    &clip.source_in.max(0.0).to_string(),
                    "-t",
                    &source_span.to_string(),
                    "-i",
                ],
            );
            args.push(clip.source.clone().into());
            source_infos.push(inspect_media_sync(&ffprobe, Path::new(&clip.source)).ok());
        }
    }
    for music in &music_paths {
        if Path::new(music).is_file() {
            push(&mut args, &["-i"]);
            args.push(music.into());
        }
    }
    let has_photos = timeline.iter().any(|clip| clip.kind == "photo");
    let has_hdr = source_infos.iter().flatten().any(|info| info.is_hdr);
    let all_video_hdr = !has_photos
        && source_infos
            .iter()
            .all(|info| info.as_ref().is_some_and(|value| value.is_hdr));
    let preserve_hdr = opt_str(req, "hdrMode", "preserve") == "preserve" && all_video_hdr;
    let fit = opt_str(req, "fit", "blur");
    let transition_duration = |clip: &MontageClip| {
        let automatic = match clip.transition.as_str() {
            "cut" => 0.04,
            "slide" => 0.35_f64.min(clip.duration / 3.0),
            "dissolve" => 0.45_f64.min(clip.duration / 3.0),
            "fade" => 0.40_f64.min(clip.duration / 3.0),
            _ => 0.40_f64.min(clip.duration / 3.0),
        };
        if clip.transition_duration > 0.0 {
            clip.transition_duration.clamp(0.04, clip.duration / 3.0)
        } else {
            automatic
        }
    };
    let mut clip_starts = vec![0.0];
    let mut preview_duration = timeline[0].duration.max(0.3);
    for clip in timeline.iter().skip(1) {
        let overlap = transition_duration(clip);
        clip_starts.push((preview_duration - overlap).max(0.0));
        preview_duration += clip.duration.max(0.3) - overlap;
    }
    let mut filters = String::new();
    for (index, clip) in timeline.iter().enumerate() {
        let mut chain = String::new();
        if source_infos
            .get(index)
            .and_then(Option::as_ref)
            .is_some_and(|info| info.is_hdr)
            && !preserve_hdr
        {
            chain.push_str("zscale=t=linear:npl=100,format=gbrpf32le,tonemap=tonemap=hable:desat=0,zscale=p=bt709:t=bt709:m=bt709:r=tv,format=yuv420p,");
        }
        let clip_fit = clip.fit.as_deref().unwrap_or(fit);
        if clip_fit == "fill" {
            let scale = clip.crop_scale.clamp(1.0, 3.0);
            let scaled_width = (width as f64 * scale).round() as u32;
            let scaled_height = (height as f64 * scale).round() as u32;
            chain.push_str(&format!(
                "scale={scaled_width}:{scaled_height}:force_original_aspect_ratio=increase,crop={width}:{height}:(iw-{width})*{}:(ih-{height})*{}",
                clip.crop_x.clamp(0.0, 1.0),
                clip.crop_y.clamp(0.0, 1.0)
            ));
        } else {
            chain.push_str(&format!(
                "scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color=black"
            ));
        }
        if clip.kind == "photo" {
            let frames = (clip.duration.max(0.3) * 30.0).round();
            let motion = if clip.motion == "auto" {
                match index % 4 {
                    0 => "zoom-in",
                    1 => "zoom-out",
                    2 => "pan-left",
                    _ => "pan-right",
                }
            } else {
                clip.motion.as_str()
            };
            match motion {
                "zoom-in" => chain.push_str(&format!(
                    ",zoompan=z='min(zoom+0.00035,1.06)':d={frames}:s={width}x{height}:fps=30"
                )),
                "zoom-out" => chain.push_str(&format!(
                    ",zoompan=z='if(eq(on,1),1.06,max(1.0,zoom-0.00035))':d={frames}:s={width}x{height}:fps=30"
                )),
                "pan-left" => chain.push_str(&format!(
                    ",zoompan=z=1.06:x='(iw-iw/zoom)*(1-on/{frames})':y='(ih-ih/zoom)/2':d={frames}:s={width}x{height}:fps=30"
                )),
                "pan-right" => chain.push_str(&format!(
                    ",zoompan=z=1.06:x='(iw-iw/zoom)*(on/{frames})':y='(ih-ih/zoom)/2':d={frames}:s={width}x{height}:fps=30"
                )),
                _ => {}
            }
        }
        let speed_filter = if clip.kind == "video" {
            format!("setpts=(PTS-STARTPTS)/{},", clip.speed.clamp(0.5, 4.0))
        } else {
            "setpts=PTS-STARTPTS,".into()
        };
        filters.push_str(&format!(
            "[{index}:v]{chain},trim=duration={},{speed_filter}setsar=1,fps=30,format={}[v{index}];",
            clip.duration.max(0.3),
            if preserve_hdr { "yuv420p10le" } else { "yuv420p" }
        ));
    }
    let mut clip_audio_labels = Vec::new();
    for (index, clip) in timeline.iter().enumerate() {
        let has_audio = source_infos
            .get(index)
            .and_then(Option::as_ref)
            .and_then(|info| info.audio_codec.as_ref())
            .is_some();
        if clip.kind != "video" || !has_audio || clip.volume <= 0.001 {
            continue;
        }
        let label = format!("clipaudio{index}");
        let start_ms = (clip_starts[index] * 1000.0).round() as u64;
        let fade_in = clip.audio_fade_in.clamp(0.0, clip.duration / 2.0);
        let fade_out = clip.audio_fade_out.clamp(0.0, clip.duration / 2.0);
        let mut audio_chain = format!(
            "asetpts=PTS-STARTPTS,atempo={},volume={},atrim=0:{}",
            clip.speed.clamp(0.5, 4.0),
            clip.volume.clamp(0.0, 1.5),
            clip.duration.max(0.3)
        );
        if fade_in > 0.0 {
            audio_chain.push_str(&format!(",afade=t=in:st=0:d={fade_in}"));
        }
        if fade_out > 0.0 {
            audio_chain.push_str(&format!(
                ",afade=t=out:st={}:d={fade_out}",
                (clip.duration - fade_out).max(0.0)
            ));
        }
        filters.push_str(&format!(
            "[{index}:a]{audio_chain},adelay={start_ms}:all=1[{label}];"
        ));
        clip_audio_labels.push(label);
    }
    let mut previous = "v0".to_string();
    let mut visible_duration = timeline[0].duration.max(0.3);
    let visual_output = if text_clips.is_empty() {
        "vout"
    } else {
        "vbase"
    };
    if timeline.len() == 1 {
        filters.push_str(&format!("[v0]null[{visual_output}];"));
    } else {
        for (index, clip) in timeline.iter().enumerate().skip(1) {
            let transition = match clip.transition.as_str() {
                "slide" => "slideleft",
                "dissolve" => "dissolve",
                "fade" => "fadeblack",
                _ => "fade",
            };
            let transition_duration = transition_duration(clip);
            let offset = (visible_duration - transition_duration).max(0.0);
            let label = format!("mx{index}");
            filters.push_str(&format!(
                "[{previous}][v{index}]xfade=transition={transition}:duration={transition_duration}:offset={offset}[{label}];"
            ));
            visible_duration += clip.duration.max(0.3) - transition_duration;
            previous = label;
        }
        filters.push_str(&format!("[{previous}]null[{visual_output}];"));
    }
    if !text_clips.is_empty() {
        let ass_path = write_text_track_ass(&output, &text_clips, width, height)?;
        let escaped = subtitle_filter_path(&ass_path);
        filters.push_str(&format!("[vbase]subtitles='{escaped}'[vout];"));
        cleanup.push(ass_path);
    }
    let music_start = timeline.len();
    let usable_music = music_paths
        .iter()
        .filter(|path| Path::new(path).is_file())
        .count();
    let music_trim = opt_f64(req, "musicTrimStart", 0.0).max(0.0);
    let music_volume = opt_f64(req, "musicVolume", 0.72).clamp(0.0, 1.5);
    let music_fade_in = opt_f64(req, "musicFadeIn", 0.0).clamp(0.0, visible_duration / 2.0);
    let music_fade_out = opt_f64(req, "musicFadeOut", 1.0).clamp(0.0, visible_duration / 2.0);
    let music_chain = format!(
        "atrim=start={music_trim}:duration={visible_duration},asetpts=PTS-STARTPTS,volume={music_volume},afade=t=in:st=0:d={music_fade_in},afade=t=out:st={}:d={music_fade_out}",
        (visible_duration - music_fade_out).max(0.0)
    );
    if usable_music == 1 {
        filters.push_str(&format!("[{music_start}:a]{music_chain}[musicbed];"));
    } else if usable_music > 1 {
        for index in 0..usable_music {
            filters.push_str(&format!("[{}:a]", music_start + index));
        }
        filters.push_str(&format!(
            "concat=n={usable_music}:v=0:a=1,{music_chain}[musicbed];"
        ));
    }
    let has_audio_out = usable_music > 0 || !clip_audio_labels.is_empty();
    if has_audio_out {
        let auto_ducking = req
            .options
            .get("autoDucking")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if auto_ducking && usable_music > 0 && !clip_audio_labels.is_empty() {
            for label in &clip_audio_labels {
                filters.push_str(&format!("[{label}]"));
            }
            filters.push_str(&format!(
                "amix=inputs={}:duration=longest:normalize=0[clipmix];[clipmix]asplit=2[duckside][clipout];[musicbed][duckside]sidechaincompress=threshold=0.025:ratio=8:attack=20:release=450[ducked];[ducked][clipout]amix=inputs=2:duration=first:normalize=0,alimiter=limit=0.95[aout];",
                clip_audio_labels.len()
            ));
        } else {
            let mut labels = Vec::new();
            if usable_music > 0 {
                labels.push("musicbed".to_string());
            }
            labels.extend(clip_audio_labels);
            if labels.len() == 1 {
                filters.push_str(&format!("[{}]anull[aout];", labels[0]));
            } else {
                for label in &labels {
                    filters.push_str(&format!("[{label}]"));
                }
                filters.push_str(&format!(
                    "amix=inputs={}:duration=first:normalize=0,alimiter=limit=0.95[aout];",
                    labels.len()
                ));
            }
        }
    }
    if filters.ends_with(';') {
        filters.pop();
    }
    push(&mut args, &["-filter_complex", &filters, "-map", "[vout]"]);
    if has_audio_out {
        push(
            &mut args,
            &["-map", "[aout]", "-c:a", "aac", "-b:a", "192k"],
        );
    } else {
        push(&mut args, &["-an"]);
    }
    let codec = requested_codec(req, if preserve_hdr { "hevc" } else { "h264" });
    let hardware_encoder = app
        .map(|app| select_hardware_encoder(app, req, &codec))
        .transpose()?
        .flatten();
    let encoder = hardware_encoder
        .as_deref()
        .unwrap_or_else(|| cpu_encoder(&codec));
    push_video_encoder(
        &mut args,
        req,
        encoder,
        quality_crf(opt_str(req, "quality", "balanced")),
        preserve_hdr && has_hdr,
    );
    push(
        &mut args,
        &[
            "-r",
            "30",
            "-movflags",
            "+faststart",
            "-progress",
            "pipe:1",
            "-nostats",
        ],
    );
    args.push(output.as_os_str().into());
    Ok(PreparedJob {
        args,
        output,
        duration: visible_duration,
        hardware_encoder,
        cleanup,
    })
}

fn prepare_ffmpeg(app: &AppHandle, req: &JobRequest) -> Result<PreparedJob, String> {
    if req.action == "video.photo_video" {
        return prepare_photo_video(Some(app), req);
    }
    if req.inputs.is_empty() {
        return Err("No input files selected".into());
    }
    for input in &req.inputs {
        if !Path::new(input).is_file() {
            return Err(format!("Input file is missing: {input}"));
        }
    }
    let output = ensure_output(Path::new(
        req.output.as_ref().ok_or("No output path was provided")?,
    ))?;
    let ffprobe = tool_path(app, opt_str(req, "ffprobePath", ""), "ffmpeg/ffprobe.exe")?;
    let infos: Vec<MediaInfo> = req
        .inputs
        .iter()
        .filter_map(|p| inspect_media_sync(&ffprobe, Path::new(p)).ok())
        .collect();
    if matches!(
        req.action.split('.').next(),
        Some("video" | "image" | "audio")
    ) && infos.is_empty()
    {
        return Err(format!(
            "Bundled FFmpeg could not inspect the actual stream in {}. The extension alone is not treated as compatibility.",
            req.inputs[0]
        ));
    }
    if req.action == "video.merge" && infos.len() != req.inputs.len() {
        return Err("One or more merge inputs could not be decoded by bundled FFmpeg".into());
    }
    let duration = if req.action == "video.merge" {
        infos.iter().map(|i| i.duration).sum()
    } else {
        infos.first().map(|i| i.duration).unwrap_or(0.0)
    };
    let mut args: Vec<OsString> = Vec::new();
    push(&mut args, &["-hide_banner", "-y"]);
    let mut cleanup = Vec::new();
    let mut hardware_encoder = None;
    if req.action == "video.merge" {
        let concat = output
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(format!(
                ".pmt-{}-concat.txt",
                req.job_id.replace(|c: char| !c.is_ascii_alphanumeric(), "")
            ));
        let mut content = String::new();
        for input in &req.inputs {
            let escaped = input
                .replace('\\', "/")
                .replace('’', "'")
                .replace('\'', "'\\''");
            content.push_str(&format!("file '{escaped}'\n"));
        }
        std::fs::write(&concat, content)
            .map_err(|e| format!("Unable to prepare merge list: {e}"))?;
        push(&mut args, &["-f", "concat", "-safe", "0", "-i"]);
        args.push(concat.as_os_str().to_os_string());
        let compatible = infos.len() == req.inputs.len()
            && infos.windows(2).all(|w| {
                w[0].video_codec == w[1].video_codec
                    && w[0].audio_codec == w[1].audio_codec
                    && w[0].width == w[1].width
                    && w[0].height == w[1].height
            });
        if compatible {
            push(&mut args, &["-c", "copy"]);
        } else {
            let first = infos.first();
            let w = first.and_then(|i| i.width).unwrap_or(1920);
            let h = first.and_then(|i| i.height).unwrap_or(1080);
            let source_hdr = infos.iter().any(|info| info.is_hdr);
            let preserve_hdr = source_hdr
                && infos.iter().all(|info| info.is_hdr)
                && opt_str(req, "hdrMode", "preserve") == "preserve";
            let codec = requested_codec(req, if preserve_hdr { "hevc" } else { "h264" });
            hardware_encoder = select_hardware_encoder(app, req, &codec)?;
            let encoder = hardware_encoder
                .as_deref()
                .unwrap_or_else(|| cpu_encoder(&codec));
            let mut filter = format!(
                "scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2"
            );
            if source_hdr && !preserve_hdr {
                filter = format!(
                    "zscale=t=linear:npl=100,format=gbrpf32le,tonemap=tonemap=hable:desat=0,zscale=p=bt709:t=bt709:m=bt709:r=tv,format=yuv420p,{filter}"
                );
            }
            push(&mut args, &["-vf", &filter]);
            push_video_encoder(&mut args, req, encoder, "23", preserve_hdr);
            push(&mut args, &["-c:a", "aac"]);
        }
        cleanup.push(concat);
    } else {
        if req.action == "video.extract_frames" && opt_str(req, "frameMode", "one") == "one" {
            push(&mut args, &["-ss", opt_str(req, "timestamp", "0")]);
        }
        let quick_operation = opt_str(req, "operation", "trim");
        let copy_path = (req.action == "video.convert"
            && smart_copy_allowed(req, infos.first(), &output))
            || (req.action == "video.quick_edit"
                && matches!(quick_operation, "trim" | "remove-audio" | "replace-audio"));
        let large_input = infos.first().is_some_and(|info| {
            info.width
                .unwrap_or(0)
                .saturating_mul(info.height.unwrap_or(0))
                >= 1280 * 720
        });
        let simple_pipeline = matches!(req.action.as_str(), "video.convert" | "video.compress")
            && hdr_filter(req, infos.first()).is_none()
            && req
                .options
                .get("advancedResolution")
                .and_then(Value::as_str)
                .is_none_or(|value| value == "keep");
        if !copy_path
            && large_input
            && simple_pipeline
            && opt_str(req, "hardwareEncoder", "auto") != "cpu"
        {
            let codec = requested_codec(req, "h264");
            let _ = select_hardware_encoder(app, req, &codec)?;
            for value in hardware::decode_args_for_assignment(&req.job_id) {
                args.push(value.into());
            }
        }
        push(&mut args, &["-i"]);
        args.push(OsString::from(&req.inputs[0]));
        if req.action == "video.quick_edit" {
            let operation = opt_str(req, "operation", "trim");
            let extra = if operation == "replace-audio" {
                "audioPath"
            } else if operation == "watermark" {
                "watermarkPath"
            } else {
                ""
            };
            if !extra.is_empty() {
                if let Some(path) = req
                    .options
                    .get(extra)
                    .and_then(Value::as_str)
                    .filter(|p| !p.is_empty())
                {
                    push(&mut args, &["-i"]);
                    args.push(path.into());
                }
            }
        }
    }

    let action = req.action.as_str();
    match action {
        "video.convert" | "video.compress" => {
            let format = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("mp4")
                .to_ascii_lowercase();
            if action == "video.convert" && smart_copy_allowed(req, infos.first(), &output) {
                push(&mut args, &["-map", "0", "-c", "copy"]);
                if format == "mp4" {
                    push(&mut args, &["-movflags", "+faststart"]);
                }
                push(&mut args, &["-progress", "pipe:1", "-nostats"]);
                args.push(output.as_os_str().to_os_string());
                return Ok(PreparedJob {
                    args,
                    output,
                    duration,
                    hardware_encoder: None,
                    cleanup,
                });
            }
            let mut codec = if format == "webm" {
                "vp9".to_string()
            } else {
                requested_codec(req, "h264")
            };
            let source_hdr = infos.first().is_some_and(|info| info.is_hdr);
            if source_hdr
                && opt_str(req, "hdrMode", "preserve") == "preserve"
                && opt_str(req, "codec", "auto") == "auto"
            {
                codec = "hevc".into();
            }
            let acodec = if format == "webm" { "libopus" } else { "aac" };
            hardware_encoder = select_hardware_encoder(app, req, &codec)?;
            let encoder = hardware_encoder
                .as_deref()
                .unwrap_or_else(|| cpu_encoder(&codec));
            let crf = req
                .options
                .get("crf")
                .and_then(Value::as_u64)
                .map(|v| v.to_string())
                .unwrap_or_else(|| quality_crf(opt_str(req, "quality", "balanced")).to_string());
            push(&mut args, &["-map", "0:v:0", "-map", "0:a?"]);
            push_video_encoder(
                &mut args,
                req,
                encoder,
                &crf,
                source_hdr && opt_str(req, "hdrMode", "preserve") == "preserve",
            );
            push(
                &mut args,
                &["-c:a", acodec, "-b:a", opt_str(req, "audioBitrate", "160k")],
            );
            if let Some(fps) = req.options.get("fps").and_then(Value::as_u64) {
                push(&mut args, &["-r", &fps.to_string()]);
            }
            if let Some(threads) = req
                .options
                .get("threads")
                .and_then(Value::as_u64)
                .filter(|v| *v > 0)
            {
                push(&mut args, &["-threads", &threads.to_string()]);
            }
            if let Some(bitrate) = req
                .options
                .get("videoBitrate")
                .and_then(Value::as_str)
                .filter(|v| !v.trim().is_empty())
            {
                push(&mut args, &["-b:v", bitrate]);
            }
            let mut filters = Vec::new();
            if let Some(filter) = hdr_filter(req, infos.first()) {
                filters.push(filter);
            }
            if let Some(resolution) = req
                .options
                .get("advancedResolution")
                .and_then(Value::as_str)
                .filter(|v| *v != "keep")
            {
                let height = resolution.trim_end_matches('p');
                filters.push(format!("scale=-2:{height}"));
            }
            if !filters.is_empty() {
                push(&mut args, &["-vf", &filters.join(",")]);
            }
            if format == "mp4" {
                push(&mut args, &["-movflags", "+faststart"]);
            }
        }
        "video.resize" => {
            let source_hdr = infos.first().is_some_and(|info| info.is_hdr);
            let preserve_hdr = source_hdr && opt_str(req, "hdrMode", "preserve") == "preserve";
            let codec = requested_codec(req, if preserve_hdr { "hevc" } else { "h264" });
            hardware_encoder = select_hardware_encoder(app, req, &codec)?;
            let encoder = hardware_encoder
                .as_deref()
                .unwrap_or_else(|| cpu_encoder(&codec));
            let mut filters = Vec::new();
            if let Some(filter) = hdr_filter(req, infos.first()) {
                filters.push(filter);
            }
            filters.push(build_resize_filter(req));
            push(&mut args, &["-vf", &filters.join(",")]);
            push_video_encoder(
                &mut args,
                req,
                encoder,
                quality_crf(opt_str(req, "quality", "balanced")),
                preserve_hdr,
            );
            push(&mut args, &["-c:a", "aac", "-movflags", "+faststart"]);
        }
        "video.quick_edit" | "subtitle.burn" => {
            let operation = if action == "subtitle.burn" {
                "burn-subtitle"
            } else {
                opt_str(req, "operation", "trim")
            };
            let mut video_filter = String::new();
            let mut audio_filter = String::new();
            match operation {
                "trim" => push(
                    &mut args,
                    &[
                        "-ss",
                        &opt_f64(req, "start", 0.0).max(0.0).to_string(),
                        "-to",
                        &opt_f64(req, "end", duration).max(0.1).to_string(),
                    ],
                ),
                "crop" => {
                    video_filter = format!(
                        "crop={}:{}:{}:{}",
                        opt_u64(req, "cropWidth", 1280),
                        opt_u64(req, "cropHeight", 720),
                        opt_u64(req, "cropX", 0),
                        opt_u64(req, "cropY", 0)
                    )
                }
                "rotate-left" => video_filter = "transpose=2".into(),
                "rotate-right" => video_filter = "transpose=1".into(),
                "flip-horizontal" => video_filter = "hflip".into(),
                "flip-vertical" => video_filter = "vflip".into(),
                "remove-audio" => push(&mut args, &["-an"]),
                "replace-audio" => {
                    push(&mut args, &["-map", "0:v:0", "-map", "1:a:0", "-shortest"])
                }
                "speed" => {
                    let speed = opt_f64(req, "speed", 1.0).clamp(0.25, 4.0);
                    video_filter = format!("setpts={}/PTS", 1.0 / speed);
                    audio_filter = format!("atempo={speed}");
                }
                "fade" => {
                    let fade = opt_f64(req, "fadeDuration", 1.0).clamp(0.1, 10.0);
                    video_filter = format!(
                        "fade=t=in:st=0:d={fade},fade=t=out:st={}:d={fade}",
                        (duration - fade).max(0.0)
                    );
                    audio_filter = format!(
                        "afade=t=in:st=0:d={fade},afade=t=out:st={}:d={fade}",
                        (duration - fade).max(0.0)
                    );
                }
                "watermark" => {
                    push(
                        &mut args,
                        &[
                            "-filter_complex",
                            "[1:v]scale=iw*0.18:-1[wm];[0:v][wm]overlay=W-w-24:H-h-24[v]",
                            "-map",
                            "[v]",
                            "-map",
                            "0:a?",
                        ],
                    );
                }
                "burn-subtitle" => {
                    let path = if action == "subtitle.burn" {
                        req.inputs.get(1).map(String::as_str).unwrap_or("")
                    } else {
                        opt_str(req, "subtitlePath", "")
                    };
                    let escaped = path
                        .replace('\\', "/")
                        .replace(':', "\\:")
                        .replace('\'', "\\'");
                    video_filter = format!("subtitles='{escaped}'");
                }
                "gif" => {
                    video_filter = "fps=12,scale=960:-2:flags=lanczos".into();
                    push(&mut args, &["-loop", "0"]);
                }
                "animated-webp" => {
                    video_filter = "fps=15,scale=1280:-2:flags=lanczos".into();
                    push(&mut args, &["-c:v", "libwebp_anim", "-loop", "0", "-an"]);
                }
                "thumbnail" => {
                    push(
                        &mut args,
                        &["-ss", opt_str(req, "timestamp", "0"), "-frames:v", "1"],
                    );
                }
                "contact-sheet" => {
                    video_filter = "fps=1/10,scale=320:-1,tile=4x3".into();
                    push(&mut args, &["-frames:v", "1"]);
                }
                _ => {}
            }
            if !video_filter.is_empty() {
                push(&mut args, &["-vf", &video_filter]);
            }
            if !audio_filter.is_empty() {
                push(&mut args, &["-af", &audio_filter]);
            }
            if !matches!(
                operation,
                "gif" | "animated-webp" | "thumbnail" | "contact-sheet"
            ) {
                let can_copy = matches!(operation, "trim" | "remove-audio" | "replace-audio")
                    && req
                        .options
                        .get("smartCopy")
                        .and_then(Value::as_bool)
                        .unwrap_or(true);
                if can_copy {
                    push(&mut args, &["-c:v", "copy"]);
                    if operation == "replace-audio" {
                        push(&mut args, &["-c:a", "aac", "-b:a", "160k"]);
                    } else if operation != "remove-audio" {
                        push(&mut args, &["-c:a", "copy"]);
                    }
                } else {
                    let source_hdr = infos.first().is_some_and(|info| info.is_hdr);
                    let preserve_hdr = source_hdr
                        && opt_str(req, "hdrMode", "preserve") == "preserve"
                        && !matches!(operation, "burn-subtitle" | "watermark");
                    let codec = requested_codec(req, if preserve_hdr { "hevc" } else { "h264" });
                    hardware_encoder = select_hardware_encoder(app, req, &codec)?;
                    let encoder = hardware_encoder
                        .as_deref()
                        .unwrap_or_else(|| cpu_encoder(&codec));
                    push_video_encoder(&mut args, req, encoder, "22", preserve_hdr);
                    if operation != "remove-audio" {
                        push(&mut args, &["-c:a", "aac", "-b:a", "160k"]);
                    }
                }
                push(&mut args, &["-movflags", "+faststart"]);
            }
        }
        "video.extract_audio" | "audio.extract" => {
            let ext = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("mp3")
                .to_ascii_lowercase();
            let codec = match ext.as_str() {
                "wav" => "pcm_s16le",
                "flac" => "flac",
                "aac" | "m4a" => "aac",
                "ogg" => "libvorbis",
                "opus" => "libopus",
                _ => "libmp3lame",
            };
            let stream = opt_u64(req, "streamIndex", 0);
            push(
                &mut args,
                &["-map", &format!("0:a:{stream}"), "-vn", "-c:a", codec],
            );
            if !matches!(ext.as_str(), "wav" | "flac") {
                push(&mut args, &["-b:a", opt_str(req, "bitrate", "192k")]);
            }
            if let Some(rate) = req.options.get("sampleRate").and_then(Value::as_u64) {
                push(&mut args, &["-ar", &rate.to_string()]);
            }
            if let Some(channels) = req.options.get("channels").and_then(Value::as_u64) {
                push(&mut args, &["-ac", &channels.to_string()]);
            }
        }
        "video.extract_frames" => match opt_str(req, "frameMode", "one") {
            "seconds" => push(
                &mut args,
                &[
                    "-vf",
                    &format!("fps=1/{}", opt_f64(req, "interval", 5.0).max(0.01)),
                ],
            ),
            "frames" => push(
                &mut args,
                &[
                    "-vf",
                    &format!(
                        "select=not(mod(n\\,{}))",
                        opt_u64(req, "interval", 30).max(1)
                    ),
                    "-vsync",
                    "vfr",
                ],
            ),
            "fps" => push(
                &mut args,
                &[
                    "-vf",
                    &format!("fps={}", opt_f64(req, "fpsSampling", 1.0).max(0.01)),
                ],
            ),
            _ => push(&mut args, &["-frames:v", "1"]),
        },
        "image.convert" | "image.compress" | "image.webp_avif" | "web.image_optimizer" => {
            if action == "web.image_optimizer" {
                push(
                    &mut args,
                    &[
                        "-vf",
                        &format!("scale='min({},iw)':-2", opt_u64(req, "maxWidth", 1920)),
                    ],
                );
            }
            let ext = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("jpg")
                .to_ascii_lowercase();
            let q = image_quality(opt_str(req, "quality", "balanced"));
            match ext.as_str() {
                "jpg" | "jpeg" => push(
                    &mut args,
                    &[
                        "-q:v",
                        if q == "90" {
                            "2"
                        } else if q == "55" {
                            "8"
                        } else {
                            "4"
                        },
                    ],
                ),
                "png" => push(&mut args, &["-compression_level", "8"]),
                "webp" => push(&mut args, &["-c:v", "libwebp", "-quality", q]),
                "avif" => push(
                    &mut args,
                    &[
                        "-c:v",
                        "libaom-av1",
                        "-crf",
                        if q == "90" {
                            "20"
                        } else if q == "55" {
                            "40"
                        } else {
                            "30"
                        },
                        "-still-picture",
                        "1",
                    ],
                ),
                _ => {}
            }
            push(&mut args, &["-frames:v", "1"]);
        }
        "image.resize" | "design.social_resize" => {
            let custom = req.options.get("size").and_then(Value::as_str);
            let (width, height) = custom
                .and_then(|s| s.split_once('x'))
                .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
                .unwrap_or((
                    opt_u64(req, "width", 1920) as u32,
                    opt_u64(req, "height", 1080) as u32,
                ));
            let mode = opt_str(req, "mode", "fit");
            let filter = if mode == "crop" || mode == "fill" {
                format!(
                    "scale={width}:{height}:force_original_aspect_ratio=increase,crop={width}:{height}"
                )
            } else {
                format!(
                    "scale={width}:{height}:force_original_aspect_ratio=decrease,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color=black@0"
                )
            };
            push(&mut args, &["-vf", &filter, "-frames:v", "1"]);
        }
        "image.crop" => {
            let w = opt_u64(req, "cropWidth", 100);
            let h = opt_u64(req, "cropHeight", 100);
            let x = opt_u64(req, "cropX", 0);
            let y = opt_u64(req, "cropY", 0);
            push(
                &mut args,
                &["-vf", &format!("crop={w}:{h}:{x}:{y}"), "-frames:v", "1"],
            );
        }
        "audio.convert" => {
            let ext = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("mp3")
                .to_ascii_lowercase();
            let codec = match ext.as_str() {
                "wav" => "pcm_s16le",
                "flac" => "flac",
                "aac" | "m4a" => "aac",
                "ogg" => "libvorbis",
                "opus" => "libopus",
                _ => "libmp3lame",
            };
            push(&mut args, &["-vn", "-c:a", codec]);
            if !matches!(ext.as_str(), "wav" | "flac") {
                push(&mut args, &["-b:a", opt_str(req, "bitrate", "192k")]);
            }
        }
        "audio.normalize" => {
            let ext = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("m4a")
                .to_ascii_lowercase();
            let codec = match ext.as_str() {
                "wav" => "pcm_s16le",
                "flac" => "flac",
                _ => "aac",
            };
            push(
                &mut args,
                &[
                    "-af",
                    &format!("loudnorm=I={}:TP=-1.5:LRA=11", opt_f64(req, "lufs", -16.0)),
                    "-c:a",
                    codec,
                ],
            );
            if codec == "aac" {
                push(&mut args, &["-b:a", "192k"]);
            }
        }
        "audio.trim" => {
            let ext = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("m4a")
                .to_ascii_lowercase();
            let codec = match ext.as_str() {
                "wav" => "pcm_s16le",
                "flac" => "flac",
                _ => "aac",
            };
            push(
                &mut args,
                &[
                    "-ss",
                    &opt_f64(req, "start", 0.0).max(0.0).to_string(),
                    "-to",
                    &opt_f64(req, "end", duration).max(0.01).to_string(),
                    "-c:a",
                    codec,
                ],
            );
            if codec == "aac" {
                push(&mut args, &["-b:a", "192k"]);
            }
        }
        _ => return Err(format!("Unknown media operation: {action}")),
    }
    push(&mut args, &["-progress", "pipe:1", "-nostats"]);
    args.push(output.as_os_str().to_os_string());
    Ok(PreparedJob {
        args,
        output,
        duration,
        hardware_encoder,
        cleanup,
    })
}

async fn run_ffmpeg(
    app: &AppHandle,
    req: &JobRequest,
    prepared: &PreparedJob,
    token: Arc<AtomicBool>,
) -> Result<String, String> {
    let ffmpeg = tool_path(app, opt_str(req, "ffmpegPath", ""), "ffmpeg/ffmpeg.exe")?;
    let mut command = Command::new(&ffmpeg);
    command
        .args(&prepared.args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    #[cfg(windows)]
    {
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .spawn()
        .map_err(|e| format!("Unable to start FFmpeg: {e}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or("Unable to read FFmpeg progress")?;
    let stderr = child.stderr.take().ok_or("Unable to read FFmpeg errors")?;
    let stderr_task = tokio::spawn(async move {
        let mut bytes = Vec::new();
        let mut stream = stderr;
        let _ = stream.read_to_end(&mut bytes).await;
        String::from_utf8_lossy(&bytes).into_owned()
    });
    let mut lines = BufReader::new(stdout).lines();
    let started = Instant::now();
    let mut last_percent = 0.0;
    while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
        if token.load(Ordering::SeqCst) {
            let _ = child.kill().await;
            let _ = child.wait().await;
            return Err("Job cancelled".into());
        }
        if let Some(value) = line
            .strip_prefix("out_time_us=")
            .or_else(|| line.strip_prefix("out_time_ms="))
        {
            let seconds = value.parse::<f64>().unwrap_or(0.0) / 1_000_000.0;
            let percent = if prepared.duration > 0.0 {
                (seconds / prepared.duration * 100.0).clamp(last_percent, 99.5)
            } else {
                last_percent
            };
            last_percent = percent;
            let eta = if percent > 0.5 {
                Some(
                    ((started.elapsed().as_secs_f64() / percent) * (100.0 - percent)).max(0.0)
                        as u64,
                )
            } else {
                None
            };
            let _ = app.emit(
                "job-progress",
                ProgressPayload {
                    job_id: req.job_id.clone(),
                    percent,
                    processed_seconds: seconds,
                    eta_seconds: eta,
                    filename: Path::new(&req.inputs[0])
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("media")
                        .to_string(),
                    phase: "processing".into(),
                    downloaded_bytes: None,
                    total_bytes: None,
                    speed_bytes: None,
                    indeterminate: prepared.duration <= 0.0,
                },
            );
        }
    }
    let status = child
        .wait()
        .await
        .map_err(|e| format!("Unable to wait for FFmpeg: {e}"))?;
    let stderr_text = stderr_task.await.unwrap_or_default();
    if !status.success() {
        let tail = stderr_text
            .lines()
            .rev()
            .take(16)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        return Err(format!(
            "FFmpeg failed (exit code {}).\n{}",
            status.code().unwrap_or(-1),
            tail
        ));
    }
    Ok(stderr_text)
}

fn process_special(app: &AppHandle, req: &JobRequest) -> Result<Option<JobResult>, String> {
    if req.action.starts_with("subtitle.") && req.action != "subtitle.burn" {
        return subtitles::process(req).map(Some);
    }
    let started = Instant::now();
    let input = Path::new(req.inputs.first().ok_or("No input selected")?);
    let output = ensure_output(Path::new(req.output.as_ref().ok_or("No output path")?))?;
    let original_bytes = std::fs::metadata(input).map(|m| m.len()).unwrap_or(0);
    let detail = match req.action.as_str() {
        "design.svg_optimize" => {
            design::optimize_svg(input, &output)?;
            "Optimized SVG structure and whitespace".to_string()
        }
        "design.safe_area" => {
            design::safe_area_guide(opt_str(req, "preset", "tiktok"), &output)?;
            "Exported safe-area guide from config preset".to_string()
        }
        "image.metadata" | "image.privacy_clean" => {
            std::fs::copy(input, &output)
                .map_err(|e| format!("Unable to create safe output copy: {e}"))?;
            let exif = tool_path(
                app,
                opt_str(req, "exiftoolPath", ""),
                "exiftool/exiftool.exe",
            )?;
            let operation = opt_str(
                req,
                "metadataAction",
                if req.action == "image.privacy_clean" {
                    "removeAll"
                } else {
                    "removeGps"
                },
            );
            let mut cmd = std::process::Command::new(exif);
            cmd.args(["-overwrite_original", "-charset", "filename=UTF8"]);
            match operation {
                "removeAll" => {
                    cmd.arg("-all=");
                }
                "keepCopyright" => {
                    cmd.args([
                        "-all=",
                        "-tagsFromFile",
                        "@",
                        "-Copyright",
                        "-CopyrightNotice",
                        "-Rights",
                    ]);
                }
                _ => {
                    cmd.args(["-gps:all=", "-xmp:geotag="]);
                }
            }
            let result = cmd
                .arg(&output)
                .output()
                .map_err(|e| format!("Unable to start ExifTool: {e}"))?;
            if !result.status.success() {
                return Err(format!(
                    "ExifTool failed: {}",
                    String::from_utf8_lossy(&result.stderr)
                ));
            }
            format!("ExifTool metadata operation completed: {operation}")
        }
        _ => return Ok(None),
    };
    let result_bytes = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
    Ok(Some(JobResult {
        job_id: req.job_id.clone(),
        output: output.to_string_lossy().into_owned(),
        original_bytes,
        result_bytes,
        duration_ms: started.elapsed().as_millis(),
        details: detail,
    }))
}

fn output_size(path: &Path) -> u64 {
    if path.to_string_lossy().contains('%') {
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .split('%')
            .next()
            .unwrap_or("");
        std::fs::read_dir(parent)
            .ok()
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().starts_with(stem))
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len())
            .sum()
    } else {
        std::fs::metadata(path).map(|m| m.len()).unwrap_or(0)
    }
}

#[tauri::command]
pub async fn process_media_job(
    app: AppHandle,
    request: JobRequest,
    state: tauri::State<'_, ProcessState>,
) -> Result<JobResult, String> {
    let token = state.token(&request.job_id);
    let started = Instant::now();
    let result = async {
        if request.action.starts_with("download.") {
            return download::process_download(&app, &request, token.clone()).await;
        }
        if request.action.starts_with("document.") {
            return document::process(&app, &request, token.clone()).await;
        }
        if request.action.starts_with("pdf.") {
            return pdf_tools::process_pdf(&app, &request, token.clone()).await;
        }
        let app_clone = app.clone();
        let special_req = request.clone();
        if let Some(result) =
            tauri::async_runtime::spawn_blocking(move || process_special(&app_clone, &special_req))
                .await
                .map_err(|e| e.to_string())??
        {
            let _ = app.emit(
                "job-progress",
                ProgressPayload {
                    job_id: request.job_id.clone(),
                    percent: 100.0,
                    processed_seconds: 0.0,
                    eta_seconds: Some(0),
                    filename: request
                        .inputs
                        .first()
                        .and_then(|p| Path::new(p).file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or("file")
                        .to_string(),
                    phase: "done".into(),
                    downloaded_bytes: None,
                    total_bytes: None,
                    speed_bytes: None,
                    indeterminate: false,
                },
            );
            return Ok(result);
        }
        let mut attempt_request = request.clone();
        let mut failed_devices: Vec<String> = Vec::new();
        let (prepared, details) = loop {
            let prepared = prepare_ffmpeg(&app, &attempt_request)?;
            let assignment = hardware::assignment(&request.job_id);
            match run_ffmpeg(&app, &request, &prepared, token.clone()).await {
                Ok(_) => {
                    let completed = assignment
                        .map(|item| {
                            format!(
                                "Completed with {} on {} ({})",
                                prepared.hardware_encoder.as_deref().unwrap_or("FFmpeg"),
                                item.device_name,
                                item.device_id
                            )
                        })
                        .unwrap_or_else(|| {
                            if failed_devices.is_empty() {
                                "Completed with CPU / software FFmpeg".into()
                            } else {
                                format!(
                                    "Hardware paths {} failed; completed safely with CPU / software FFmpeg",
                                    failed_devices.join(", ")
                                )
                            }
                        });
                    break (prepared, completed);
                }
                Err(error)
                    if prepared.hardware_encoder.is_some()
                        && !token.load(Ordering::SeqCst) =>
                {
                    let Some(assignment) = assignment else {
                        return Err(error);
                    };
                    failed_devices.push(format!(
                        "{}:{}",
                        assignment.device_name,
                        prepared.hardware_encoder.as_deref().unwrap_or("encoder")
                    ));
                    let _ = std::fs::remove_file(&prepared.output);
                    hardware::release(&request.job_id);
                    let mut device_ids: Vec<String> = attempt_request
                        .options
                        .get("hardwareExcludeDevices")
                        .and_then(Value::as_array)
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect();
                    device_ids.push(assignment.device_id);
                    if let Some(object) = attempt_request.options.as_object_mut() {
                        object.insert(
                            "hardwareExcludeDevices".into(),
                            Value::Array(device_ids.into_iter().map(Value::String).collect()),
                        );
                        object.insert("hardwareEncoder".into(), Value::String("auto".into()));
                    }
                }
                Err(error) => return Err(error),
            }
        };
        for cleanup in &prepared.cleanup {
            let _ = std::fs::remove_file(cleanup);
        }
        let original_bytes = request
            .inputs
            .iter()
            .filter_map(|p| std::fs::metadata(p).ok().map(|m| m.len()))
            .sum();
        let result_bytes = output_size(&prepared.output);
        let _ = app.emit(
            "job-progress",
            ProgressPayload {
                job_id: request.job_id.clone(),
                percent: 100.0,
                processed_seconds: prepared.duration,
                eta_seconds: Some(0),
                filename: Path::new(&request.inputs[0])
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("media")
                    .to_string(),
                phase: "done".into(),
                downloaded_bytes: None,
                total_bytes: None,
                speed_bytes: None,
                indeterminate: false,
            },
        );
        Ok(JobResult {
            job_id: request.job_id.clone(),
            output: prepared.output.to_string_lossy().into_owned(),
            original_bytes,
            result_bytes,
            duration_ms: started.elapsed().as_millis(),
            details,
        })
    }
    .await;
    hardware::release(&request.job_id);
    state.finish(&request.job_id);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;
    #[test]
    fn parses_fractional_frame_rate() {
        assert!((parse_fps("30000/1001").unwrap() - 29.970).abs() < 0.01);
    }
    #[test]
    fn resize_filter_never_stretches() {
        let req = JobRequest {
            job_id: "1".into(),
            action: "video.resize".into(),
            inputs: vec![],
            output: None,
            options: json!({"resolution":"1080p","ratio":"9:16","mode":"fit"}),
        };
        let filter = build_resize_filter(&req);
        assert!(filter.contains("force_original_aspect_ratio=decrease"));
        assert!(filter.contains("pad="));
    }

    #[test]
    fn smart_copy_respects_real_container_codec_rules() {
        assert!(container_accepts("mp4", Some("hevc"), Some("aac")));
        assert!(container_accepts("webm", Some("av1"), Some("opus")));
        assert!(!container_accepts("mp4", Some("vp9"), Some("opus")));
        assert!(!container_accepts("webm", Some("h264"), Some("aac")));
    }

    #[test]
    fn hdr_metadata_detects_pq_hlg_and_bt2020() {
        assert_eq!(
            detect_hdr_kind(&json!({"color_transfer": "smpte2084"})).as_deref(),
            Some("HDR10 / PQ")
        );
        assert_eq!(
            detect_hdr_kind(&json!({"color_transfer": "arib-std-b67"})).as_deref(),
            Some("HLG")
        );
        assert_eq!(
            detect_hdr_kind(&json!({"color_primaries": "bt2020"})).as_deref(),
            Some("BT.2020")
        );
        assert!(detect_hdr_kind(&json!({"color_primaries": "bt709"})).is_none());
    }
    #[test]
    fn photo_video_builds_transition_and_motion_graph() {
        let dir = tempfile::tempdir().unwrap();
        let req = JobRequest {
            job_id: "photo-video".into(),
            action: "video.photo_video".into(),
            inputs: vec!["one.png".into(), "two.png".into(), "music.wav".into()],
            output: Some(
                dir.path()
                    .join("creator.mp4")
                    .to_string_lossy()
                    .into_owned(),
            ),
            options: json!({
                "imageCount": 2,
                "size": "1080x1920",
                "fit": "blur",
                "transition": "dissolve",
                "kenBurns": "pan-right",
                "slideDuration": 2.5,
                "transitionDuration": 0.4
            }),
        };
        let prepared = prepare_photo_video(None, &req).unwrap();
        let args = prepared
            .args
            .iter()
            .map(|value| value.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(args.contains("boxblur=24"));
        assert!(args.contains("zoompan=z=1.08"));
        assert!(args.contains("xfade=transition=dissolve"));
        assert!(args.contains("concat=n=1:v=0:a=1[aout]"));
    }

    #[test]
    fn smart_montage_renders_mixed_draft() {
        let ffmpeg =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/tools/ffmpeg/ffmpeg.exe");
        let ffprobe =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/tools/ffmpeg/ffprobe.exe");
        if !ffmpeg.is_file() || !ffprobe.is_file() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("photo.bmp");
        let video = dir.path().join("video.mp4");
        let music = dir.path().join("music.wav");
        let output = dir.path().join("smart.mp4");
        assert!(
            Command::new(&ffmpeg)
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=s=320x180:d=1",
                    "-frames:v",
                    "1"
                ])
                .arg(&photo)
                .status()
                .unwrap()
                .success()
        );
        assert!(
            Command::new(&ffmpeg)
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=s=320x180:r=30:d=3",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=330:duration=3",
                    "-c:v",
                    "libx264",
                    "-pix_fmt",
                    "yuv420p",
                    "-c:a",
                    "aac",
                    "-shortest"
                ])
                .arg(&video)
                .status()
                .unwrap()
                .success()
        );
        assert!(
            Command::new(&ffmpeg)
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=660:duration=5",
                    "-c:a",
                    "pcm_s16le"
                ])
                .arg(&music)
                .status()
                .unwrap()
                .success()
        );
        let timeline = vec![
            MontageClip {
                id: "p".into(),
                source: photo.to_string_lossy().into_owned(),
                kind: "photo".into(),
                order: 0,
                duration: 2.0,
                source_in: 0.0,
                source_out: 2.0,
                source_duration: 0.0,
                speed: 1.0,
                volume: 0.0,
                audio_fade_in: 0.0,
                audio_fade_out: 0.0,
                fit: None,
                crop_x: 0.5,
                crop_y: 0.5,
                crop_scale: 1.0,
                motion: "pan-right".into(),
                transition: "cut".into(),
                transition_duration: 0.0,
                locked: false,
                score: 0.8,
                thumbnail_path: None,
                suggested_ins: vec![],
                reason: "test".into(),
            },
            MontageClip {
                id: "v".into(),
                source: video.to_string_lossy().into_owned(),
                kind: "video".into(),
                order: 1,
                duration: 5.0 / 3.0,
                source_in: 0.25,
                source_out: 2.75,
                source_duration: 3.0,
                speed: 1.5,
                volume: 0.35,
                audio_fade_in: 0.0,
                audio_fade_out: 0.0,
                fit: None,
                crop_x: 0.5,
                crop_y: 0.5,
                crop_scale: 1.0,
                motion: "auto".into(),
                transition: "crossfade".into(),
                transition_duration: 0.25,
                locked: false,
                score: 0.8,
                thumbnail_path: None,
                suggested_ins: vec![0.5],
                reason: "test".into(),
            },
        ];
        let req = JobRequest {
            job_id: "smart-render".into(),
            action: "video.photo_video".into(),
            inputs: vec![
                photo.to_string_lossy().into_owned(),
                video.to_string_lossy().into_owned(),
                music.to_string_lossy().into_owned(),
            ],
            output: Some(output.to_string_lossy().into_owned()),
            options: json!({
                "timeline": timeline,
                "musicPaths": [music.to_string_lossy().into_owned()],
                "size": "320x180",
                "fit": "fit",
                "quality": "balanced",
                "hardwareEncoder": "cpu",
                "textClips": [{
                    "id": "title",
                    "start": 0.2,
                    "duration": 2.5,
                    "text": "繁體中文 · ENGLISH · 日本語",
                    "x": 0.5,
                    "y": 0.75,
                    "fontFamily": "Microsoft JhengHei",
                    "fontSize": 40,
                    "bold": true,
                    "italic": false,
                    "align": "center",
                    "color": "#FFFFFF",
                    "opacity": 1.0,
                    "outline": 2,
                    "shadow": 2,
                    "background": true,
                    "animation": "fade",
                    "fadeIn": 0.2,
                    "fadeOut": 0.3
                }],
                "musicVolume": 0.6,
                "musicFadeIn": 0.2,
                "musicFadeOut": 0.3,
                "autoDucking": true,
                "ffprobePath": ffprobe.to_string_lossy().into_owned()
            }),
        };
        let prepared = prepare_photo_video(None, &req).unwrap();
        let args = prepared
            .args
            .iter()
            .map(|arg| arg.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(args.contains("subtitles="));
        assert!(args.contains("sidechaincompress"));
        assert!(
            Command::new(&ffmpeg)
                .args(&prepared.args)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .unwrap()
                .success()
        );
        assert!(prepared.output.is_file());
        let info = inspect_media_sync(&ffprobe, &prepared.output).unwrap();
        assert!(info.duration > 3.0);
        assert_eq!(info.video_codec.as_deref(), Some("h264"));
        assert_eq!(info.audio_codec.as_deref(), Some("aac"));
    }
}
