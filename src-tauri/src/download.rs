use crate::paths::{ensure_output, managed_tool_path, tool_path};
use crate::types::{
    DownloadEntry, DownloadFormat, DownloadInfo, DownloaderUpdateStatus, JobRequest, JobResult,
    ProgressPayload,
};
use crate::web_tools::validate_public_url;
use reqwest::Client;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;
use url::Url;

const RELEASE_API: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const MAX_RELEASE_BYTES: u64 = 50 * 1024 * 1024;

fn downloader_path(app: &AppHandle, custom: &str) -> Result<PathBuf, String> {
    managed_tool_path(app, custom, "yt-dlp.exe", "downloader/yt-dlp.exe")
}

fn deno_path(app: &AppHandle) -> Result<PathBuf, String> {
    tool_path(app, "", "downloader/deno.exe")
}

fn hide_window(command: &mut Command) {
    #[cfg(windows)]
    command.creation_flags(0x08000000);
}

fn common_args(deno: &Path) -> Vec<String> {
    vec![
        "--ignore-config".into(),
        "--no-warnings".into(),
        "--use-extractors".into(),
        "default,-generic".into(),
        "--js-runtimes".into(),
        format!("deno:{}", deno.to_string_lossy()),
    ]
}

fn normalize_error(stderr: &str) -> String {
    let lower = stderr.to_ascii_lowercase();
    let kind = if lower.contains("drm") || lower.contains("digital rights") {
        "DRM PROTECTED"
    } else if lower.contains("login required")
        || lower.contains("sign in")
        || lower.contains("cookies")
        || lower.contains("authentication")
    {
        "LOGIN REQUIRED"
    } else if lower.contains("private video") || lower.contains("private content") {
        "PRIVATE CONTENT"
    } else if lower.contains("video unavailable")
        || lower.contains("not available")
        || lower.contains("removed")
    {
        "VIDEO UNAVAILABLE"
    } else if lower.contains("unsupported url") || lower.contains("no suitable extractor") {
        "UNSUPPORTED LINK"
    } else if lower.contains("unable to download")
        || lower.contains("network")
        || lower.contains("timed out")
        || lower.contains("connection")
    {
        "NETWORK ERROR"
    } else if lower.contains("update") && (lower.contains("yt-dlp") || lower.contains("extractor"))
    {
        "EXTRACTOR OUTDATED"
    } else {
        "TEMPORARILY UNSUPPORTED"
    };
    let detail = stderr
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("The source did not provide a usable response.")
        .trim();
    format!("{kind}: {detail}")
}

fn value_string(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn optional_string(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|v| !v.trim().is_empty())
        .map(str::to_string)
}

fn format_label(value: &Value) -> String {
    let id = value_string(value, "format_id");
    let ext = value_string(value, "ext").to_ascii_uppercase();
    let height = value
        .get("height")
        .and_then(Value::as_u64)
        .map(|h| format!("{h}p"));
    let note = optional_string(value, "format_note");
    let codecs = [
        optional_string(value, "vcodec"),
        optional_string(value, "acodec"),
    ]
    .into_iter()
    .flatten()
    .filter(|v| v != "none")
    .collect::<Vec<_>>()
    .join(" + ");
    [
        Some(id),
        height,
        note,
        (!ext.is_empty()).then_some(ext),
        (!codecs.is_empty()).then_some(codecs),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

fn parse_download_info(root: Value, source_url: &str) -> DownloadInfo {
    let entries = root
        .get("entries")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .enumerate()
                .filter_map(|(offset, item)| {
                    if item.is_null() {
                        return None;
                    }
                    Some(DownloadEntry {
                        index: offset + 1,
                        id: value_string(item, "id"),
                        title: optional_string(item, "title")
                            .unwrap_or_else(|| format!("Playlist item {}", offset + 1)),
                        webpage_url: optional_string(item, "webpage_url")
                            .or_else(|| optional_string(item, "url"))
                            .unwrap_or_else(|| source_url.to_string()),
                        duration: item.get("duration").and_then(Value::as_f64),
                        thumbnail: optional_string(item, "thumbnail"),
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let formats = root
        .get("formats")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let id = optional_string(item, "format_id")?;
                    Some(DownloadFormat {
                        format_id: id,
                        label: format_label(item),
                        extension: value_string(item, "ext"),
                        video_codec: optional_string(item, "vcodec").filter(|v| v != "none"),
                        audio_codec: optional_string(item, "acodec").filter(|v| v != "none"),
                        height: item.get("height").and_then(Value::as_u64),
                        bitrate: item.get("tbr").and_then(Value::as_f64),
                        file_size: item
                            .get("filesize")
                            .or_else(|| item.get("filesize_approx"))
                            .and_then(Value::as_u64),
                    })
                })
                .take(250)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let mut subtitle_languages = root
        .get("subtitles")
        .and_then(Value::as_object)
        .map(|map| map.keys().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    subtitle_languages.sort();
    let is_playlist = root
        .get("_type")
        .and_then(Value::as_str)
        .is_some_and(|v| v == "playlist" || v == "multi_video")
        || !entries.is_empty();
    DownloadInfo {
        id: value_string(&root, "id"),
        title: optional_string(&root, "title").unwrap_or_else(|| "Untitled media".into()),
        platform: optional_string(&root, "extractor_key")
            .or_else(|| optional_string(&root, "extractor"))
            .unwrap_or_else(|| "Supported website".into()),
        uploader: optional_string(&root, "uploader").or_else(|| optional_string(&root, "channel")),
        duration: root.get("duration").and_then(Value::as_f64),
        thumbnail: optional_string(&root, "thumbnail"),
        webpage_url: optional_string(&root, "webpage_url")
            .unwrap_or_else(|| source_url.to_string()),
        is_playlist,
        entries,
        formats,
        subtitle_languages,
    }
}

#[tauri::command]
pub async fn analyze_download(
    app: AppHandle,
    url: String,
    yt_dlp_path: Option<String>,
) -> Result<DownloadInfo, String> {
    let parsed = Url::parse(url.trim())
        .map_err(|_| "UNSUPPORTED LINK: Enter a complete http:// or https:// URL.".to_string())?;
    validate_public_url(&parsed)
        .await
        .map_err(|e| format!("UNSUPPORTED LINK: {e}"))?;
    let executable = downloader_path(&app, yt_dlp_path.as_deref().unwrap_or(""))?;
    let deno = deno_path(&app)?;
    let mut args = common_args(&deno);
    args.extend([
        "--dump-single-json".into(),
        "--skip-download".into(),
        "--flat-playlist".into(),
        "--playlist-end".into(),
        "200".into(),
        parsed.to_string(),
    ]);
    let mut command = Command::new(executable);
    command.args(&args).stdin(Stdio::null()).kill_on_drop(true);
    hide_window(&mut command);
    let output = tokio::time::timeout(Duration::from_secs(90), command.output())
        .await
        .map_err(|_| "NETWORK ERROR: Analysis timed out after 90 seconds.".to_string())?
        .map_err(|e| format!("Unable to start yt-dlp: {e}"))?;
    if output.stdout.len() > 25 * 1024 * 1024 {
        return Err(
            "TEMPORARILY UNSUPPORTED: Metadata response exceeded the 25 MB safety limit.".into(),
        );
    }
    if !output.status.success() {
        return Err(normalize_error(&String::from_utf8_lossy(&output.stderr)));
    }
    let root: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("TEMPORARILY UNSUPPORTED: Invalid extractor metadata ({e})."))?;
    Ok(parse_download_info(root, parsed.as_str()))
}

fn option<'a>(req: &'a JobRequest, key: &str, fallback: &'a str) -> &'a str {
    req.options
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or(fallback)
}

fn safe_format_id(value: &str) -> Option<&str> {
    (!value.is_empty()
        && value.len() <= 80
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.')))
    .then_some(value)
}

fn format_selector(req: &JobRequest) -> String {
    if let Some(selected) = safe_format_id(option(req, "formatId", "")) {
        return selected.to_string();
    }
    let quality = option(req, "quality", "best");
    let cap = match quality {
        "1080" => Some(1080),
        "720" => Some(720),
        "480" => Some(480),
        _ => None,
    };
    match cap {
        Some(height) => format!(
            "bestvideo[height<={height}][vcodec^=avc1]+bestaudio[acodec^=mp4a]/bestvideo[height<={height}]+bestaudio/best[height<={height}]/best"
        ),
        None => "bestvideo[vcodec^=avc1]+bestaudio[acodec^=mp4a]/bestvideo+bestaudio/best".into(),
    }
}

fn parse_number(value: &str) -> Option<f64> {
    let value = value.trim();
    if value.is_empty() || value.eq_ignore_ascii_case("NA") || value.eq_ignore_ascii_case("none") {
        None
    } else {
        value.parse().ok()
    }
}

fn progress_from_line(line: &str) -> Option<(Option<u64>, Option<u64>, Option<f64>, Option<u64>)> {
    let payload = line.strip_prefix("PMT_PROGRESS:")?;
    let mut values = payload.split('|');
    Some((
        values
            .next()
            .and_then(parse_number)
            .map(|n| n.max(0.0) as u64),
        values
            .next()
            .and_then(parse_number)
            .map(|n| n.max(0.0) as u64),
        values.next().and_then(parse_number),
        values
            .next()
            .and_then(parse_number)
            .map(|n| n.max(0.0) as u64),
    ))
}

fn remove_partial(output: &Path) {
    let _ = std::fs::remove_file(output);
    if let Some(name) = output.file_name().and_then(|v| v.to_str()) {
        let _ = std::fs::remove_file(output.with_file_name(format!("{name}.part")));
        let _ = std::fs::remove_file(output.with_file_name(format!("{name}.ytdl")));
    }
}

pub async fn process_download(
    app: &AppHandle,
    req: &JobRequest,
    token: Arc<AtomicBool>,
) -> Result<JobResult, String> {
    let started = Instant::now();
    let source = req
        .inputs
        .first()
        .ok_or("UNSUPPORTED LINK: No source URL was provided.")?;
    let parsed = Url::parse(source.trim())
        .map_err(|_| "UNSUPPORTED LINK: Enter a complete public URL.".to_string())?;
    validate_public_url(&parsed)
        .await
        .map_err(|e| format!("UNSUPPORTED LINK: {e}"))?;
    let output = ensure_output(Path::new(
        req.output.as_ref().ok_or("No output path was provided")?,
    ))?;
    let yt_dlp = downloader_path(app, option(req, "ytDlpPath", ""))?;
    let deno = deno_path(app)?;
    let ffmpeg = tool_path(app, option(req, "ffmpegPath", ""), "ffmpeg/ffmpeg.exe")?;
    let mode = option(req, "mode", "video");
    let format = option(req, "format", if mode == "audio" { "mp3" } else { "mp4" });
    let mut args = common_args(&deno);
    args.extend([
        "--newline".into(), "--progress".into(), "--no-color".into(), "--no-geo-bypass".into(),
        "--progress-template".into(), "download:PMT_PROGRESS:%(progress.downloaded_bytes)s|%(progress.total_bytes,progress.total_bytes_estimate)s|%(progress.speed)s|%(progress.eta)s".into(),
        "--print".into(), "after_move:PMT_OUTPUT:%(filepath)s".into(),
        "--ffmpeg-location".into(), ffmpeg.to_string_lossy().into_owned(),
        "--output".into(), output.to_string_lossy().into_owned(),
    ]);
    if let Some(index) = req
        .options
        .get("playlistItem")
        .and_then(Value::as_u64)
        .filter(|n| *n > 0 && *n <= 10_000)
    {
        args.extend(["--playlist-items".into(), index.to_string()]);
    } else {
        args.push("--no-playlist".into());
    }
    if mode == "audio" {
        let audio_format = match format {
            "m4a" | "wav" | "flac" => format,
            _ => "mp3",
        };
        args.extend([
            "--format".into(),
            "bestaudio/best".into(),
            "--extract-audio".into(),
            "--audio-format".into(),
            audio_format.into(),
            "--audio-quality".into(),
            "0".into(),
        ]);
    } else {
        let container = if format == "webm" { "webm" } else { "mp4" };
        args.extend([
            "--format".into(),
            format_selector(req),
            "--merge-output-format".into(),
            container.into(),
        ]);
        if container == "mp4"
            && req
                .options
                .get("forceCompatibleMp4")
                .and_then(Value::as_bool)
                .unwrap_or(true)
        {
            args.extend(["--recode-video".into(), "mp4".into()]);
        }
    }
    if req
        .options
        .get("embedMetadata")
        .and_then(Value::as_bool)
        .unwrap_or(true)
    {
        args.push("--embed-metadata".into());
    }
    if req
        .options
        .get("saveThumbnail")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        args.extend([
            "--write-thumbnail".into(),
            "--convert-thumbnails".into(),
            "jpg".into(),
        ]);
    }
    if let Some(languages) = req
        .options
        .get("subtitleLanguages")
        .and_then(Value::as_array)
    {
        let safe = languages
            .iter()
            .filter_map(Value::as_str)
            .filter(|v| {
                !v.is_empty()
                    && v.len() < 24
                    && v.chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            })
            .collect::<Vec<_>>();
        if !safe.is_empty() {
            args.extend(["--write-subs".into(), "--sub-langs".into(), safe.join(",")]);
        }
    }
    args.push(parsed.to_string());

    let mut command = Command::new(yt_dlp);
    command
        .args(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null())
        .kill_on_drop(true);
    hide_window(&mut command);
    let mut child = command
        .spawn()
        .map_err(|e| format!("Unable to start yt-dlp: {e}"))?;
    let stdout = child
        .stdout
        .take()
        .ok_or("Unable to read yt-dlp progress")?;
    let stderr = child
        .stderr
        .take()
        .ok_or("Unable to read yt-dlp diagnostics")?;
    let stderr_task = tokio::spawn(async move {
        let mut data = Vec::new();
        let stream = stderr;
        let _ = stream.take(2_000_000).read_to_end(&mut data).await;
        String::from_utf8_lossy(&data).into_owned()
    });
    let mut lines = BufReader::new(stdout).lines();
    let mut final_output = output.clone();
    let mut last_progress = 0.0;
    while let Some(line) = lines.next_line().await.map_err(|e| e.to_string())? {
        if token.load(Ordering::SeqCst) {
            let _ = child.kill().await;
            let _ = child.wait().await;
            remove_partial(&output);
            return Err("Job cancelled".into());
        }
        if let Some(path) = line
            .strip_prefix("PMT_OUTPUT:")
            .filter(|value| !value.trim().is_empty())
        {
            final_output = PathBuf::from(path.trim());
        }
        if let Some((downloaded, total, speed, eta)) = progress_from_line(&line) {
            let percent = match (downloaded, total.filter(|v| *v > 0)) {
                (Some(done), Some(all)) => {
                    (done as f64 / all as f64 * 100.0).clamp(last_progress, 99.5)
                }
                _ => last_progress,
            };
            last_progress = percent;
            let _ = app.emit(
                "job-progress",
                ProgressPayload {
                    job_id: req.job_id.clone(),
                    percent,
                    processed_seconds: started.elapsed().as_secs_f64(),
                    eta_seconds: eta,
                    filename: output
                        .file_name()
                        .and_then(|v| v.to_str())
                        .unwrap_or("download")
                        .to_string(),
                    phase: "downloading".into(),
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                    speed_bytes: speed,
                    indeterminate: total.is_none(),
                },
            );
        }
    }
    let status = child
        .wait()
        .await
        .map_err(|e| format!("Unable to wait for yt-dlp: {e}"))?;
    let diagnostics = stderr_task.await.unwrap_or_default();
    if token.load(Ordering::SeqCst) {
        remove_partial(&output);
        return Err("Job cancelled".into());
    }
    if !status.success() {
        remove_partial(&output);
        return Err(normalize_error(&diagnostics));
    }
    if !final_output.is_file() && output.is_file() {
        final_output = output;
    }
    if !final_output.is_file() {
        return Err(
            "TEMPORARILY UNSUPPORTED: yt-dlp completed but no output file was found.".into(),
        );
    }
    let result_bytes = std::fs::metadata(&final_output)
        .map(|m| m.len())
        .unwrap_or(0);
    let _ = app.emit(
        "job-progress",
        ProgressPayload {
            job_id: req.job_id.clone(),
            percent: 100.0,
            processed_seconds: started.elapsed().as_secs_f64(),
            eta_seconds: Some(0),
            filename: final_output
                .file_name()
                .and_then(|v| v.to_str())
                .unwrap_or("download")
                .to_string(),
            phase: "done".into(),
            downloaded_bytes: Some(result_bytes),
            total_bytes: Some(result_bytes),
            speed_bytes: None,
            indeterminate: false,
        },
    );
    Ok(JobResult { job_id: req.job_id.clone(), output: final_output.to_string_lossy().into_owned(), original_bytes: 0, result_bytes, duration_ms: started.elapsed().as_millis(), details: "Downloaded with the verified yt-dlp engine; source restrictions and site terms remain in effect.".into() })
}

fn api_client() -> Result<Client, String> {
    Client::builder()
        .user_agent("Pixel-Media-Toolbox/1.1 yt-dlp updater")
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|e| e.to_string())
}

async fn release_metadata() -> Result<(String, String, String), String> {
    let response = api_client()?
        .get(RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Unable to check yt-dlp releases: {e}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "GitHub release API returned HTTP {}",
            response.status()
        ));
    }
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    if bytes.len() > 2_000_000 {
        return Err("GitHub release metadata exceeded the safety limit".into());
    }
    let root: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let latest = root
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or("GitHub release has no tag name")?
        .to_string();
    let asset = root
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|assets| {
            assets
                .iter()
                .find(|a| a.get("name").and_then(Value::as_str) == Some("yt-dlp.exe"))
        })
        .ok_or("Official release has no yt-dlp.exe asset")?;
    let url = asset
        .get("browser_download_url")
        .and_then(Value::as_str)
        .ok_or("Official release asset has no URL")?
        .to_string();
    let digest = asset
        .get("digest")
        .and_then(Value::as_str)
        .and_then(|v| v.strip_prefix("sha256:"))
        .ok_or("Official release asset has no SHA-256 digest")?
        .to_ascii_lowercase();
    Ok((latest, url, digest))
}

fn binary_version(path: &Path) -> String {
    std::process::Command::new(path)
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|v| v.trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

#[tauri::command]
pub async fn check_downloader_update(
    app: AppHandle,
    yt_dlp_path: Option<String>,
) -> Result<DownloaderUpdateStatus, String> {
    let custom = yt_dlp_path.as_deref().unwrap_or("");
    let path = downloader_path(&app, custom)?;
    let current = tauri::async_runtime::spawn_blocking(move || binary_version(&path))
        .await
        .map_err(|e| e.to_string())?;
    let (latest, _, _) = release_metadata().await?;
    Ok(DownloaderUpdateStatus {
        current_version: current.clone(),
        latest_version: latest.clone(),
        update_available: current != latest,
        managed_binary: custom.trim().is_empty(),
        verified: true,
        message: if current == latest {
            "yt-dlp is current and its release digest is available.".into()
        } else {
            format!("Official yt-dlp {latest} is available.")
        },
    })
}

#[tauri::command]
pub async fn update_downloader(app: AppHandle) -> Result<DownloaderUpdateStatus, String> {
    let (latest, url, expected) = release_metadata().await?;
    let parsed = Url::parse(&url).map_err(|e| e.to_string())?;
    if parsed.scheme() != "https" || parsed.host_str() != Some("github.com") {
        return Err("Updater refused a non-official download host".into());
    }
    let response = api_client()?
        .get(parsed)
        .send()
        .await
        .map_err(|e| format!("Unable to download official yt-dlp release: {e}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "Official download returned HTTP {}",
            response.status()
        ));
    }
    if response
        .content_length()
        .is_some_and(|n| n > MAX_RELEASE_BYTES)
    {
        return Err("yt-dlp release exceeds the 50 MB safety limit".into());
    }
    let bytes = response.bytes().await.map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_RELEASE_BYTES {
        return Err("yt-dlp release exceeds the 50 MB safety limit".into());
    }
    let actual = hex::encode(Sha256::digest(&bytes));
    if actual != expected {
        return Err(format!(
            "SHA-256 verification failed (expected {expected}, received {actual})"
        ));
    }
    let folder = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("managed-tools");
    tokio::fs::create_dir_all(&folder)
        .await
        .map_err(|e| e.to_string())?;
    let target = folder.join("yt-dlp.exe");
    let temporary = folder.join("yt-dlp.exe.download");
    let backup = folder.join("yt-dlp.exe.previous");
    tokio::fs::write(&temporary, &bytes)
        .await
        .map_err(|e| e.to_string())?;
    let _ = tokio::fs::remove_file(&backup).await;
    if target.exists() {
        tokio::fs::rename(&target, &backup)
            .await
            .map_err(|e| format!("Unable to stage current yt-dlp: {e}"))?;
    }
    if let Err(error) = tokio::fs::rename(&temporary, &target).await {
        if backup.exists() {
            let _ = tokio::fs::rename(&backup, &target).await;
        }
        return Err(format!("Unable to install verified yt-dlp: {error}"));
    }
    let _ = tokio::fs::remove_file(&backup).await;
    Ok(DownloaderUpdateStatus {
        current_version: latest.clone(),
        latest_version: latest,
        update_available: false,
        managed_binary: true,
        verified: true,
        message: format!("Installed official yt-dlp and verified SHA-256 {actual}."),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_indeterminate_and_determinate_progress() {
        assert_eq!(
            progress_from_line("PMT_PROGRESS:100|200|50|2"),
            Some((Some(100), Some(200), Some(50.0), Some(2)))
        );
        assert_eq!(
            progress_from_line("PMT_PROGRESS:100|NA|NA|NA"),
            Some((Some(100), None, None, None))
        );
    }

    #[test]
    fn custom_format_ids_are_data_not_expressions() {
        assert_eq!(safe_format_id("137"), Some("137"));
        assert_eq!(safe_format_id("bestvideo+bestaudio"), None);
        assert_eq!(safe_format_id("137;calc"), None);
    }

    #[test]
    fn errors_are_normalized() {
        assert!(normalize_error("ERROR: Unsupported URL").starts_with("UNSUPPORTED LINK"));
        assert!(normalize_error("This video is DRM protected").starts_with("DRM PROTECTED"));
    }
}
