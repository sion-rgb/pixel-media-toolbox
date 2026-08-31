use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRequest {
    pub job_id: String,
    pub action: String,
    pub inputs: Vec<String>,
    pub output: Option<String>,
    #[serde(default)]
    pub options: Value,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobResult {
    pub job_id: String,
    pub output: String,
    pub original_bytes: u64,
    pub result_bytes: u64,
    pub duration_ms: u128,
    pub details: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressPayload {
    pub job_id: String,
    pub percent: f64,
    pub processed_seconds: f64,
    pub eta_seconds: Option<u64>,
    pub filename: String,
    pub phase: String,
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub speed_bytes: Option<f64>,
    pub indeterminate: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub path: String,
    pub media_type: String,
    pub duration: f64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub fps: Option<f64>,
    pub bitrate: Option<u64>,
    pub rotation: Option<i32>,
    pub container: Option<String>,
    pub profile: Option<String>,
    pub pixel_format: Option<String>,
    pub bit_depth: Option<u8>,
    pub color_primaries: Option<String>,
    pub color_transfer: Option<String>,
    pub color_space: Option<String>,
    pub hdr_kind: Option<String>,
    pub is_hdr: bool,
    pub has_alpha: bool,
    pub is_animated: bool,
    pub frame_count: Option<u64>,
    pub metadata_count: usize,
    pub audio_streams: Vec<AudioStream>,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CacheStatus {
    pub bytes: u64,
    pub files: usize,
    pub media_entries: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioStream {
    pub index: u32,
    pub codec: String,
    pub channels: Option<u32>,
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolStatus {
    pub ffmpeg: Option<String>,
    pub ffprobe: Option<String>,
    pub exiftool: Option<String>,
    pub yt_dlp: Option<String>,
    pub deno: Option<String>,
    pub qpdf: Option<String>,
    pub pdfium: Option<String>,
    pub hardware_encoders: Vec<String>,
    pub hardware_capabilities: Vec<HardwareCapability>,
    pub hardware_decoders: Vec<String>,
    pub hardware_devices: Vec<HardwareDevice>,
    pub scheduler: HardwareSchedulerStatus,
    pub media_encoders: Vec<String>,
    pub media_muxers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareCapability {
    pub id: String,
    pub label: String,
    pub vendor: String,
    pub codec: String,
    pub usable: bool,
    pub device_id: String,
    pub encoder_available: bool,
    pub initialization_status: String,
    pub probe_ms: Option<u128>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareCodecCapability {
    pub codec: String,
    pub decoder: String,
    pub decode_hardware_support: String,
    pub decode_component_available: bool,
    pub decode_status: String,
    pub decode_detail: String,
    pub encoder: String,
    pub encode_hardware_support: String,
    pub encoder_available: bool,
    pub encode_status: String,
    pub encode_detail: String,
    pub probe_ms: Option<u128>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInterfaceStatus {
    pub name: String,
    pub component_available: bool,
    pub runtime_status: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareDevice {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub kind: String,
    pub index: usize,
    pub selection_supported: bool,
    pub status: String,
    pub current_role: String,
    pub running_jobs: usize,
    pub capacity: usize,
    pub driver_version: Option<String>,
    pub interfaces: Vec<HardwareInterfaceStatus>,
    pub capabilities: Vec<HardwareCodecCapability>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareAssignment {
    pub job_id: String,
    pub device_id: String,
    pub device_name: String,
    pub codec: String,
    pub task_type: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HardwareSchedulerStatus {
    pub mode: String,
    pub available_slots: usize,
    pub busy_assignments: usize,
    pub assignments: Vec<HardwareAssignment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MontageClip {
    pub id: String,
    pub source: String,
    pub kind: String,
    pub order: usize,
    pub duration: f64,
    pub source_in: f64,
    pub source_out: f64,
    #[serde(default)]
    pub source_duration: f64,
    #[serde(default)]
    pub timeline_start: f64,
    #[serde(default)]
    pub timeline_duration: f64,
    #[serde(default)]
    pub source_start: f64,
    #[serde(default)]
    pub source_media_duration: f64,
    #[serde(default = "default_montage_speed")]
    pub speed: f64,
    #[serde(default)]
    pub volume: f64,
    #[serde(default)]
    pub audio_fade_in: f64,
    #[serde(default)]
    pub audio_fade_out: f64,
    #[serde(default)]
    pub fit: Option<String>,
    #[serde(default)]
    pub crop_x: f64,
    #[serde(default)]
    pub crop_y: f64,
    #[serde(default = "default_crop_scale")]
    pub crop_scale: f64,
    #[serde(default = "default_montage_motion")]
    pub motion: String,
    pub transition: String,
    #[serde(default)]
    pub transition_duration: f64,
    pub locked: bool,
    pub score: f64,
    pub thumbnail_path: Option<String>,
    #[serde(default)]
    pub suggested_ins: Vec<f64>,
    pub reason: String,
}

fn default_crop_scale() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditTextClip {
    pub id: String,
    pub start: f64,
    pub duration: f64,
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub font_family: String,
    pub font_size: f64,
    pub bold: bool,
    pub italic: bool,
    pub align: String,
    pub color: String,
    pub opacity: f64,
    pub outline: f64,
    pub shadow: f64,
    pub background: bool,
    pub animation: String,
    pub fade_in: f64,
    pub fade_out: f64,
}

fn default_montage_speed() -> f64 {
    1.0
}

fn default_montage_motion() -> String {
    "auto".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnergyPoint {
    pub time: f64,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MusicAnalysis {
    pub duration: f64,
    pub bpm: f64,
    pub beats: Vec<f64>,
    pub strong_beats: Vec<f64>,
    pub energy: Vec<EnergyPoint>,
    #[serde(default)]
    pub quiet_sections: Vec<TimeRange>,
    #[serde(default)]
    pub high_energy_regions: Vec<TimeRange>,
    #[serde(default)]
    pub energy_changes: Vec<f64>,
    #[serde(default)]
    pub sections: Vec<f64>,
    #[serde(default)]
    pub ending_start: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeRange {
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MontageAnalysisRequest {
    pub media: Vec<String>,
    pub music: Vec<String>,
    pub target_duration: f64,
    pub style: String,
    #[serde(default)]
    pub locked_clips: Vec<MontageClip>,
    #[serde(default)]
    pub ffmpeg_path: String,
    #[serde(default)]
    pub ffprobe_path: String,
    #[serde(default = "default_hardware_acceleration")]
    pub hardware_acceleration: String,
}

fn default_hardware_acceleration() -> String {
    "auto".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MontageAnalysisResult {
    pub music: MusicAnalysis,
    pub timeline: Vec<MontageClip>,
    pub analyzed_media: usize,
    pub rejected_media: usize,
    pub cache_hits: usize,
    pub target_duration: f64,
    pub estimated_duration: f64,
    pub concurrency: usize,
    pub hardware_roles: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub output_folder: String,
    pub language: String,
    pub theme: String,
    pub ui_sounds: bool,
    pub bgm: bool,
    pub bgm_track: String,
    pub volume: f64,
    pub hardware_acceleration: String,
    pub advanced_mode: bool,
    pub reduced_motion: bool,
    pub ui_scale: f64,
    pub ffmpeg_path: String,
    pub ffprobe_path: String,
    pub exiftool_path: String,
    pub yt_dlp_path: String,
    pub qpdf_path: String,
    pub pdfium_path: String,
    pub assistant_enabled: bool,
    pub assistant_animations: bool,
    pub download_notice_dismissed: bool,
    pub font_size: f64,
    pub animations: bool,
    pub sfx_volume: f64,
    pub assistant_sounds: bool,
    pub assistant_display: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            output_folder: String::new(),
            language: "zh-TW".into(),
            theme: "pixel-dark".into(),
            ui_sounds: true,
            bgm: false,
            bgm_track: "pixel-office".into(),
            volume: 0.25,
            hardware_acceleration: "auto".into(),
            advanced_mode: false,
            reduced_motion: false,
            ui_scale: 1.0,
            ffmpeg_path: String::new(),
            ffprobe_path: String::new(),
            exiftool_path: String::new(),
            yt_dlp_path: String::new(),
            qpdf_path: String::new(),
            pdfium_path: String::new(),
            assistant_enabled: true,
            assistant_animations: true,
            download_notice_dismissed: false,
            font_size: 1.0,
            animations: true,
            sfx_volume: 0.35,
            assistant_sounds: true,
            assistant_display: "docked".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DownloadFormat {
    pub format_id: String,
    pub label: String,
    pub extension: String,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub height: Option<u64>,
    pub bitrate: Option<f64>,
    pub file_size: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DownloadEntry {
    pub index: usize,
    pub id: String,
    pub title: String,
    pub webpage_url: String,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DownloadInfo {
    pub id: String,
    pub title: String,
    pub platform: String,
    pub uploader: Option<String>,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
    pub webpage_url: String,
    pub is_playlist: bool,
    pub entries: Vec<DownloadEntry>,
    pub formats: Vec<DownloadFormat>,
    pub subtitle_languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DownloaderUpdateStatus {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub managed_binary: bool,
    pub verified: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PdfInfo {
    pub path: String,
    pub pages: usize,
    pub size: u64,
    pub encrypted: bool,
    pub password_required: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateItem {
    pub path: String,
    pub size: u64,
    pub exact_hash: String,
    pub perceptual_hash: Option<String>,
    pub group: usize,
    pub similarity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: i64,
    pub input_path: String,
    pub action: String,
    pub output_path: String,
    pub created_at: String,
    pub status: String,
    pub duration_ms: i64,
    pub original_bytes: i64,
    pub result_bytes: i64,
    pub settings_json: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebScanRequest {
    pub kind: String,
    pub url: String,
    #[serde(default = "default_pages")]
    pub max_pages: usize,
    #[serde(default = "default_links")]
    pub max_links: usize,
}

fn default_pages() -> usize {
    10
}
fn default_links() -> usize {
    100
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebScanResult {
    pub kind: String,
    pub source_url: String,
    pub summary: Value,
    pub rows: Vec<Value>,
}
