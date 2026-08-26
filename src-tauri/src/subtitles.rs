use crate::paths::{ensure_output, unique_output};
use crate::types::{JobRequest, JobResult};
use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use ferrous_opencc::{OpenCC, config::BuiltinConfig};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum SubtitleFormat {
    Srt,
    Vtt,
    Ass,
}

fn format_from_path(path: &Path) -> Result<SubtitleFormat, String> {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "srt" => Ok(SubtitleFormat::Srt),
        "vtt" => Ok(SubtitleFormat::Vtt),
        "ass" | "ssa" => Ok(SubtitleFormat::Ass),
        _ => Err("Unsupported subtitle format. Use SRT, VTT or ASS.".into()),
    }
}

fn parse_clock(value: &str) -> Result<i64, String> {
    let normalized = value.trim().replace(',', ".");
    let parts: Vec<&str> = normalized.split(':').collect();
    if parts.len() != 3 {
        return Err(format!("Invalid timestamp: {value}"));
    }
    let h: i64 = parts[0]
        .parse()
        .map_err(|_| format!("Invalid timestamp: {value}"))?;
    let m: i64 = parts[1]
        .parse()
        .map_err(|_| format!("Invalid timestamp: {value}"))?;
    let sec_parts: Vec<&str> = parts[2].split('.').collect();
    let s: i64 = sec_parts[0]
        .parse()
        .map_err(|_| format!("Invalid timestamp: {value}"))?;
    let fraction = sec_parts.get(1).copied().unwrap_or("0");
    let ms = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<i64>().unwrap_or(0) * 100,
        2 => fraction.parse::<i64>().unwrap_or(0) * 10,
        _ => fraction[..3].parse::<i64>().unwrap_or(0),
    };
    Ok(((h * 60 + m) * 60 + s) * 1000 + ms)
}

fn parse_srt_or_vtt(text: &str) -> Result<Vec<Cue>, String> {
    let time_re = Regex::new(r"(?m)^\s*(\d{1,2}:\d{2}:\d{2}[,.]\d{1,3})\s*-->\s*(\d{1,2}:\d{2}:\d{2}[,.]\d{1,3})(?:\s+.*)?$").unwrap();
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.lines().collect();
    let mut cues = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if let Some(caps) = time_re.captures(lines[i]) {
            let start = parse_clock(&caps[1])?;
            let end = parse_clock(&caps[2])?;
            i += 1;
            let mut body = Vec::new();
            while i < lines.len() && !lines[i].trim().is_empty() {
                body.push(lines[i]);
                i += 1;
            }
            if end >= start {
                cues.push(Cue {
                    start_ms: start,
                    end_ms: end,
                    text: body.join("\n"),
                });
            }
        } else {
            i += 1;
        }
    }
    if cues.is_empty() {
        Err("No valid subtitle cues were found".into())
    } else {
        Ok(cues)
    }
}

fn parse_ass(text: &str) -> Result<Vec<Cue>, String> {
    let mut cues = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if !trimmed.to_ascii_lowercase().starts_with("dialogue:") {
            continue;
        }
        let value = trimmed.split_once(':').map(|(_, v)| v.trim()).unwrap_or("");
        let parts: Vec<&str> = value.splitn(10, ',').collect();
        if parts.len() < 10 {
            continue;
        }
        let start = parse_clock(parts[1])?;
        let end = parse_clock(parts[2])?;
        let body = parts[9].replace("\\N", "\n").replace("\\n", "\n");
        if end >= start {
            cues.push(Cue {
                start_ms: start,
                end_ms: end,
                text: body,
            });
        }
    }
    if cues.is_empty() {
        Err("No valid ASS dialogue cues were found".into())
    } else {
        Ok(cues)
    }
}

fn parse(text: &str, format: SubtitleFormat) -> Result<Vec<Cue>, String> {
    match format {
        SubtitleFormat::Srt | SubtitleFormat::Vtt => parse_srt_or_vtt(text),
        SubtitleFormat::Ass => parse_ass(text),
    }
}

fn clock(ms: i64, format: SubtitleFormat) -> String {
    let value = ms.max(0);
    let h = value / 3_600_000;
    let m = (value % 3_600_000) / 60_000;
    let s = (value % 60_000) / 1000;
    let frac = value % 1000;
    match format {
        SubtitleFormat::Srt => format!("{h:02}:{m:02}:{s:02},{frac:03}"),
        SubtitleFormat::Vtt => format!("{h:02}:{m:02}:{s:02}.{frac:03}"),
        SubtitleFormat::Ass => format!("{h}:{m:02}:{s:02}.{:02}", frac / 10),
    }
}

fn serialize(cues: &[Cue], format: SubtitleFormat) -> String {
    match format {
        SubtitleFormat::Srt => cues
            .iter()
            .enumerate()
            .map(|(i, c)| {
                format!(
                    "{}\n{} --> {}\n{}\n",
                    i + 1,
                    clock(c.start_ms, format),
                    clock(c.end_ms, format),
                    c.text
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        SubtitleFormat::Vtt => format!(
            "WEBVTT\n\n{}",
            cues.iter()
                .map(|c| format!(
                    "{} --> {}\n{}\n",
                    clock(c.start_ms, format),
                    clock(c.end_ms, format),
                    c.text
                ))
                .collect::<Vec<_>>()
                .join("\n")
        ),
        SubtitleFormat::Ass => {
            let header = "[Script Info]\nScriptType: v4.00+\nWrapStyle: 0\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\nStyle: Default,Arial,22,&H00FFFFFF,&H000000FF,&H00000000,&H64000000,0,0,0,0,100,100,0,0,1,2,0,2,10,10,16,1\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n";
            let body = cues
                .iter()
                .map(|c| {
                    format!(
                        "Dialogue: 0,{},{},Default,,0,0,0,,{}",
                        clock(c.start_ms, format),
                        clock(c.end_ms, format),
                        c.text.replace('\n', "\\N")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!("{header}{body}\n")
        }
    }
}

fn decode_file(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Unable to read subtitle: {e}"))?;
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Ok(String::from_utf8_lossy(&bytes[3..]).into_owned());
    }
    if let Ok(text) = String::from_utf8(bytes.clone()) {
        return Ok(text);
    }
    let mut detector = EncodingDetector::new(Iso2022JpDetection::Allow);
    detector.feed(&bytes, true);
    let encoding = detector.guess(None, Utf8Detection::Deny);
    let (decoded, _, _) = encoding.decode(&bytes);
    Ok(decoded.into_owned())
}

fn option_i64(req: &JobRequest, key: &str, default: i64) -> i64 {
    req.options
        .get(key)
        .and_then(|v| v.as_i64())
        .unwrap_or(default)
}
fn option_str<'a>(req: &'a JobRequest, key: &str, default: &'a str) -> &'a str {
    req.options
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or(default)
}

pub fn process(req: &JobRequest) -> Result<JobResult, String> {
    let started = Instant::now();
    let first = PathBuf::from(req.inputs.first().ok_or("No subtitle file selected")?);
    let original_bytes = req
        .inputs
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok().map(|m| m.len()))
        .sum();
    let action = req.action.as_str();
    let out = req.output.as_ref().ok_or("No output path was provided")?;
    let output = ensure_output(Path::new(out))?;
    let mut detail = String::new();

    if action == "subtitle.fix_encoding" {
        let text = decode_file(&first)?;
        std::fs::write(&output, text.as_bytes()).map_err(|e| e.to_string())?;
        detail = "Detected source encoding and wrote UTF-8 without changing cue text".into();
    } else {
        let source_format = format_from_path(&first)?;
        let mut cues = parse(&decode_file(&first)?, source_format)?;
        match action {
            "subtitle.convert" => {}
            "subtitle.shift" => {
                let delta = option_i64(req, "shiftMs", 0);
                for cue in &mut cues {
                    let duration = (cue.end_ms - cue.start_ms).max(1);
                    cue.start_ms = (cue.start_ms + delta).max(0);
                    cue.end_ms = (cue.end_ms + delta).max(cue.start_ms + duration.min(1));
                }
                detail = format!(
                    "Shifted {} cues by {:.3} seconds",
                    cues.len(),
                    delta as f64 / 1000.0
                );
            }
            "subtitle.fps" => {
                let source_fps = req
                    .options
                    .get("sourceFps")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(24.0)
                    .max(1.0);
                let target_fps = req
                    .options
                    .get("targetFps")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(25.0)
                    .max(1.0);
                let ratio = source_fps / target_fps;
                for cue in &mut cues {
                    cue.start_ms = (cue.start_ms as f64 * ratio).round() as i64;
                    cue.end_ms = (cue.end_ms as f64 * ratio).round() as i64;
                }
                detail = format!(
                    "Retimed {} cues from {source_fps:.3} FPS to {target_fps:.3} FPS",
                    cues.len()
                );
            }
            "subtitle.reflow" => {
                let max_chars = option_i64(req, "maxChars", 42).clamp(12, 120) as usize;
                cues.retain(|cue| !cue.text.trim().is_empty());
                for cue in &mut cues {
                    let single = cue.text.split_whitespace().collect::<Vec<_>>().join(" ");
                    if single.chars().count() <= max_chars {
                        cue.text = single;
                        continue;
                    }
                    let mut lines = vec![String::new()];
                    for word in single.split_whitespace() {
                        let last = lines.last_mut().unwrap();
                        if !last.is_empty()
                            && last.chars().count() + 1 + word.chars().count() > max_chars
                        {
                            lines.push(word.into());
                        } else {
                            if !last.is_empty() {
                                last.push(' ');
                            }
                            last.push_str(word);
                        }
                    }
                    cue.text = lines.join("\n");
                }
                detail = format!(
                    "Removed empty captions and reflowed {} cues to about {max_chars} characters per line",
                    cues.len()
                );
            }
            "subtitle.qc" => {
                let mut report = Vec::new();
                for (index, cue) in cues.iter().enumerate() {
                    if cue.end_ms <= cue.start_ms {
                        report.push(format!("ERROR cue {}: invalid timestamp", index + 1));
                    }
                    if cue.text.trim().is_empty() {
                        report.push(format!("ERROR cue {}: empty caption", index + 1));
                    }
                    let longest = cue
                        .text
                        .lines()
                        .map(|v| v.chars().count())
                        .max()
                        .unwrap_or(0);
                    if longest > 42 {
                        report.push(format!(
                            "WARNING cue {}: long line ({longest} characters)",
                            index + 1
                        ));
                    }
                    let seconds = (cue.end_ms - cue.start_ms).max(1) as f64 / 1000.0;
                    let cps =
                        cue.text.chars().filter(|c| !c.is_whitespace()).count() as f64 / seconds;
                    if cps > 20.0 {
                        report.push(format!(
                            "WARNING cue {}: high reading speed ({cps:.1} chars/sec)",
                            index + 1
                        ));
                    }
                    if let Some(next) = cues.get(index + 1) {
                        if cue.end_ms > next.start_ms {
                            report.push(format!(
                                "ERROR cues {}-{}: overlap by {} ms",
                                index + 1,
                                index + 2,
                                cue.end_ms - next.start_ms
                            ));
                        }
                    }
                }
                let summary = format!(
                    "Subtitle QC\n{} cues checked\n{} issue(s) found\n\n{}",
                    cues.len(),
                    report.len(),
                    if report.is_empty() {
                        "No timing or readability issues found.".into()
                    } else {
                        report.join("\n")
                    }
                );
                std::fs::write(&output, summary)
                    .map_err(|e| format!("Unable to write Subtitle QC report: {e}"))?;
                detail = format!(
                    "Checked {} cues and found {} issue(s)",
                    cues.len(),
                    report.len()
                );
                let result_bytes = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
                return Ok(JobResult {
                    job_id: req.job_id.clone(),
                    output: output.to_string_lossy().into_owned(),
                    original_bytes,
                    result_bytes,
                    duration_ms: started.elapsed().as_millis(),
                    details: detail,
                });
            }
            "subtitle.merge" => {
                cues.clear();
                for input in &req.inputs {
                    let p = Path::new(input);
                    cues.extend(parse(&decode_file(p)?, format_from_path(p)?)?);
                }
                cues.sort_by_key(|c| c.start_ms);
                detail = format!(
                    "Merged {} files into {} ordered cues",
                    req.inputs.len(),
                    cues.len()
                );
            }
            "subtitle.split" => {
                let split_ms = if option_str(req, "splitMode", "index") == "time" {
                    option_i64(req, "splitMs", -1)
                } else {
                    -1
                };
                let split_index =
                    option_i64(req, "splitIndex", (cues.len() / 2) as i64).max(1) as usize;
                let position = if split_ms >= 0 {
                    cues.iter()
                        .position(|c| c.start_ms >= split_ms)
                        .unwrap_or(cues.len())
                } else {
                    split_index.min(cues.len())
                };
                let second_path = unique_output(&output.with_file_name(format!(
                        "{}_part2.{}",
                        output
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("subtitle"),
                        output.extension().and_then(|s| s.to_str()).unwrap_or("srt")
                    )));
                let target_format = format_from_path(&output)?;
                std::fs::write(&output, serialize(&cues[..position], target_format))
                    .map_err(|e| e.to_string())?;
                std::fs::write(&second_path, serialize(&cues[position..], target_format))
                    .map_err(|e| e.to_string())?;
                detail = format!(
                    "Created two subtitle files; second output: {}",
                    second_path.display()
                );
                return Ok(JobResult {
                    job_id: req.job_id.clone(),
                    output: output.to_string_lossy().into_owned(),
                    original_bytes,
                    result_bytes: std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0)
                        + std::fs::metadata(&second_path)
                            .map(|m| m.len())
                            .unwrap_or(0),
                    duration_ms: started.elapsed().as_millis(),
                    details: detail,
                });
            }
            "subtitle.opencc" => {
                let config = match option_str(req, "profile", "s2t") {
                    "t2s" => BuiltinConfig::T2s,
                    "s2hk" => BuiltinConfig::S2hk,
                    "s2tw" => BuiltinConfig::S2tw,
                    "t2hk" => BuiltinConfig::T2hk,
                    "t2tw" => BuiltinConfig::T2tw,
                    _ => BuiltinConfig::S2t,
                };
                let converter = OpenCC::from_config(config)
                    .map_err(|e| format!("OpenCC initialization failed: {e}"))?;
                for cue in &mut cues {
                    cue.text = converter.convert(&cue.text);
                }
                detail = format!(
                    "Converted {} cue texts with OpenCC dictionaries",
                    cues.len()
                );
            }
            _ => return Err(format!("Unknown subtitle operation: {action}")),
        }
        let target_format = format_from_path(&output)?;
        std::fs::write(&output, serialize(&cues, target_format))
            .map_err(|e| format!("Unable to write subtitle: {e}"))?;
        if detail.is_empty() {
            detail = format!("Converted {} parsed cues", cues.len());
        }
    }
    let result_bytes = std::fs::metadata(&output).map(|m| m.len()).unwrap_or(0);
    Ok(JobResult {
        job_id: req.job_id.clone(),
        output: output.to_string_lossy().into_owned(),
        original_bytes,
        result_bytes,
        duration_ms: started.elapsed().as_millis(),
        details: detail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRT: &str = "1\n00:00:01,000 --> 00:00:03,500\nHello\nworld\n\n2\n00:00:05,000 --> 00:00:06,000\nSecond\n";

    #[test]
    fn parses_multiline_srt() {
        let cues = parse_srt_or_vtt(SRT).unwrap();
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].text, "Hello\nworld");
        assert_eq!(cues[0].start_ms, 1000);
    }

    #[test]
    fn round_trip_srt_vtt() {
        let cues = parse_srt_or_vtt(SRT).unwrap();
        let vtt = serialize(&cues, SubtitleFormat::Vtt);
        assert!(vtt.starts_with("WEBVTT"));
        let parsed = parse_srt_or_vtt(&vtt).unwrap();
        assert_eq!(parsed, cues);
    }

    #[test]
    fn negative_shift_is_clamped() {
        let mut cue = Cue {
            start_ms: 100,
            end_ms: 1000,
            text: "x".into(),
        };
        let delta = -500;
        let duration = cue.end_ms - cue.start_ms;
        cue.start_ms = (cue.start_ms + delta).max(0);
        cue.end_ms = (cue.end_ms + delta).max(cue.start_ms + duration.min(1));
        assert_eq!(cue.start_ms, 0);
        assert!(cue.end_ms > cue.start_ms);
    }

    #[test]
    fn parses_ass_dialogue() {
        let ass = "[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:01.20,0:00:03.40,Default,,0,0,0,,Hello\\NWorld";
        let cues = parse_ass(ass).unwrap();
        assert_eq!(cues[0].start_ms, 1200);
        assert_eq!(cues[0].text, "Hello\nWorld");
    }
}
