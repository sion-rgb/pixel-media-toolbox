export type NavId = "home" | "video" | "image" | "audio" | "subtitle" | "design" | "web" | "recent" | "settings" | "about";

export interface ToolDefinition {
  id: string;
  category: Exclude<NavId, "home" | "recent" | "settings" | "about">;
  title: string;
  description: string;
  icon: string;
  accepts: string[];
  batch?: boolean;
  multiRequired?: boolean;
}

export interface AppSettings {
  outputFolder: string;
  language: string;
  theme: string;
  uiSounds: boolean;
  bgm: boolean;
  bgmTrack: string;
  volume: number;
  hardwareAcceleration: string;
  advancedMode: boolean;
  reducedMotion: boolean;
  uiScale: number;
  ffmpegPath: string;
  ffprobePath: string;
  exiftoolPath: string;
}

export const defaultSettings: AppSettings = {
  outputFolder: "", language: "English", theme: "pixel-dark", uiSounds: true, bgm: false,
  bgmTrack: "pixel-office", volume: 0.25, hardwareAcceleration: "auto", advancedMode: false,
  reducedMotion: false, uiScale: 1, ffmpegPath: "", ffprobePath: "", exiftoolPath: "",
};

export interface JobResult {
  jobId: string; output: string; originalBytes: number; resultBytes: number; durationMs: number; details: string;
}

export type JobStatus = "waiting" | "processing" | "done" | "error" | "cancelled";
export interface QueueJob {
  id: string; action: string; title: string; inputs: string[]; output: string; options: Record<string, unknown>;
  status: JobStatus; progress: number; etaSeconds?: number; error?: string; result?: JobResult;
}

export interface HistoryItem {
  id: number; inputPath: string; action: string; outputPath: string; createdAt: string; status: string;
  durationMs: number; originalBytes: number; resultBytes: number; settingsJson: string;
}

export interface MediaInfo {
  path: string; duration: number; width?: number; height?: number; videoCodec?: string; audioCodec?: string;
  fps?: number; bitrate?: number; rotation?: number; container?: string; size: number;
  audioStreams: { index: number; codec: string; channels?: number; language?: string }[];
}

export interface ToolStatus { ffmpeg?: string; ffprobe?: string; exiftool?: string; hardwareEncoders: string[]; }
export interface PaletteColor { hex: string; rgb: [number, number, number]; population: number; }
export interface WebScanResult { kind: string; sourceUrl: string; summary: Record<string, unknown>; rows: Record<string, unknown>[]; }
