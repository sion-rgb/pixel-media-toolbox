use crate::cache;
use crate::hardware::{self, AnalysisDevice};
use crate::media::inspect_media_sync;
use crate::paths::tool_path;
use crate::subprocess::std_command;
use crate::types::{
    EnergyPoint, MontageAnalysisRequest, MontageAnalysisResult, MontageClip, MusicAnalysis,
};
use image::{DynamicImage, imageops::FilterType};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const ANALYSIS_VERSION: &str = "smart-media-v1";
const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "avif", "tif", "tiff", "bmp", "gif", "heic", "heif", "hif",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Candidate {
    source_in: f64,
    score: f64,
    sharpness: f64,
    exposure: f64,
    motion: f64,
    hash: u64,
    thumbnail_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CachedMedia {
    version: String,
    signature: String,
    kind: String,
    duration: f64,
    candidates: Vec<Candidate>,
}

fn media_kind(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        "photo"
    } else {
        "video"
    }
}

fn signature(path: &Path) -> Result<String, String> {
    cache::file_signature(path, ANALYSIS_VERSION)
}

fn image_metrics(image: &DynamicImage) -> (f64, f64, u64) {
    let gray = image.resize(96, 96, FilterType::Triangle).to_luma8();
    let (width, height) = gray.dimensions();
    let total = (width * height).max(1) as f64;
    let mean = gray.pixels().map(|p| p[0] as f64).sum::<f64>() / total;
    let exposure = (1.0 - ((mean - 127.5).abs() / 127.5)).clamp(0.0, 1.0);
    let mut edges = 0.0;
    if width > 2 && height > 2 {
        for y in 1..height - 1 {
            for x in 1..width - 1 {
                let c = gray.get_pixel(x, y)[0] as f64 * 4.0;
                let neighbours = gray.get_pixel(x - 1, y)[0] as f64
                    + gray.get_pixel(x + 1, y)[0] as f64
                    + gray.get_pixel(x, y - 1)[0] as f64
                    + gray.get_pixel(x, y + 1)[0] as f64;
                edges += (c - neighbours).abs();
            }
        }
    }
    let sharpness = (edges / total / 54.0).clamp(0.0, 1.0);
    let tiny = image.resize_exact(9, 8, FilterType::Triangle).to_luma8();
    let mut hash = 0_u64;
    let mut bit = 0;
    for y in 0..8 {
        for x in 0..8 {
            if tiny.get_pixel(x, y)[0] > tiny.get_pixel(x + 1, y)[0] {
                hash |= 1_u64 << bit;
            }
            bit += 1;
        }
    }
    (sharpness, exposure, hash)
}

fn frame_difference(left: u64, right: u64) -> f64 {
    (left ^ right).count_ones() as f64 / 64.0
}

fn render_samples(
    ffmpeg: &Path,
    source: &Path,
    cache_dir: &Path,
    key: &str,
    kind: &str,
    duration: f64,
    analysis_device: Option<&AnalysisDevice>,
) -> Result<Vec<(PathBuf, f64)>, String> {
    std::fs::create_dir_all(cache_dir)
        .map_err(|error| format!("Unable to create montage cache: {error}"))?;
    if kind == "photo" {
        let output = cache_dir.join(format!("{key}-photo.jpg"));
        if !output.is_file() {
            let status = std_command(ffmpeg)
                .args(["-hide_banner", "-loglevel", "error", "-y", "-i"])
                .arg(source)
                .args([
                    "-frames:v",
                    "1",
                    "-vf",
                    "scale=320:320:force_original_aspect_ratio=decrease",
                    "-q:v",
                    "4",
                ])
                .arg(&output)
                .status()
                .map_err(|error| format!("Unable to analyze {}: {error}", source.display()))?;
            if !status.success() {
                return Err(format!(
                    "Bundled FFmpeg could not decode {}",
                    source.display()
                ));
            }
        }
        return Ok(vec![(output, 0.0)]);
    }

    let count = if duration > 120.0 { 8 } else { 6 };
    let interval = (duration / count as f64).max(0.5);
    let pattern = cache_dir.join(format!("{key}-video-%02d.jpg"));
    let first = cache_dir.join(format!("{key}-video-01.jpg"));
    if !first.is_file() {
        let run = |device: Option<&AnalysisDevice>| -> Result<std::process::ExitStatus, String> {
            let mut command = std_command(ffmpeg);
            command.args(["-hide_banner", "-loglevel", "error", "-y"]);
            if let Some(device) = device {
                command.args(hardware::analysis_input_args(device));
            }
            command
                .arg("-i")
                .arg(source)
                .args([
                    "-vf",
                    &format!("fps=1/{interval},scale=320:320:force_original_aspect_ratio=decrease"),
                    "-frames:v",
                    &count.to_string(),
                    "-q:v",
                    "5",
                ])
                .arg(&pattern)
                .status()
                .map_err(|error| format!("Unable to sample {}: {error}", source.display()))
        };
        let mut status = run(analysis_device)?;
        if !status.success() && analysis_device.is_some() {
            for index in 1..=count {
                let _ = std::fs::remove_file(cache_dir.join(format!("{key}-video-{index:02}.jpg")));
            }
            status = run(None)?;
        }
        if !status.success() {
            return Err(format!(
                "Bundled FFmpeg could not sample {}",
                source.display()
            ));
        }
    }
    Ok((1..=count)
        .filter_map(|index| {
            let path = cache_dir.join(format!("{key}-video-{index:02}.jpg"));
            path.is_file()
                .then_some((path, ((index - 1) as f64 * interval).min(duration.max(0.0))))
        })
        .collect())
}

fn analyze_media(
    ffmpeg: &Path,
    ffprobe: &Path,
    source: &Path,
    cache_dir: &Path,
    analysis_device: Option<&AnalysisDevice>,
) -> Result<(CachedMedia, bool), String> {
    let key = signature(source)?;
    let record_path = cache_dir.join(format!("{key}.json"));
    if let Ok(text) = std::fs::read_to_string(&record_path)
        && let Ok(record) = serde_json::from_str::<CachedMedia>(&text)
        && record.version == ANALYSIS_VERSION
        && record.signature == key
        && record
            .candidates
            .iter()
            .all(|candidate| Path::new(&candidate.thumbnail_path).is_file())
    {
        return Ok((record, true));
    }
    let kind = media_kind(source).to_string();
    let info = inspect_media_sync(ffprobe, source)?;
    let duration = if kind == "photo" { 0.0 } else { info.duration };
    let samples = render_samples(
        ffmpeg,
        source,
        cache_dir,
        &key,
        &kind,
        duration,
        analysis_device,
    )?;
    let mut candidates = Vec::new();
    let mut previous_hash = None;
    for (thumbnail, source_in) in samples {
        let image = image::open(&thumbnail)
            .map_err(|error| format!("Unable to inspect thumbnail: {error}"))?;
        let (sharpness, exposure, hash) = image_metrics(&image);
        let motion = previous_hash
            .map(|previous| frame_difference(previous, hash))
            .unwrap_or(0.22);
        previous_hash = Some(hash);
        let black_penalty = if exposure < 0.12 { 0.35 } else { 1.0 };
        let frozen_penalty = if kind == "video" && motion < 0.025 {
            0.55
        } else {
            1.0
        };
        let score =
            ((sharpness * 0.48 + exposure * 0.32 + motion * 0.20) * black_penalty * frozen_penalty)
                .clamp(0.0, 1.0);
        candidates.push(Candidate {
            source_in,
            score,
            sharpness,
            exposure,
            motion,
            hash,
            thumbnail_path: thumbnail.to_string_lossy().into_owned(),
        });
    }
    candidates.sort_by(|a, b| b.score.total_cmp(&a.score));
    let record = CachedMedia {
        version: ANALYSIS_VERSION.into(),
        signature: key,
        kind,
        duration,
        candidates,
    };
    let _ = std::fs::write(
        &record_path,
        serde_json::to_vec(&record).unwrap_or_default(),
    );
    Ok((record, false))
}

fn analyze_music_track(
    ffmpeg: &Path,
    ffprobe: &Path,
    path: &Path,
    cache_dir: &Path,
) -> Result<MusicAnalysis, String> {
    std::fs::create_dir_all(cache_dir)
        .map_err(|error| format!("Unable to create montage cache: {error}"))?;
    let key = cache::file_signature(path, "smart-music-v2")?;
    let record_path = cache_dir.join(format!("{key}-music.json"));
    if let Ok(bytes) = std::fs::read(&record_path)
        && let Ok(cached) = serde_json::from_slice::<MusicAnalysis>(&bytes)
    {
        return Ok(cached);
    }
    let duration = inspect_media_sync(ffprobe, path)?.duration;
    let output = std_command(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(path)
        .args(["-vn", "-ac", "1", "-ar", "200", "-f", "f32le", "-"])
        .output()
        .map_err(|error| format!("Unable to analyze music: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "Unable to decode music: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let samples: Vec<f32> = output
        .stdout
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect();
    let window = 20;
    let mut energy = Vec::new();
    for (index, chunk) in samples.chunks(window).enumerate() {
        let rms = if chunk.is_empty() {
            0.0
        } else {
            (chunk
                .iter()
                .map(|value| (*value as f64).powi(2))
                .sum::<f64>()
                / chunk.len() as f64)
                .sqrt()
        };
        energy.push(EnergyPoint {
            time: index as f64 * window as f64 / 200.0,
            value: rms,
        });
    }
    let max_energy = energy
        .iter()
        .map(|point| point.value)
        .fold(0.0_f64, f64::max)
        .max(0.000_001);
    for point in &mut energy {
        point.value = (point.value / max_energy).clamp(0.0, 1.0);
    }
    let mut onsets = Vec::new();
    let mean = energy.iter().map(|point| point.value).sum::<f64>() / energy.len().max(1) as f64;
    for index in 2..energy.len().saturating_sub(2) {
        let rise = energy[index].value - energy[index - 2].value;
        if rise > 0.10
            && energy[index].value > mean * 1.05
            && energy[index].value >= energy[index - 1].value
            && energy[index].value >= energy[index + 1].value
            && onsets
                .last()
                .is_none_or(|last: &f64| energy[index].time - *last > 0.22)
        {
            onsets.push(energy[index].time);
        }
    }
    let mut intervals: Vec<f64> = onsets
        .windows(2)
        .map(|pair| pair[1] - pair[0])
        .filter(|value| *value >= 0.25 && *value <= 1.2)
        .collect();
    intervals.sort_by(f64::total_cmp);
    let mut bpm = intervals
        .get(intervals.len() / 2)
        .map(|interval| 60.0 / interval)
        .unwrap_or(120.0);
    while bpm < 70.0 {
        bpm *= 2.0;
    }
    while bpm > 170.0 {
        bpm /= 2.0;
    }
    let beat_interval = 60.0 / bpm.max(1.0);
    let anchor = onsets.first().copied().unwrap_or(0.0);
    let mut beats = Vec::new();
    let mut time = anchor;
    while time <= duration {
        beats.push(time);
        time += beat_interval;
    }
    let strong_beats = beats
        .iter()
        .enumerate()
        .filter_map(|(index, time)| (index % 4 == 0).then_some(*time))
        .collect();
    let analysis = MusicAnalysis {
        duration,
        bpm,
        beats,
        strong_beats,
        energy,
    };
    let _ = std::fs::write(
        record_path,
        serde_json::to_vec(&analysis).unwrap_or_default(),
    );
    Ok(analysis)
}

fn analyze_music(
    ffmpeg: &Path,
    ffprobe: &Path,
    paths: &[String],
    cache_dir: &Path,
) -> Result<MusicAnalysis, String> {
    if paths.is_empty() {
        return Ok(MusicAnalysis {
            duration: 30.0,
            bpm: 120.0,
            beats: (0..60).map(|index| index as f64 * 0.5).collect(),
            strong_beats: (0..15).map(|index| index as f64 * 2.0).collect(),
            energy: (0..300)
                .map(|index| EnergyPoint {
                    time: index as f64 / 10.0,
                    value: 0.5,
                })
                .collect(),
        });
    }
    let mut result = MusicAnalysis {
        duration: 0.0,
        bpm: 120.0,
        beats: Vec::new(),
        strong_beats: Vec::new(),
        energy: Vec::new(),
    };
    let mut bpms = Vec::new();
    for path in paths {
        let track = analyze_music_track(ffmpeg, ffprobe, Path::new(path), cache_dir)?;
        let offset = result.duration;
        bpms.push(track.bpm);
        result
            .beats
            .extend(track.beats.into_iter().map(|time| time + offset));
        result
            .strong_beats
            .extend(track.strong_beats.into_iter().map(|time| time + offset));
        result
            .energy
            .extend(track.energy.into_iter().map(|mut point| {
                point.time += offset;
                point
            }));
        result.duration += track.duration;
    }
    result.bpm = bpms.iter().sum::<f64>() / bpms.len().max(1) as f64;
    Ok(result)
}

fn energy_at(music: &MusicAnalysis, time: f64) -> f64 {
    music
        .energy
        .iter()
        .min_by(|a, b| (a.time - time).abs().total_cmp(&(b.time - time).abs()))
        .map(|point| point.value)
        .unwrap_or(0.5)
}

fn next_beat(music: &MusicAnalysis, start: f64, min: f64, max: f64) -> Option<f64> {
    music
        .beats
        .iter()
        .copied()
        .find(|beat| *beat >= start + min && *beat <= start + max)
}

fn build_timeline(
    media: &[(String, CachedMedia)],
    music: &MusicAnalysis,
    target: f64,
    style: &str,
    locked: &[MontageClip],
) -> Vec<MontageClip> {
    let mut pool = Vec::new();
    let mut photo_hashes: Vec<(u64, f64)> = Vec::new();
    for (source, item) in media {
        let mut suggestions: Vec<f64> = item
            .candidates
            .iter()
            .map(|value| value.source_in)
            .collect();
        suggestions.sort_by(f64::total_cmp);
        for candidate in item
            .candidates
            .iter()
            .take(if item.kind == "video" { 4 } else { 1 })
        {
            if candidate.score < 0.10 {
                continue;
            }
            if item.kind == "photo" {
                if let Some((_, previous_score)) = photo_hashes
                    .iter()
                    .find(|(hash, _)| frame_difference(*hash, candidate.hash) < 0.10)
                    && *previous_score >= candidate.score
                {
                    continue;
                }
                photo_hashes.push((candidate.hash, candidate.score));
            }
            pool.push((
                source.clone(),
                item.clone(),
                candidate.clone(),
                suggestions.clone(),
            ));
        }
    }
    pool.sort_by(|a, b| b.2.score.total_cmp(&a.2.score));
    let base_duration = match style {
        "energetic" => 1.8,
        "cinematic" => 4.2,
        "memories" => 3.5,
        _ => 3.0,
    };
    let estimated_slots = (target / base_duration).ceil().max(1.0) as usize;
    let locked_by_order: HashMap<usize, MontageClip> = locked
        .iter()
        .filter(|clip| clip.locked)
        .map(|clip| (clip.order, clip.clone()))
        .collect();
    let mut used = HashSet::new();
    let mut timeline = Vec::new();
    let mut cursor = 0.0;
    let mut previous_kind = String::new();
    for order in 0..estimated_slots.saturating_mul(2) {
        if cursor >= target - 0.05 {
            break;
        }
        if let Some(mut clip) = locked_by_order.get(&order).cloned() {
            clip.order = timeline.len();
            clip.duration = clip.duration.min(target - cursor).max(0.3);
            cursor += clip.duration;
            previous_kind = clip.kind.clone();
            used.insert((clip.source.clone(), (clip.source_in * 10.0) as i64));
            timeline.push(clip);
            continue;
        }
        let energy = energy_at(music, cursor);
        let desired_kind = if previous_kind == "photo" {
            "video"
        } else {
            "photo"
        };
        let selected = pool
            .iter()
            .find(|(source, item, candidate, _)| {
                item.kind == desired_kind
                    && !used.contains(&(source.clone(), (candidate.source_in * 10.0) as i64))
            })
            .or_else(|| {
                pool.iter().find(|(source, _, candidate, _)| {
                    !used.contains(&(source.clone(), (candidate.source_in * 10.0) as i64))
                })
            });
        let Some((source, item, candidate, suggestions)) = selected else {
            break;
        };
        let rhythm = match style {
            "energetic" => base_duration * (1.05 - energy * 0.28),
            "cinematic" => base_duration * (0.90 + (1.0 - energy) * 0.30),
            "memories" => base_duration * (0.90 + (1.0 - energy) * 0.24),
            _ => base_duration * (1.20 - energy * 0.45),
        }
        .clamp(1.1, 6.0);
        let mut duration = next_beat(music, cursor, rhythm * 0.70, rhythm * 1.35)
            .map(|beat| beat - cursor)
            .unwrap_or(rhythm)
            .min(target - cursor)
            .max(0.3);
        if item.kind == "video" {
            duration = duration.min((item.duration - candidate.source_in).max(0.4));
        }
        let transition = match style {
            "energetic" => "cut",
            "cinematic" => {
                if timeline.len() % 4 == 0 {
                    "dissolve"
                } else {
                    "fade"
                }
            }
            "memories" => "crossfade",
            _ if energy > 0.68 => "cut",
            _ if timeline.len() % 5 == 4 => "dissolve",
            _ => "crossfade",
        }
        .to_string();
        let reason = if item.kind == "video" {
            if candidate.motion > 0.24 {
                "movement + clarity"
            } else {
                "clarity + exposure"
            }
        } else if candidate.sharpness > 0.45 {
            "sharp representative"
        } else {
            "balanced exposure"
        };
        let id = format!(
            "clip-{}-{}",
            timeline.len(),
            &signature(Path::new(source)).unwrap_or_default()[..8]
        );
        timeline.push(MontageClip {
            id,
            source: source.clone(),
            kind: item.kind.clone(),
            order: timeline.len(),
            duration,
            source_in: candidate.source_in,
            source_out: candidate.source_in + duration,
            source_duration: item.duration,
            speed: 1.0,
            volume: 0.0,
            audio_fade_in: 0.0,
            audio_fade_out: 0.0,
            fit: None,
            crop_x: 0.5,
            crop_y: 0.5,
            crop_scale: 1.0,
            motion: "auto".into(),
            transition,
            transition_duration: 0.0,
            locked: false,
            score: candidate.score,
            thumbnail_path: Some(candidate.thumbnail_path.clone()),
            suggested_ins: suggestions.clone(),
            reason: reason.into(),
        });
        used.insert((source.clone(), (candidate.source_in * 10.0) as i64));
        previous_kind = item.kind.clone();
        cursor += duration;
    }
    timeline
}

fn recommended_analysis_concurrency() -> usize {
    let logical = std::thread::available_parallelism()
        .map(|value| value.get())
        .unwrap_or(2);
    let free_gb = std_command("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[math]::Round((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1MB, 2)",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|text| text.trim().parse::<f64>().ok())
        .unwrap_or(4.0);
    let memory_limit = if free_gb < 2.5 {
        1
    } else if free_gb < 5.0 {
        2
    } else {
        4
    };
    (logical / 2).clamp(1, memory_limit)
}

#[tauri::command]
pub async fn analyze_smart_montage(
    app: AppHandle,
    request: MontageAnalysisRequest,
) -> Result<MontageAnalysisResult, String> {
    let ffmpeg = tool_path(&app, &request.ffmpeg_path, "ffmpeg/ffmpeg.exe")?;
    let ffprobe = tool_path(&app, &request.ffprobe_path, "ffmpeg/ffprobe.exe")?;
    let cache_dir = app
        .path()
        .app_cache_dir()
        .map_err(|error| error.to_string())?
        .join("montage");
    tauri::async_runtime::spawn_blocking(move || {
        if request.media.is_empty() {
            return Err("Smart Montage needs photos or videos".into());
        }
        let music = analyze_music(&ffmpeg, &ffprobe, &request.music, &cache_dir)?;
        let target = if request.target_duration <= 0.0 {
            music.duration
        } else if request.music.is_empty() {
            request.target_duration
        } else {
            request.target_duration.min(music.duration)
        }
        .max(1.0);
        let analysis_devices = if request.hardware_acceleration == "auto" {
            hardware::analysis_devices(&ffmpeg)
        } else {
            Vec::new()
        };
        let mut hardware_roles: Vec<String> = analysis_devices
            .iter()
            .map(|device| {
                format!(
                    "{} ({}) · sampled decode / analysis",
                    device.name, device.id
                )
            })
            .collect();
        hardware_roles.push("CPU · beat / sharpness / duplicate / metadata analysis".into());
        let concurrency = recommended_analysis_concurrency()
            .max(analysis_devices.len().saturating_add(1))
            .min(4);
        let mut analyzed = Vec::new();
        let mut rejected = 0;
        let mut cache_hits = 0;
        for (chunk_index, chunk) in request.media.chunks(concurrency).enumerate() {
            let batch = std::thread::scope(|scope| {
                let handles: Vec<_> = chunk
                    .iter()
                    .enumerate()
                    .map(|(local_index, source)| {
                        let source = source.clone();
                        let ffmpeg = &ffmpeg;
                        let ffprobe = &ffprobe;
                        let cache_dir = &cache_dir;
                        let global_index = chunk_index * concurrency + local_index;
                        let device = if analysis_devices.is_empty()
                            || global_index % (analysis_devices.len() + 1) == analysis_devices.len()
                        {
                            None
                        } else {
                            analysis_devices
                                .get(global_index % (analysis_devices.len() + 1))
                                .cloned()
                        };
                        scope.spawn(move || {
                            let result = analyze_media(
                                ffmpeg,
                                ffprobe,
                                Path::new(&source),
                                cache_dir,
                                device.as_ref(),
                            );
                            (source, result)
                        })
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| {
                        handle.join().unwrap_or_else(|_| {
                            (String::new(), Err("Media analysis worker stopped".into()))
                        })
                    })
                    .collect::<Vec<_>>()
            });
            for (source, result) in batch {
                match result {
                    Ok((record, cached)) if !record.candidates.is_empty() => {
                        cache_hits += usize::from(cached);
                        analyzed.push((source, record));
                    }
                    _ => rejected += 1,
                }
            }
        }
        if analyzed.is_empty() {
            return Err("Bundled FFmpeg could not decode the selected media".into());
        }
        let timeline = build_timeline(
            &analyzed,
            &music,
            target,
            &request.style,
            &request.locked_clips,
        );
        let estimated_duration = timeline.iter().map(|clip| clip.duration).sum();
        Ok(MontageAnalysisResult {
            music,
            timeline,
            analyzed_media: analyzed.len(),
            rejected_media: rejected,
            cache_hits,
            target_duration: target,
            estimated_duration,
            concurrency,
            hardware_roles,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn image_metrics_reward_balanced_detail() {
        let mut image = image::GrayImage::new(64, 64);
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            pixel[0] = if (x + y) % 2 == 0 { 72 } else { 184 };
        }
        let (sharpness, exposure, _) = image_metrics(&DynamicImage::ImageLuma8(image));
        assert!(sharpness > 0.2);
        assert!(exposure > 0.8);
    }

    #[test]
    fn locked_clips_keep_their_slot() {
        let locked = MontageClip {
            id: "locked".into(),
            source: "locked.jpg".into(),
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
            motion: "auto".into(),
            transition: "cut".into(),
            transition_duration: 0.0,
            locked: true,
            score: 1.0,
            thumbnail_path: None,
            suggested_ins: vec![],
            reason: "user lock".into(),
        };
        let music = MusicAnalysis {
            duration: 10.0,
            bpm: 120.0,
            beats: (0..20).map(|value| value as f64 * 0.5).collect(),
            strong_beats: vec![0.0, 2.0, 4.0],
            energy: vec![EnergyPoint {
                time: 0.0,
                value: 0.5,
            }],
        };
        let timeline = build_timeline(&[], &music, 2.0, "auto", &[locked]);
        assert_eq!(timeline[0].id, "locked");
        assert!(timeline[0].locked);
    }

    #[test]
    fn real_local_media_produces_cached_draft() {
        let ffmpeg =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/tools/ffmpeg/ffmpeg.exe");
        let ffprobe =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/tools/ffmpeg/ffprobe.exe");
        if !ffmpeg.is_file() || !ffprobe.is_file() {
            return;
        }
        let temp = tempdir().unwrap();
        let photo = temp.path().join("photo.bmp");
        let video = temp.path().join("clip.mp4");
        let music_path = temp.path().join("music.wav");
        assert!(
            std_command(&ffmpeg)
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=s=640x360:d=1",
                    "-frames:v",
                    "1"
                ])
                .arg(&photo)
                .status()
                .unwrap()
                .success()
        );
        assert!(
            std_command(&ffmpeg)
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "testsrc2=s=640x360:r=24:d=4",
                    "-c:v",
                    "libx264",
                    "-pix_fmt",
                    "yuv420p"
                ])
                .arg(&video)
                .status()
                .unwrap()
                .success()
        );
        assert!(
            std_command(&ffmpeg)
                .args([
                    "-hide_banner",
                    "-loglevel",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:duration=6",
                    "-c:a",
                    "pcm_s16le"
                ])
                .arg(&music_path)
                .status()
                .unwrap()
                .success()
        );
        let (photo_record, cached) =
            analyze_media(&ffmpeg, &ffprobe, &photo, temp.path(), None).unwrap();
        assert!(!cached);
        let (_, cached) = analyze_media(&ffmpeg, &ffprobe, &photo, temp.path(), None).unwrap();
        assert!(cached);
        let (video_record, _) =
            analyze_media(&ffmpeg, &ffprobe, &video, temp.path(), None).unwrap();
        let music = analyze_music_track(&ffmpeg, &ffprobe, &music_path, temp.path()).unwrap();
        let cached_music =
            analyze_music_track(&ffmpeg, &ffprobe, &music_path, temp.path()).unwrap();
        assert_eq!(music.beats, cached_music.beats);
        assert!(
            temp.path()
                .read_dir()
                .unwrap()
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().ends_with("-music.json"))
        );
        let timeline = build_timeline(
            &[
                (photo.to_string_lossy().into_owned(), photo_record),
                (video.to_string_lossy().into_owned(), video_record),
            ],
            &music,
            6.0,
            "auto",
            &[],
        );
        assert!(!timeline.is_empty());
        assert!(timeline.iter().any(|clip| clip.kind == "video"));
        assert!(music.bpm >= 70.0 && music.bpm <= 170.0);
    }
}
