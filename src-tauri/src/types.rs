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
    pub duration: f64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub fps: Option<f64>,
    pub bitrate: Option<u64>,
    pub rotation: Option<i32>,
    pub container: Option<String>,
    pub audio_streams: Vec<AudioStream>,
    pub size: u64,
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
