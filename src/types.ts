export type Locale = "zh-TW" | "en" | "ja";
export type NavId =
  | "home"
  | "convert"
  | "edit"
  | "download"
  | "video"
  | "image"
  | "audio"
  | "document"
  | "subtitle"
  | "design"
  | "web"
  | "workflow"
  | "recent"
  | "settings"
  | "about";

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
  ytDlpPath: string;
  qpdfPath: string;
  pdfiumPath: string;
  assistantEnabled: boolean;
  assistantAnimations: boolean;
  downloadNoticeDismissed: boolean;
  fontSize: number;
  animations: boolean;
  sfxVolume: number;
  assistantSounds: boolean;
  assistantDisplay: "docked" | "collapsed" | "hidden";
}

export const defaultSettings: AppSettings = {
  outputFolder: "",
  language: "zh-TW",
  theme: "pixel-dark",
  uiSounds: true,
  bgm: false,
  bgmTrack: "pixel-office",
  volume: 0.25,
  hardwareAcceleration: "auto",
  advancedMode: false,
  reducedMotion: false,
  uiScale: 1,
  ffmpegPath: "",
  ffprobePath: "",
  exiftoolPath: "",
  ytDlpPath: "",
  qpdfPath: "",
  pdfiumPath: "",
  assistantEnabled: true,
  assistantAnimations: true,
  downloadNoticeDismissed: false,
  fontSize: 1,
  animations: true,
  sfxVolume: 0.35,
  assistantSounds: true,
  assistantDisplay: "docked",
};

export interface RecipeStep {
  id: string;
  action: string;
  label: string;
  options: Record<string, string | number | boolean>;
}
export interface Recipe {
  id: string;
  name: string;
  description?: string;
  builtIn?: boolean;
  steps: RecipeStep[];
}
export interface WatchFolderRule {
  id: string;
  folder: string;
  recipeId: string;
  enabled: boolean;
  processed: string[];
}
export interface DuplicateItem {
  path: string;
  size: number;
  exactHash: string;
  perceptualHash?: string;
  group: number;
  similarity: "exact" | "visual";
}
export interface SubtitleQcIssue {
  kind: string;
  cue: number;
  message: string;
  severity: "warning" | "error";
}

export interface JobResult {
  jobId: string;
  output: string;
  originalBytes: number;
  resultBytes: number;
  durationMs: number;
  details: string;
}

export type JobStatus =
  | "waiting"
  | "processing"
  | "done"
  | "error"
  | "cancelled";
export interface QueueJob {
  id: string;
  action: string;
  title: string;
  inputs: string[];
  output: string;
  options: Record<string, unknown>;
  status: JobStatus;
  progress: number;
  etaSeconds?: number;
  error?: string;
  result?: JobResult;
  phase?: string;
  downloadedBytes?: number;
  totalBytes?: number;
  speedBytes?: number;
  indeterminate?: boolean;
}

export interface HistoryItem {
  id: number;
  inputPath: string;
  action: string;
  outputPath: string;
  createdAt: string;
  status: string;
  durationMs: number;
  originalBytes: number;
  resultBytes: number;
  settingsJson: string;
}

export interface MediaInfo {
  path: string;
  mediaType: "video" | "audio" | "image" | "animation" | "unknown";
  duration: number;
  width?: number;
  height?: number;
  videoCodec?: string;
  audioCodec?: string;
  fps?: number;
  bitrate?: number;
  rotation?: number;
  container?: string;
  size: number;
  profile?: string;
  pixelFormat?: string;
  bitDepth?: number;
  colorPrimaries?: string;
  colorTransfer?: string;
  colorSpace?: string;
  hdrKind?: string;
  isHdr: boolean;
  hasAlpha: boolean;
  isAnimated: boolean;
  frameCount?: number;
  metadataCount: number;
  audioStreams: {
    index: number;
    codec: string;
    channels?: number;
    language?: string;
  }[];
}

export interface CacheStatus {
  bytes: number;
  files: number;
  mediaEntries: number;
}

export interface ToolStatus {
  ffmpeg?: string;
  ffprobe?: string;
  exiftool?: string;
  ytDlp?: string;
  deno?: string;
  qpdf?: string;
  pdfium?: string;
  hardwareEncoders: string[];
  hardwareCapabilities: HardwareCapability[];
  hardwareDecoders: string[];
  hardwareDevices: HardwareDevice[];
  scheduler: HardwareSchedulerStatus;
  mediaEncoders: string[];
  mediaMuxers: string[];
}
export interface HardwareCapability {
  id: string;
  label: string;
  vendor: string;
  codec: string;
  usable: boolean;
  deviceId: string;
  encoderAvailable: boolean;
  initializationStatus: "ready" | "failed" | "available" | "unavailable";
  probeMs?: number;
}
export interface HardwareCodecCapability {
  codec: string;
  decoder: string;
  decodeHardwareSupport: "supported" | "unsupported" | "unknown" | "not-applicable";
  decodeComponentAvailable: boolean;
  decodeStatus: "ready" | "available" | "failed" | "unavailable";
  decodeDetail: string;
  encoder: string;
  encodeHardwareSupport: "supported" | "unsupported" | "unknown" | "not-applicable";
  encoderAvailable: boolean;
  encodeStatus: "ready" | "available" | "failed" | "unavailable";
  encodeDetail: string;
  probeMs?: number;
}
export interface HardwareInterfaceStatus {
  name: string;
  componentAvailable: boolean;
  runtimeStatus: "ready" | "available" | "failed" | "unavailable";
  detail: string;
}
export interface HardwareDevice {
  id: string;
  name: string;
  vendor: "NVIDIA" | "Intel" | "AMD" | "CPU" | string;
  kind: "gpu" | "cpu";
  index: number;
  selectionSupported: boolean;
  status: "ready" | "detected";
  currentRole: string;
  runningJobs: number;
  capacity: number;
  driverVersion?: string;
  interfaces: HardwareInterfaceStatus[];
  capabilities: HardwareCodecCapability[];
}
export interface HardwareAssignment {
  jobId: string;
  deviceId: string;
  deviceName: string;
  codec: string;
  taskType: string;
  role: string;
}
export interface HardwareSchedulerStatus {
  mode: string;
  availableSlots: number;
  busyAssignments: number;
  assignments: HardwareAssignment[];
}
export interface MontageClip {
  id: string;
  source: string;
  kind: "photo" | "video";
  order: number;
  duration: number;
  sourceIn: number;
  sourceOut: number;
  sourceDuration: number;
  /** Canonical v2 timeline position. Legacy duration/sourceIn/sourceOut remain serialized for engine compatibility. */
  timelineStart: number;
  timelineDuration: number;
  sourceStart: number;
  sourceMediaDuration: number;
  speed: number;
  volume: number;
  audioFadeIn?: number;
  audioFadeOut?: number;
  fit?: "fit" | "fill" | "blur";
  cropX?: number;
  cropY?: number;
  cropScale?: number;
  motion: "auto" | "zoom-in" | "zoom-out" | "pan-left" | "pan-right" | "still";
  transition: "cut" | "fade" | "crossfade" | "dissolve" | "slide";
  transitionDuration: number;
  locked: boolean;
  score: number;
  thumbnailPath?: string;
  suggestedIns: number[];
  reason: string;
}

export interface MusicClip {
  id: string;
  source: string;
  timelineStart: number;
  timelineDuration: number;
  sourceStart: number;
  sourceDuration: number;
  volume: number;
  fadeIn: number;
  fadeOut: number;
}

export interface EditTextClip {
  id: string;
  start: number;
  duration: number;
  text: string;
  x: number;
  y: number;
  fontFamily: string;
  fontSize: number;
  bold: boolean;
  italic: boolean;
  align: "left" | "center" | "right";
  color: string;
  opacity: number;
  outline: number;
  shadow: number;
  background: boolean;
  animation: "none" | "fade" | "slide" | "pop";
  fadeIn: number;
  fadeOut: number;
}

export interface EditProject {
  format: "pixel-media-toolbox-edit-project";
  version: 2;
  name: string;
  createdAt: string;
  updatedAt: string;
  projectPath?: string;
  mode: "manual" | "auto";
  aspectRatio: "16:9" | "9:16" | "1:1";
  outputSize: string;
  previewQuality: "auto" | "low" | "medium" | "high";
  mediaBin: string[];
  visualTrack: MontageClip[];
  textTrack: EditTextClip[];
  musicTrack: MusicClip[];
  autoDucking: boolean;
  safeArea: boolean;
  style: string;
  targetDuration: number;
  locks: string[];
  exportSettings: {
    quality: string;
    fit: string;
    hdrMode: string;
  };
  autoEditState?: MontageAnalysisResult;
}

export interface RecentProject {
  path: string;
  name: string;
  updatedAt: string;
}
export interface EnergyPoint {
  time: number;
  value: number;
}
export interface MusicAnalysis {
  duration: number;
  bpm: number;
  beats: number[];
  strongBeats: number[];
  energy: EnergyPoint[];
  quietSections: Array<{ start: number; end: number }>;
  highEnergyRegions: Array<{ start: number; end: number }>;
  energyChanges: number[];
  sections: number[];
  endingStart: number;
}
export interface MontageAnalysisResult {
  music: MusicAnalysis;
  timeline: MontageClip[];
  analyzedMedia: number;
  rejectedMedia: number;
  cacheHits: number;
  targetDuration: number;
  estimatedDuration: number;
  concurrency: number;
  hardwareRoles: string[];
}
export interface PaletteColor {
  hex: string;
  rgb: [number, number, number];
  population: number;
}
export interface WebScanResult {
  kind: string;
  sourceUrl: string;
  summary: Record<string, unknown>;
  rows: Record<string, unknown>[];
}

export interface DownloadFormat {
  formatId: string;
  label: string;
  extension: string;
  videoCodec?: string;
  audioCodec?: string;
  height?: number;
  bitrate?: number;
  fileSize?: number;
}
export interface DownloadEntry {
  index: number;
  id: string;
  title: string;
  webpageUrl: string;
  duration?: number;
  thumbnail?: string;
}
export interface DownloadInfo {
  id: string;
  title: string;
  platform: string;
  uploader?: string;
  duration?: number;
  thumbnail?: string;
  webpageUrl: string;
  isPlaylist: boolean;
  entries: DownloadEntry[];
  formats: DownloadFormat[];
  subtitleLanguages: string[];
}
export interface DownloaderUpdateStatus {
  currentVersion: string;
  latestVersion: string;
  updateAvailable: boolean;
  managedBinary: boolean;
  verified: boolean;
  message: string;
}
export interface PdfInfo {
  path: string;
  pages: number;
  size: number;
  encrypted: boolean;
  passwordRequired: boolean;
}
