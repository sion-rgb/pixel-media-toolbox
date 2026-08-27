use crate::types::{
    HardwareAssignment, HardwareCapability, HardwareCodecCapability, HardwareDevice,
    HardwareSchedulerStatus,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

const CODECS: [&str; 3] = ["h264", "hevc", "av1"];

#[derive(Debug, Clone)]
pub struct HardwareInventory {
    pub devices: Vec<HardwareDevice>,
    pub capabilities: Vec<HardwareCapability>,
    pub decoders: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct HardwareSelection {
    pub encoder: String,
}

#[derive(Debug, Clone)]
pub struct AnalysisDevice {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub index: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WindowsVideoController {
    #[serde(default)]
    name: String,
    #[serde(default)]
    #[serde(rename = "PNPDeviceID")]
    pnp_device_id: String,
    #[serde(default)]
    adapter_compatibility: String,
}

#[derive(Debug, Default)]
struct SchedulerState {
    loads: HashMap<String, usize>,
    assignments: HashMap<String, HardwareAssignment>,
}

static INVENTORY_CACHE: OnceLock<Mutex<HashMap<PathBuf, HardwareInventory>>> = OnceLock::new();
static SCHEDULER: OnceLock<Mutex<SchedulerState>> = OnceLock::new();

fn scheduler() -> &'static Mutex<SchedulerState> {
    SCHEDULER.get_or_init(|| Mutex::new(SchedulerState::default()))
}

fn vendor_from(controller: &WindowsVideoController) -> Option<&'static str> {
    let text = format!(
        "{} {} {}",
        controller.name, controller.adapter_compatibility, controller.pnp_device_id
    )
    .to_ascii_lowercase();
    if text.contains("nvidia") || text.contains("ven_10de") {
        Some("NVIDIA")
    } else if text.contains("intel") || text.contains("ven_8086") {
        Some("Intel")
    } else if text.contains("amd")
        || text.contains("radeon")
        || text.contains("advanced micro devices")
        || text.contains("ven_1002")
    {
        Some("AMD")
    } else {
        None
    }
}

fn physical_controllers() -> Vec<(WindowsVideoController, &'static str, usize)> {
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_VideoController | Select-Object Name,PNPDeviceID,AdapterCompatibility | ConvertTo-Json -Compress",
        ])
        .output();
    let Ok(output) = output else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_slice::<Value>(&output.stdout) else {
        return Vec::new();
    };
    let values = match value {
        Value::Array(values) => values,
        Value::Object(_) => vec![value],
        _ => Vec::new(),
    };
    let mut vendor_indices: HashMap<&'static str, usize> = HashMap::new();
    values
        .into_iter()
        .filter_map(|value| serde_json::from_value::<WindowsVideoController>(value).ok())
        .filter_map(|controller| {
            let vendor = vendor_from(&controller)?;
            let index = *vendor_indices.entry(vendor).or_default();
            *vendor_indices.entry(vendor).or_default() += 1;
            Some((controller, vendor, index))
        })
        .collect()
}

fn ffmpeg_list(ffmpeg: &Path, flag: &str) -> String {
    Command::new(ffmpeg)
        .args(["-hide_banner", flag])
        .output()
        .ok()
        .map(|output| {
            let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&output.stderr));
            text
        })
        .unwrap_or_default()
}

fn encoder_for(vendor: &str, codec: &str) -> String {
    let suffix = match vendor {
        "NVIDIA" => "nvenc",
        "Intel" => "qsv",
        "AMD" => "amf",
        _ => {
            return match codec {
                "hevc" => "libx265",
                "av1" => "libsvtav1",
                _ => "libx264",
            }
            .into();
        }
    };
    format!("{codec}_{suffix}")
}

fn decoder_for(vendor: &str) -> &'static str {
    match vendor {
        "NVIDIA" => "cuda",
        "Intel" => "qsv",
        "AMD" => "d3d11va",
        _ => "software",
    }
}

fn probe_encoder(ffmpeg: &Path, encoder: &str, vendor: &str, index: usize) -> (bool, u128) {
    let started = Instant::now();
    let mut command = Command::new(ffmpeg);
    command.args([
        "-hide_banner",
        "-loglevel",
        "error",
        "-f",
        "lavfi",
        "-i",
        "color=c=black:s=128x72:r=30:d=0.2",
        "-frames:v",
        "3",
        "-an",
        "-pix_fmt",
        "nv12",
        "-c:v",
        encoder,
    ]);
    if vendor == "NVIDIA" {
        command.args(["-gpu", &index.to_string()]);
    }
    let success = command
        .args(["-f", "null", "-"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());
    (success, started.elapsed().as_millis())
}

fn cpu_capabilities(encoders: &str) -> Vec<HardwareCodecCapability> {
    CODECS
        .iter()
        .map(|codec| {
            let encoder = encoder_for("CPU", codec);
            let available = encoders.contains(&encoder);
            HardwareCodecCapability {
                codec: (*codec).into(),
                decoder: "software".into(),
                decode_status: "ready".into(),
                encoder,
                encoder_available: available,
                encode_status: if available { "ready" } else { "unavailable" }.into(),
                probe_ms: None,
            }
        })
        .collect()
}

fn build_inventory(ffmpeg: &Path) -> HardwareInventory {
    let encoders = ffmpeg_list(ffmpeg, "-encoders");
    let hwaccels = ffmpeg_list(ffmpeg, "-hwaccels");
    let decoder_names: Vec<String> = ["d3d11va", "dxva2", "qsv", "cuda"]
        .into_iter()
        .filter(|name| hwaccels.lines().any(|line| line.trim() == *name))
        .map(str::to_string)
        .collect();
    let mut devices = Vec::new();
    let mut capabilities = Vec::new();
    for (controller, vendor, vendor_index) in physical_controllers() {
        let selection_supported = vendor == "NVIDIA" || vendor_index == 0;
        let id = format!("{}-{}", vendor.to_ascii_lowercase(), vendor_index);
        let name = if controller.name.trim().is_empty() {
            format!("{vendor} GPU {vendor_index}")
        } else {
            controller.name.trim().to_string()
        };
        let decoder = decoder_for(vendor);
        let decoder_available = decoder_names.iter().any(|item| item == decoder)
            || (decoder == "d3d11va" && decoder_names.iter().any(|item| item == "d3d11va"));
        let mut codec_capabilities = Vec::new();
        for codec in CODECS {
            let encoder = encoder_for(vendor, codec);
            let encoder_available = encoders.contains(&encoder);
            let (usable, probe_ms) = if encoder_available && selection_supported {
                probe_encoder(ffmpeg, &encoder, vendor, vendor_index)
            } else {
                (false, 0)
            };
            let encode_status = if usable {
                "ready"
            } else if encoder_available && !selection_supported {
                "available"
            } else if encoder_available {
                "failed"
            } else {
                "unavailable"
            };
            let label = format!("{name} · {}", codec.to_ascii_uppercase());
            capabilities.push(HardwareCapability {
                id: format!("{id}|{encoder}"),
                label,
                vendor: vendor.into(),
                codec: codec.into(),
                usable,
                device_id: id.clone(),
                encoder_available,
                initialization_status: encode_status.into(),
                probe_ms: (probe_ms > 0).then_some(probe_ms),
            });
            codec_capabilities.push(HardwareCodecCapability {
                codec: codec.into(),
                decoder: decoder.into(),
                decode_status: if decoder_available {
                    "available"
                } else {
                    "unavailable"
                }
                .into(),
                encoder,
                encoder_available,
                encode_status: encode_status.into(),
                probe_ms: (probe_ms > 0).then_some(probe_ms),
            });
        }
        let ready = codec_capabilities
            .iter()
            .any(|capability| capability.encode_status == "ready");
        devices.push(HardwareDevice {
            id,
            name,
            vendor: vendor.into(),
            kind: "gpu".into(),
            index: vendor_index,
            selection_supported,
            status: if ready { "ready" } else { "detected" }.into(),
            current_role: "available".into(),
            running_jobs: 0,
            capacity: if vendor == "NVIDIA" { 2 } else { 1 },
            capabilities: codec_capabilities,
        });
    }
    devices.push(HardwareDevice {
        id: "cpu-0".into(),
        name: "CPU / Software".into(),
        vendor: "CPU".into(),
        kind: "cpu".into(),
        index: 0,
        selection_supported: true,
        status: "ready".into(),
        current_role: "filters / audio / fallback".into(),
        running_jobs: 0,
        capacity: 1,
        capabilities: cpu_capabilities(&encoders),
    });
    HardwareInventory {
        devices,
        capabilities,
        decoders: decoder_names,
    }
}

pub fn clear_inventory(ffmpeg: &Path) {
    if let Some(cache) = INVENTORY_CACHE.get()
        && let Ok(mut cache) = cache.lock()
    {
        cache.remove(ffmpeg);
    }
}

pub fn inventory(ffmpeg: &Path, refresh: bool) -> HardwareInventory {
    if refresh {
        clear_inventory(ffmpeg);
    }
    let cache = INVENTORY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(cache) = cache.lock()
        && let Some(cached) = cache.get(ffmpeg)
    {
        return with_scheduler_state(cached.clone());
    }
    let built = build_inventory(ffmpeg);
    if let Ok(mut cache) = cache.lock() {
        cache.insert(ffmpeg.to_path_buf(), built.clone());
    }
    with_scheduler_state(built)
}

fn with_scheduler_state(mut inventory: HardwareInventory) -> HardwareInventory {
    let Ok(state) = scheduler().lock() else {
        return inventory;
    };
    for device in &mut inventory.devices {
        device.running_jobs = state.loads.get(&device.id).copied().unwrap_or(0);
        let roles: Vec<&str> = state
            .assignments
            .values()
            .filter(|assignment| assignment.device_id == device.id)
            .map(|assignment| assignment.role.as_str())
            .collect();
        if !roles.is_empty() {
            device.current_role = roles.join(" + ");
        }
    }
    inventory
}

pub fn scheduler_status(inventory: &HardwareInventory) -> HardwareSchedulerStatus {
    let Ok(state) = scheduler().lock() else {
        return HardwareSchedulerStatus::default();
    };
    HardwareSchedulerStatus {
        mode: "auto-multi-hardware".into(),
        available_slots: inventory
            .devices
            .iter()
            .filter(|device| device.kind == "gpu" && device.status == "ready")
            .map(|device| device.capacity)
            .sum::<usize>()
            .max(1),
        busy_assignments: state.assignments.len(),
        assignments: state.assignments.values().cloned().collect(),
    }
}

fn throughput_score(device: &HardwareDevice, codec: &str) -> f64 {
    let capability = device
        .capabilities
        .iter()
        .find(|capability| capability.codec == codec);
    let probe_ms = capability.and_then(|value| value.probe_ms).unwrap_or(100) as f64;
    let codec_fit = match (codec, device.vendor.as_str()) {
        ("av1", "Intel") | ("av1", "NVIDIA") | ("av1", "AMD") => 1.15,
        ("hevc", _) => 1.08,
        _ => 1.0,
    };
    codec_fit * 1000.0 / probe_ms.max(1.0)
}

pub fn assign_encoder(
    ffmpeg: &Path,
    job_id: &str,
    requested: &str,
    codec: &str,
    task_type: &str,
    excluded: &HashSet<String>,
) -> Option<HardwareSelection> {
    if requested == "cpu" || codec == "vp9" {
        return None;
    }
    let existing = scheduler()
        .lock()
        .ok()
        .and_then(|state| state.assignments.get(job_id).cloned());
    if let Some(existing) = existing {
        let current = inventory(ffmpeg, false);
        let device = current
            .devices
            .iter()
            .find(|device| device.id == existing.device_id)?;
        let capability = device
            .capabilities
            .iter()
            .find(|capability| capability.codec == codec && capability.encode_status == "ready")?;
        return Some(HardwareSelection {
            encoder: capability.encoder.clone(),
        });
    }
    let current = inventory(ffmpeg, false);
    let state = scheduler().lock().ok()?;
    let explicit_device = requested.split_once('|').map(|value| value.0);
    let explicit_encoder = requested
        .split_once('|')
        .map(|value| value.1)
        .unwrap_or(requested);
    let mut candidates: Vec<(&HardwareDevice, &HardwareCodecCapability, f64)> = current
        .devices
        .iter()
        .filter(|device| device.kind == "gpu" && !excluded.contains(&device.id))
        .filter_map(|device| {
            if let Some(explicit) = explicit_device
                && explicit != device.id
            {
                return None;
            }
            let capability = device.capabilities.iter().find(|capability| {
                capability.codec == codec
                    && capability.encode_status == "ready"
                    && (requested == "auto" || explicit_encoder == capability.encoder)
            })?;
            let load = state.loads.get(&device.id).copied().unwrap_or(0);
            if load >= device.capacity {
                return None;
            }
            let score = throughput_score(device, codec) / (load + 1) as f64;
            Some((device, capability, score))
        })
        .collect();
    drop(state);
    candidates.sort_by(|left, right| right.2.total_cmp(&left.2));
    let (device, capability, _) = candidates.first().copied()?;
    let selection = HardwareSelection {
        encoder: capability.encoder.clone(),
    };
    if let Ok(mut state) = scheduler().lock() {
        *state.loads.entry(device.id.clone()).or_default() += 1;
        state.assignments.insert(
            job_id.into(),
            HardwareAssignment {
                job_id: job_id.into(),
                device_id: device.id.clone(),
                device_name: device.name.clone(),
                codec: codec.into(),
                task_type: task_type.into(),
                role: "final encode".into(),
            },
        );
    }
    Some(selection)
}

pub fn assignment(job_id: &str) -> Option<HardwareAssignment> {
    scheduler().lock().ok()?.assignments.get(job_id).cloned()
}

pub fn release(job_id: &str) {
    let Ok(mut state) = scheduler().lock() else {
        return;
    };
    if let Some(assignment) = state.assignments.remove(job_id)
        && let Some(load) = state.loads.get_mut(&assignment.device_id)
    {
        *load = load.saturating_sub(1);
    }
}

pub fn encoder_device_args(job_id: &str, encoder: &str) -> Vec<String> {
    let Some(assignment) = assignment(job_id) else {
        return Vec::new();
    };
    if encoder.ends_with("_nvenc") {
        let index = assignment
            .device_id
            .rsplit('-')
            .next()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0);
        vec!["-gpu".into(), index.to_string()]
    } else {
        Vec::new()
    }
}

pub fn decode_args_for_assignment(job_id: &str) -> Vec<String> {
    let Some(assignment) = assignment(job_id) else {
        return Vec::new();
    };
    let index = assignment
        .device_id
        .rsplit('-')
        .next()
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(0);
    let accelerator = if assignment.device_id.starts_with("nvidia-") {
        "cuda"
    } else if assignment.device_id.starts_with("intel-") {
        "qsv"
    } else if assignment.device_id.starts_with("amd-") {
        "d3d11va"
    } else {
        return Vec::new();
    };
    vec![
        "-hwaccel".into(),
        accelerator.into(),
        "-hwaccel_device".into(),
        index.to_string(),
    ]
}

pub fn analysis_devices(ffmpeg: &Path) -> Vec<AnalysisDevice> {
    inventory(ffmpeg, false)
        .devices
        .into_iter()
        .filter(|device| {
            device.kind == "gpu"
                && device
                    .capabilities
                    .iter()
                    .any(|capability| capability.decode_status == "available")
        })
        .map(|device| AnalysisDevice {
            id: device.id,
            name: device.name,
            vendor: device.vendor,
            index: device.index,
        })
        .collect()
}

pub fn analysis_input_args(device: &AnalysisDevice) -> Vec<String> {
    let mut args = match device.vendor.as_str() {
        "NVIDIA" => vec!["-hwaccel".into(), "cuda".into()],
        "Intel" => vec!["-hwaccel".into(), "qsv".into()],
        "AMD" => vec!["-hwaccel".into(), "d3d11va".into()],
        _ => Vec::new(),
    };
    if !args.is_empty() {
        args.extend(["-hwaccel_device".into(), device.index.to_string()]);
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(id: &str, vendor: &str, probe_ms: u128) -> HardwareDevice {
        HardwareDevice {
            id: id.into(),
            name: id.into(),
            vendor: vendor.into(),
            kind: "gpu".into(),
            index: 0,
            selection_supported: true,
            status: "ready".into(),
            current_role: "available".into(),
            running_jobs: 0,
            capacity: 1,
            capabilities: vec![HardwareCodecCapability {
                codec: "h264".into(),
                decoder: "cuda".into(),
                decode_status: "available".into(),
                encoder: "h264_nvenc".into(),
                encoder_available: true,
                encode_status: "ready".into(),
                probe_ms: Some(probe_ms),
            }],
        }
    }

    #[test]
    fn load_penalty_prefers_an_idle_compatible_device() {
        let fast = device("nvidia-0", "NVIDIA", 20);
        let idle = device("intel-0", "Intel", 30);
        let fast_loaded = throughput_score(&fast, "h264") / 2.0;
        let idle_score = throughput_score(&idle, "h264");
        assert!(idle_score > fast_loaded);
    }

    #[test]
    fn hardware_analysis_arguments_keep_devices_separate() {
        let args = analysis_input_args(&AnalysisDevice {
            id: "nvidia-1".into(),
            name: "GPU 1".into(),
            vendor: "NVIDIA".into(),
            index: 1,
        });
        assert_eq!(args, ["-hwaccel", "cuda", "-hwaccel_device", "1"]);
        assert_eq!(
            analysis_input_args(&AnalysisDevice {
                id: "intel-0".into(),
                name: "Intel".into(),
                vendor: "Intel".into(),
                index: 0,
            }),
            ["-hwaccel", "qsv", "-hwaccel_device", "0"]
        );
        assert_eq!(
            analysis_input_args(&AnalysisDevice {
                id: "amd-0".into(),
                name: "AMD".into(),
                vendor: "AMD".into(),
                index: 0,
            }),
            ["-hwaccel", "d3d11va", "-hwaccel_device", "0"]
        );
    }

    #[test]
    fn vendor_detection_and_codec_paths_cover_nvidia_intel_and_amd() {
        for (name, vendor, encoder) in [
            ("NVIDIA GeForce RTX", "NVIDIA", "hevc_nvenc"),
            ("Intel Arc Graphics", "Intel", "hevc_qsv"),
            ("AMD Radeon Graphics", "AMD", "hevc_amf"),
        ] {
            let controller = WindowsVideoController {
                name: name.into(),
                pnp_device_id: String::new(),
                adapter_compatibility: String::new(),
            };
            assert_eq!(vendor_from(&controller), Some(vendor));
            assert_eq!(encoder_for(vendor, "hevc"), encoder);
        }
    }

    #[test]
    fn inventory_keeps_detected_devices_when_runtime_initialization_fails() {
        let ffmpeg =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/tools/ffmpeg/ffmpeg.exe");
        if !ffmpeg.is_file() {
            return;
        }
        let detected = physical_controllers();
        let inventory = build_inventory(&ffmpeg);
        assert!(inventory.devices.iter().any(|device| device.id == "cpu-0"));
        for (controller, _, _) in detected {
            assert!(
                inventory
                    .devices
                    .iter()
                    .any(|device| device.name == controller.name)
            );
        }
        assert!(inventory.devices.iter().all(|device| {
            device.capabilities.iter().all(|capability| {
                matches!(
                    capability.encode_status.as_str(),
                    "ready" | "failed" | "available" | "unavailable"
                )
            })
        }));
    }
}
