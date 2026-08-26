use crate::design;
use crate::document;
use crate::download;
use crate::paths::{ensure_output, managed_tool_path, tool_path};
use crate::pdf_tools;
use crate::subtitles;
use crate::types::{AudioStream, JobRequest, JobResult, MediaInfo, ProgressPayload, ToolStatus};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Instant;
use tauri::{AppHandle, Emitter};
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
    Ok(MediaInfo {
        path: path.to_string_lossy().into_owned(),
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
        container: format
            .get("format_name")
            .and_then(Value::as_str)
            .map(str::to_string),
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

fn hardware_encoders(ffmpeg: &Path) -> Vec<String> {
    let output = std::process::Command::new(ffmpeg)
        .args(["-hide_banner", "-encoders"])
        .output();
    let text = output
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    [
        ("h264_nvenc", "NVIDIA NVENC"),
        ("h264_qsv", "Intel Quick Sync"),
        ("h264_amf", "AMD AMF"),
    ]
    .iter()
    .filter(|(needle, _)| text.contains(needle))
    .map(|(_, name)| name.to_string())
    .collect()
}

#[tauri::command]
pub async fn detect_tools(app: AppHandle) -> Result<ToolStatus, String> {
    let ffmpeg = tool_path(&app, "", "ffmpeg/ffmpeg.exe")?;
    let ffprobe = tool_path(&app, "", "ffmpeg/ffprobe.exe")?;
    let exif = tool_path(&app, "", "exiftool/exiftool.exe")?;
    let yt_dlp = managed_tool_path(&app, "", "yt-dlp.exe", "downloader/yt-dlp.exe")?;
    let deno = tool_path(&app, "", "downloader/deno.exe")?;
    let qpdf = tool_path(&app, "", "pdf/qpdf/qpdf.exe")?;
    let pdfium = tool_path(&app, "", "pdf/pdfium/pdfium.dll")?;
    tauri::async_runtime::spawn_blocking(move || ToolStatus {
        ffmpeg: version_line(&ffmpeg, "-version"),
        ffprobe: version_line(&ffprobe, "-version"),
        exiftool: version_line(&exif, "-ver"),
        yt_dlp: version_line(&yt_dlp, "--version"),
        deno: version_line(&deno, "--version"),
        qpdf: version_line(&qpdf, "--version"),
        pdfium: pdfium
            .is_file()
            .then(|| "PDFium chromium/7881 (dynamic library)".into()),
        hardware_encoders: hardware_encoders(&ffmpeg),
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

fn video_codec(format: &str) -> (&'static str, &'static str) {
    match format {
        "webm" => ("libvpx-vp9", "libopus"),
        _ => ("libx264", "aac"),
    }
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

struct PreparedJob {
    args: Vec<OsString>,
    output: PathBuf,
    duration: f64,
    hardware_encoder: Option<String>,
    cleanup: Option<PathBuf>,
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

fn prepare_photo_video(req: &JobRequest) -> Result<PreparedJob, String> {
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
    push(
        &mut args,
        &[
            "-c:v",
            "libx264",
            "-crf",
            quality_crf(opt_str(req, "quality", "balanced")),
            "-preset",
            "medium",
            "-pix_fmt",
            "yuv420p",
            "-r",
            "30",
        ],
    );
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
        hardware_encoder: None,
        cleanup: None,
    })
}

fn prepare_ffmpeg(app: &AppHandle, req: &JobRequest) -> Result<PreparedJob, String> {
    if req.action == "video.photo_video" {
        return prepare_photo_video(req);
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
    let duration = if req.action == "video.merge" {
        infos.iter().map(|i| i.duration).sum()
    } else {
        infos.first().map(|i| i.duration).unwrap_or(0.0)
    };
    let mut args: Vec<OsString> = Vec::new();
    push(&mut args, &["-hide_banner", "-y"]);
    let mut cleanup = None;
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
            push(
                &mut args,
                &[
                    "-vf",
                    &format!(
                        "scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2"
                    ),
                    "-c:v",
                    "libx264",
                    "-crf",
                    "23",
                    "-c:a",
                    "aac",
                ],
            );
        }
        cleanup = Some(concat);
    } else {
        if req.action == "video.extract_frames" && opt_str(req, "frameMode", "one") == "one" {
            push(&mut args, &["-ss", opt_str(req, "timestamp", "0")]);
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
    let mut hardware_encoder = None;
    match action {
        "video.convert" | "video.compress" => {
            let format = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("mp4")
                .to_ascii_lowercase();
            let (mut vcodec, mut acodec) = video_codec(&format);
            match opt_str(req, "codec", "auto") {
                "h264" => vcodec = "libx264",
                "hevc" => vcodec = "libx265",
                "vp9" => {
                    vcodec = "libvpx-vp9";
                    acodec = "libopus";
                }
                _ => {}
            }
            let requested_hw = opt_str(req, "hardwareEncoder", "auto");
            if vcodec == "libx264" && requested_hw != "cpu" {
                let ffmpeg = tool_path(app, opt_str(req, "ffmpegPath", ""), "ffmpeg/ffmpeg.exe")?;
                let available = hardware_encoders(&ffmpeg);
                let selected = if requested_hw == "auto" {
                    if available.iter().any(|s| s.contains("NVIDIA")) {
                        Some("h264_nvenc")
                    } else if available.iter().any(|s| s.contains("Intel")) {
                        Some("h264_qsv")
                    } else if available.iter().any(|s| s.contains("AMD")) {
                        Some("h264_amf")
                    } else {
                        None
                    }
                } else {
                    Some(requested_hw)
                };
                if let Some(selected) = selected {
                    hardware_encoder = Some(selected.to_string());
                    vcodec = selected;
                }
            }
            let crf = req
                .options
                .get("crf")
                .and_then(Value::as_u64)
                .map(|v| v.to_string())
                .unwrap_or_else(|| quality_crf(opt_str(req, "quality", "balanced")).to_string());
            push(
                &mut args,
                &["-map", "0:v:0", "-map", "0:a?", "-c:v", vcodec],
            );
            if vcodec == "h264_nvenc" {
                push(&mut args, &["-cq", &crf, "-preset", "p5"]);
            } else if vcodec == "h264_qsv" || vcodec == "h264_amf" {
                push(&mut args, &["-global_quality", &crf]);
            } else {
                push(&mut args, &["-crf", &crf, "-preset", "medium"]);
            }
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
            if let Some(resolution) = req
                .options
                .get("advancedResolution")
                .and_then(Value::as_str)
                .filter(|v| *v != "keep")
            {
                let height = resolution.trim_end_matches('p');
                push(&mut args, &["-vf", &format!("scale=-2:{height}")]);
            }
            if format == "mp4" {
                push(&mut args, &["-movflags", "+faststart"]);
            }
        }
        "video.resize" => {
            push(
                &mut args,
                &[
                    "-vf",
                    &build_resize_filter(req),
                    "-c:v",
                    "libx264",
                    "-crf",
                    quality_crf(opt_str(req, "quality", "balanced")),
                    "-c:a",
                    "aac",
                    "-movflags",
                    "+faststart",
                ],
            );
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
                push(&mut args, &["-c:v", "libx264", "-crf", "22"]);
                if operation != "remove-audio" {
                    push(&mut args, &["-c:a", "aac", "-b:a", "160k"]);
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
                "aac" => "aac",
                "m4a" => "aac",
                "ogg" => "libvorbis",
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
        let mut prepared = prepare_ffmpeg(&app, &request)?;
        let first_attempt = run_ffmpeg(&app, &request, &prepared, token.clone()).await;
        let details = if first_attempt.is_err()
            && prepared.hardware_encoder.is_some()
            && !token.load(Ordering::SeqCst)
        {
            let hardware = prepared.hardware_encoder.clone().unwrap();
            let _ = std::fs::remove_file(&prepared.output);
            let mut fallback_request = request.clone();
            if let Some(object) = fallback_request.options.as_object_mut() {
                object.insert("hardwareEncoder".into(), Value::String("cpu".into()));
            }
            prepared = prepare_ffmpeg(&app, &fallback_request)?;
            run_ffmpeg(&app, &request, &prepared, token.clone())
                .await
                .map(|_| {
                    format!(
                        "Hardware encoder {hardware} failed; completed safely with CPU encoding"
                    )
                })?
        } else {
            first_attempt.map(|_| {
                prepared
                    .hardware_encoder
                    .clone()
                    .map(|e| format!("Completed with {e}"))
                    .unwrap_or_else(|| "Completed with FFmpeg".into())
            })?
        };
        if let Some(cleanup) = &prepared.cleanup {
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
    state.finish(&request.job_id);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let prepared = prepare_photo_video(&req).unwrap();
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
}
