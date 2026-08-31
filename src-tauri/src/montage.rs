use crate::cache;
use crate::hardware::{self, AnalysisDevice};
use crate::media::inspect_media_sync;
use crate::paths::tool_path;
use crate::subprocess::std_command;
use crate::types::{
    EnergyPoint, MontageAnalysisRequest, MontageAnalysisResult, MontageClip, MusicAnalysis,
    TimeRange,
};
use image::{DynamicImage, imageops::FilterType};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Manager};

const ANALYSIS_VERSION: &str = "smart-media-v2";
const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "avif", "tif", "tiff", "bmp", "gif", "heic", "heif", "hif",
];
static ANALYSIS_FLIGHTS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

struct AnalysisFlightGuard(String);
impl Drop for AnalysisFlightGuard {
    fn drop(&mut self) {
        if let Ok(mut flights) = ANALYSIS_FLIGHTS.get_or_init(Default::default).lock() {
            flights.remove(&self.0);
        }
    }
}

fn acquire_analysis_flight(
    key: &str,
    record_path: &Path,
) -> Result<Option<AnalysisFlightGuard>, String> {
    for _ in 0..600 {
        let mut flights = ANALYSIS_FLIGHTS
            .get_or_init(Default::default)
            .lock()
            .map_err(|_| "Analysis scheduler is unavailable")?;
        if !flights.contains(key) {
            flights.insert(key.to_string());
            return Ok(Some(AnalysisFlightGuard(key.to_string())));
        }
        drop(flights);
        if record_path.is_file() {
            return Ok(None);
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Err("Timed out waiting for duplicate media analysis".into())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Candidate {
    source_in: f64,
    start: f64,
    end: f64,
    score: f64,
    sharpness: f64,
    exposure: f64,
    motion: f64,
    scene_strength: f64,
    uniqueness: f64,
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

fn adaptive_sample_plan(duration: f64) -> (usize, f64) {
    let base: f64 = if duration <= 30.0 {
        0.5
    } else if duration <= 180.0 {
        1.0
    } else if duration <= 600.0 {
        2.0
    } else {
        4.0
    };
    let interval = base.max(duration / 120.0).max(0.5);
    (
        ((duration / interval).ceil() as usize).clamp(1, 119),
        interval,
    )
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

    let (count, interval) = adaptive_sample_plan(duration);
    let pattern = cache_dir.join(format!("{key}-video-%03d.jpg"));
    let first = cache_dir.join(format!("{key}-video-001.jpg"));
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
                let _ = std::fs::remove_file(cache_dir.join(format!("{key}-video-{index:03}.jpg")));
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
    let mut rendered: Vec<(PathBuf, f64)> = (1..=count)
        .filter_map(|index| {
            let path = cache_dir.join(format!("{key}-video-{index:03}.jpg"));
            path.is_file()
                .then_some((path, ((index - 1) as f64 * interval).min(duration.max(0.0))))
        })
        .collect();
    let ending_time = (duration - 0.08).max(0.0);
    if rendered
        .last()
        .is_none_or(|(_, time)| ending_time - *time > interval * 0.4)
    {
        let ending = cache_dir.join(format!("{key}-video-end.jpg"));
        if render_refined_frame(ffmpeg, source, &ending, ending_time).is_ok() {
            rendered.push((ending, ending_time));
        }
    }
    Ok(rendered)
}

fn render_refined_frame(
    ffmpeg: &Path,
    source: &Path,
    output: &Path,
    time: f64,
) -> Result<(), String> {
    if output.is_file() {
        return Ok(());
    }
    let status = std_command(ffmpeg)
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-ss",
            &format!("{time:.3}"),
            "-i",
        ])
        .arg(source)
        .args([
            "-frames:v",
            "1",
            "-vf",
            "scale=320:320:force_original_aspect_ratio=decrease",
            "-q:v",
            "4",
        ])
        .arg(output)
        .status()
        .map_err(|error| format!("Unable to refine {}: {error}", source.display()))?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("Unable to refine {}", source.display()))
}

fn candidate_from_image(
    path: &Path,
    _time: f64,
    start: f64,
    end: f64,
    previous_hash: Option<u64>,
) -> Result<Candidate, String> {
    let image =
        image::open(path).map_err(|error| format!("Unable to inspect thumbnail: {error}"))?;
    let (sharpness, exposure, hash) = image_metrics(&image);
    let motion = previous_hash
        .map(|previous| frame_difference(previous, hash))
        .unwrap_or(0.22);
    Ok(Candidate {
        source_in: start,
        start,
        end,
        score: 0.0,
        sharpness,
        exposure,
        motion,
        scene_strength: motion,
        uniqueness: 1.0,
        hash,
        thumbnail_path: path.to_string_lossy().into_owned(),
    })
}

fn score_candidates(candidates: &mut [Candidate], kind: &str) {
    let hashes: Vec<u64> = candidates.iter().map(|candidate| candidate.hash).collect();
    for (index, candidate) in candidates.iter_mut().enumerate() {
        candidate.uniqueness = hashes
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index)
            .map(|(_, hash)| frame_difference(candidate.hash, *hash))
            .fold(1.0_f64, f64::min)
            .clamp(0.0, 1.0);
        let black_penalty = if candidate.exposure < 0.12 { 0.12 } else { 1.0 };
        let frozen_penalty = if kind == "video" && candidate.motion < 0.018 {
            0.55
        } else {
            1.0
        };
        candidate.score = ((candidate.sharpness * 0.35
            + candidate.exposure * 0.24
            + candidate.motion * 0.16
            + candidate.scene_strength * 0.12
            + candidate.uniqueness * 0.13)
            * black_penalty
            * frozen_penalty)
            .clamp(0.0, 1.0);
    }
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
    // An existing record that failed the schema/signature/thumbnail checks must not wake waiters.
    let _ = std::fs::remove_file(&record_path);
    let flight = acquire_analysis_flight(&key, &record_path)?;
    if flight.is_none()
        && let Ok(text) = std::fs::read_to_string(&record_path)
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
        let interval = if kind == "video" {
            adaptive_sample_plan(duration).1
        } else {
            3.0
        };
        let start = (source_in - interval * 0.25).max(0.0);
        let end = if kind == "video" {
            (source_in + interval * 0.75).min(duration)
        } else {
            3.0
        };
        let candidate = candidate_from_image(
            &thumbnail,
            source_in,
            start,
            end.max(start + 0.3),
            previous_hash,
        )?;
        previous_hash = Some(candidate.hash);
        candidates.push(candidate);
    }
    score_candidates(&mut candidates, &kind);
    if kind == "video" {
        let interval = adaptive_sample_plan(duration).1;
        let mut promising = candidates.clone();
        promising.sort_by(|a, b| b.score.total_cmp(&a.score));
        promising.truncate(12.min(promising.len()));
        for (index, seed) in promising.into_iter().enumerate() {
            let time = ((seed.start + seed.end) / 2.0
                + interval * if index % 2 == 0 { -0.22 } else { 0.22 })
            .clamp(0.0, (duration - 0.05).max(0.0));
            let output = cache_dir.join(format!("{key}-refine-{index:02}.jpg"));
            if render_refined_frame(ffmpeg, source, &output, time).is_ok() {
                let span = (interval * 0.65).clamp(0.6, 5.0);
                if let Ok(candidate) = candidate_from_image(
                    &output,
                    time,
                    (time - span / 2.0).max(0.0),
                    (time + span / 2.0).min(duration),
                    None,
                ) {
                    candidates.push(candidate);
                }
            }
        }
        score_candidates(&mut candidates, &kind);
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
    let key = cache::file_signature(path, "smart-music-v3")?;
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
        .unwrap_or(0.0);
    while bpm > 0.0 && bpm < 70.0 {
        bpm *= 2.0;
    }
    while bpm > 170.0 {
        bpm /= 2.0;
    }
    let beat_interval = if bpm > 0.0 { 60.0 / bpm } else { 0.0 };
    let anchor = onsets.first().copied().unwrap_or(0.0);
    let mut beats = if bpm > 0.0 {
        Vec::new()
    } else {
        onsets.clone()
    };
    if bpm > 0.0 {
        let mut time = anchor;
        while time <= duration {
            let snapped = onsets
                .iter()
                .copied()
                .filter(|onset| (*onset - time).abs() <= beat_interval * 0.28)
                .min_by(|a, b| (*a - time).abs().total_cmp(&(*b - time).abs()))
                .unwrap_or(time);
            if beats
                .last()
                .is_none_or(|last: &f64| snapped - *last > beat_interval * 0.45)
            {
                beats.push(snapped);
            }
            time += beat_interval;
        }
    }
    let strong_beats: Vec<f64> = beats
        .iter()
        .enumerate()
        .filter_map(|(index, time)| {
            let local = energy
                .iter()
                .min_by(|a, b| (a.time - *time).abs().total_cmp(&(b.time - *time).abs()))
                .map(|point| point.value)
                .unwrap_or(0.0);
            (index % 4 == 0 || local > 0.78).then_some(*time)
        })
        .collect();
    let mut energy_changes = Vec::new();
    for index in 5..energy.len() {
        let change = energy[index].value - energy[index - 5].value;
        if change.abs() > 0.24
            && energy_changes
                .last()
                .is_none_or(|last: &f64| energy[index].time - *last > 1.5)
        {
            energy_changes.push(energy[index].time);
        }
    }
    let regions = |high: bool| {
        let mut result = Vec::new();
        let mut start: Option<f64> = None;
        for point in &energy {
            let inside = if high {
                point.value >= 0.68
            } else {
                point.value <= 0.22
            };
            if inside && start.is_none() {
                start = Some(point.time);
            }
            if !inside
                && let Some(value) = start.take()
                && point.time - value >= 0.5
            {
                result.push(TimeRange {
                    start: value,
                    end: point.time,
                });
            }
        }
        if let Some(value) = start {
            result.push(TimeRange {
                start: value,
                end: duration,
            });
        }
        result
    };
    let mut sections = vec![0.0];
    sections.extend(
        energy_changes
            .iter()
            .copied()
            .filter(|time| *time > 2.0 && *time < duration - 2.0),
    );
    for beat in strong_beats.iter().copied().step_by(4) {
        if sections.iter().all(|value| (value - beat).abs() > 2.0) {
            sections.push(beat);
        }
    }
    sections.sort_by(f64::total_cmp);
    let ending_start = strong_beats
        .iter()
        .copied()
        .rev()
        .find(|time| *time <= duration - 1.0)
        .unwrap_or((duration - 3.0).max(0.0));
    let quiet_sections = regions(false);
    let high_energy_regions = regions(true);
    let analysis = MusicAnalysis {
        duration,
        bpm,
        beats,
        strong_beats,
        energy,
        quiet_sections,
        high_energy_regions,
        energy_changes,
        sections,
        ending_start,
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
        return Err(
            "Auto Edit needs a real local music file before it can build a beat-synced draft"
                .into(),
        );
    }
    let mut result = MusicAnalysis {
        duration: 0.0,
        bpm: 0.0,
        beats: Vec::new(),
        strong_beats: Vec::new(),
        energy: Vec::new(),
        quiet_sections: Vec::new(),
        high_energy_regions: Vec::new(),
        energy_changes: Vec::new(),
        sections: Vec::new(),
        ending_start: 0.0,
    };
    let mut bpms = Vec::new();
    for path in paths {
        let track = analyze_music_track(ffmpeg, ffprobe, Path::new(path), cache_dir)?;
        let offset = result.duration;
        if track.bpm > 0.0 {
            bpms.push(track.bpm);
        }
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
        result
            .quiet_sections
            .extend(track.quiet_sections.into_iter().map(|range| TimeRange {
                start: range.start + offset,
                end: range.end + offset,
            }));
        result
            .high_energy_regions
            .extend(
                track
                    .high_energy_regions
                    .into_iter()
                    .map(|range| TimeRange {
                        start: range.start + offset,
                        end: range.end + offset,
                    }),
            );
        result
            .energy_changes
            .extend(track.energy_changes.into_iter().map(|time| time + offset));
        result
            .sections
            .extend(track.sections.into_iter().map(|time| time + offset));
        result.ending_start = track.ending_start + offset;
        result.duration += track.duration;
    }
    result.bpm = if bpms.is_empty() {
        0.0
    } else {
        bpms.iter().sum::<f64>() / bpms.len() as f64
    };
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
        .strong_beats
        .iter()
        .chain(music.sections.iter())
        .copied()
        .filter(|beat| *beat >= start + min && *beat <= start + max)
        .min_by(f64::total_cmp)
        .or_else(|| {
            music
                .beats
                .iter()
                .copied()
                .find(|beat| *beat >= start + min && *beat <= start + max)
        })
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
            .take(if item.kind == "video" { 10 } else { 1 })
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
    let mut previous_source = String::new();
    for order in 0..estimated_slots.saturating_mul(2) {
        if cursor >= target - 0.05 {
            break;
        }
        if let Some(mut clip) = locked_by_order.get(&order).cloned() {
            clip.order = timeline.len();
            clip.duration = clip.duration.max(0.3);
            clip.timeline_start = cursor;
            clip.timeline_duration = clip.duration;
            clip.source_start = clip.source_in;
            clip.source_media_duration = clip.source_duration;
            cursor += clip.duration;
            previous_kind = clip.kind.clone();
            previous_source = clip.source.clone();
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
                    && *source != previous_source
                    && !used.contains(&(source.clone(), (candidate.source_in * 10.0) as i64))
            })
            .or_else(|| {
                pool.iter().find(|(source, _, candidate, _)| {
                    *source != previous_source
                        && !used.contains(&(source.clone(), (candidate.source_in * 10.0) as i64))
                })
            })
            .or_else(|| {
                pool.iter().find(|(source, _, candidate, _)| {
                    !used.contains(&(source.clone(), (candidate.source_in * 10.0) as i64))
                })
            });
        let Some((source, item, candidate, suggestions)) = selected else {
            break;
        };
        let rising = energy_at(music, (cursor + 1.0).min(music.duration))
            - energy_at(music, (cursor - 1.0).max(0.0));
        let ending = cursor >= music.ending_start.min(target - 0.5);
        let rhythm = match style {
            "energetic" => base_duration * (1.05 - energy * 0.28),
            "cinematic" => base_duration * (0.90 + (1.0 - energy) * 0.30),
            "memories" => base_duration * (0.90 + (1.0 - energy) * 0.24),
            _ => base_duration * (1.20 - energy * 0.45),
        }
        .mul_add(if rising > 0.12 { 0.82 } else { 1.0 }, 0.0)
        .clamp(1.1, 6.0);
        let rhythm = if ending { rhythm.max(2.4) } else { rhythm };
        let mut duration = next_beat(music, cursor, rhythm * 0.70, rhythm * 1.35)
            .map(|beat| beat - cursor)
            .unwrap_or(rhythm)
            .min(target - cursor)
            .max(0.3);
        if item.kind == "video" {
            duration = duration.min((candidate.end - candidate.start).max(0.4));
        }
        // v1.5 exposes only transitions whose interactive preview and FFmpeg output are equivalent.
        let transition = "cut".to_string();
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
            timeline_start: cursor,
            timeline_duration: duration,
            source_start: candidate.source_in,
            source_media_duration: item.duration,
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
            reason: format!(
                "{reason} · range {:.1}–{:.1}s",
                candidate.start, candidate.end
            ),
        });
        used.insert((source.clone(), (candidate.source_in * 10.0) as i64));
        previous_kind = item.kind.clone();
        previous_source = source.clone();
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
        if request.music.is_empty() {
            return Err("Auto Edit needs a real local music file".into());
        }
        if request.music.iter().any(|path| !Path::new(path).is_file()) {
            return Err("The selected Auto Edit music file is missing".into());
        }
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
        let music = analyze_music(&ffmpeg, &ffprobe, &request.music, &cache_dir)?;
        let target = if request.target_duration <= 0.0 {
            music.duration
        } else {
            request.target_duration.min(music.duration)
        }
        .max(1.0);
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
    fn adaptive_sampling_covers_long_sources_without_unbounded_decodes() {
        let (short_count, short_interval) = adaptive_sample_plan(12.0);
        let (long_count, long_interval) = adaptive_sample_plan(3_600.0);
        assert!(short_count >= 20 && short_interval <= 1.0);
        assert!(long_count <= 120 && long_interval >= 4.0);
    }

    #[test]
    fn auto_edit_never_synthesizes_fake_music() {
        let result = analyze_music(
            Path::new("ffmpeg"),
            Path::new("ffprobe"),
            &[],
            Path::new("cache"),
        );
        assert!(result.unwrap_err().contains("real local music"));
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
            timeline_start: 0.0,
            timeline_duration: 2.0,
            source_start: 0.0,
            source_media_duration: 0.0,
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
            quiet_sections: vec![],
            high_energy_regions: vec![],
            energy_changes: vec![],
            sections: vec![0.0],
            ending_start: 7.0,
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
        assert!(music.bpm == 0.0 || (music.bpm >= 70.0 && music.bpm <= 170.0));
    }

    #[test]
    fn real_long_portrait_source_is_scanned_to_the_end_and_corruption_is_safe() {
        let ffmpeg =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/tools/ffmpeg/ffmpeg.exe");
        let ffprobe =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/tools/ffmpeg/ffprobe.exe");
        if !ffmpeg.is_file() || !ffprobe.is_file() {
            return;
        }
        let temp = tempdir().unwrap();
        let portrait = temp.path().join("portrait-long.mp4");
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
                    "testsrc2=s=180x320:r=2:d=65",
                    "-c:v",
                    "libx264",
                    "-preset",
                    "ultrafast",
                    "-pix_fmt",
                    "yuv420p"
                ])
                .arg(&portrait)
                .status()
                .unwrap()
                .success()
        );
        let (record, _) = analyze_media(&ffmpeg, &ffprobe, &portrait, temp.path(), None).unwrap();
        assert!(record.candidates.len() > 20);
        assert!(
            record
                .candidates
                .iter()
                .map(|candidate| candidate.end)
                .fold(0.0_f64, f64::max)
                > 60.0
        );

        let corrupt = temp.path().join("corrupt.mp4");
        std::fs::write(&corrupt, b"not media").unwrap();
        assert!(analyze_media(&ffmpeg, &ffprobe, &corrupt, temp.path(), None).is_err());
    }
}
