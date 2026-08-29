import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type {
  AppSettings,
  CacheStatus,
  DownloadInfo,
  DownloaderUpdateStatus,
  DuplicateItem,
  EditProject,
  HistoryItem,
  JobResult,
  MediaInfo,
  MontageAnalysisResult,
  MontageClip,
  PaletteColor,
  PdfInfo,
  RecentProject,
  ToolStatus,
  WebScanResult,
} from "../types";

export async function chooseFiles(multiple = true): Promise<string[]> {
  const selected = await open({ multiple, directory: false });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function chooseProject(): Promise<string | undefined> {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{ name: "Pixel Media Toolbox Project", extensions: ["pmtproject"] }],
  });
  return typeof selected === "string" ? selected : undefined;
}

export async function chooseFolder(): Promise<string | undefined> {
  const selected = await open({ multiple: false, directory: true });
  return typeof selected === "string" ? selected : undefined;
}

export async function chooseSave(
  defaultPath: string,
  filters?: { name: string; extensions: string[] }[],
): Promise<string | undefined> {
  return (await save({ defaultPath, filters })) ?? undefined;
}

export const suggestOutput = (
  input: string,
  suffix: string,
  extension: string,
  folder?: string,
) =>
  invoke<string>("suggest_output", {
    input,
    suffix,
    extension,
    folder: folder || null,
  });
export const suggestNamedOutput = (
  name: string,
  suffix: string,
  extension: string,
  folder?: string,
) =>
  invoke<string>("suggest_named_output", {
    name,
    suffix,
    extension,
    folder: folder || null,
  });

export const runJob = (request: {
  jobId: string;
  action: string;
  inputs: string[];
  output: string;
  options: Record<string, unknown>;
}) => invoke<JobResult>("process_media_job", { request });

export const cancelJob = (jobId: string) =>
  invoke<boolean>("cancel_job", { jobId });
export const inspectMedia = (path: string, ffprobePath = "") =>
  invoke<MediaInfo>("inspect_media", {
    path,
    ffprobePath: ffprobePath || null,
  });
export const detectTools = (refresh = false) =>
  invoke<ToolStatus>("detect_tools", { refresh });
export const getCacheStatus = () => invoke<CacheStatus>("cache_status");
export const clearAppCache = () => invoke<CacheStatus>("clear_cache");
export const analyzeSmartMontage = (request: {
  media: string[];
  music: string[];
  targetDuration: number;
  style: string;
  lockedClips: MontageClip[];
  ffmpegPath?: string;
  ffprobePath?: string;
  hardwareAcceleration?: string;
}) => invoke<MontageAnalysisResult>("analyze_smart_montage", { request });
export const saveEditProject = (path: string, project: EditProject) =>
  invoke<string>("save_edit_project", { path, project });
export const loadEditProject = (path: string) =>
  invoke<EditProject>("load_edit_project", { path });
export const autosaveEditProject = (project: EditProject) =>
  invoke<string>("autosave_edit_project", { project });
export const recoverEditProject = () =>
  invoke<EditProject | null>("recover_edit_project");
export const clearEditRecovery = () => invoke<void>("clear_edit_recovery");
export const listRecentProjects = () => invoke<RecentProject[]>("list_recent_projects");
export const missingProjectMedia = (paths: string[]) =>
  invoke<string[]>("missing_project_media", { paths });
export const generatePreviewProxy = (path: string, quality: string, ffmpegPath = "") =>
  invoke<string>("generate_preview_proxy", { path, quality, ffmpegPath: ffmpegPath || null });
export const generatePreviewThumbnail = (path: string, ffmpegPath = "") =>
  invoke<string>("generate_preview_thumbnail", { path, ffmpegPath: ffmpegPath || null });
export const generatePreviewAudio = (path: string, ffmpegPath = "") =>
  invoke<string>("generate_preview_audio", { path, ffmpegPath: ffmpegPath || null });
export const readMetadata = (path: string, exiftoolPath = "") =>
  invoke<Record<string, unknown>>("read_metadata", {
    path,
    exiftoolPath: exiftoolPath || null,
  });
export const extractPalette = (path: string, count = 6) =>
  invoke<PaletteColor[]>("extract_palette", { path, count });
export const exportPalette = (colors: PaletteColor[], output: string) =>
  invoke<string>("export_palette", { colors, output });
export const exportSafeArea = (preset: string, output: string) =>
  invoke<string>("export_safe_area", { preset, output });
export const scanWebsite = (
  kind: string,
  url: string,
  maxPages = 10,
  maxLinks = 100,
) =>
  invoke<WebScanResult>("scan_website", {
    request: { kind, url, maxPages, maxLinks },
  });
export const analyzeDownload = (url: string, ytDlpPath = "") =>
  invoke<DownloadInfo>("analyze_download", {
    url,
    ytDlpPath: ytDlpPath || null,
  });
export const checkDownloaderUpdate = (ytDlpPath = "") =>
  invoke<DownloaderUpdateStatus>("check_downloader_update", {
    ytDlpPath: ytDlpPath || null,
  });
export const updateDownloader = () =>
  invoke<DownloaderUpdateStatus>("update_downloader");
export const inspectPdf = (path: string, password = "", qpdfPath = "") =>
  invoke<PdfInfo>("inspect_pdf", {
    path,
    password: password || null,
    qpdfPath: qpdfPath || null,
  });
export const renderPdfPreview = (
  path: string,
  page: number,
  width = 260,
  password = "",
  pdfiumPath = "",
) =>
  invoke<string>("render_pdf_preview", {
    path,
    page,
    width,
    password: password || null,
    pdfiumPath: pdfiumPath || null,
  });
export const loadSettings = () => invoke<AppSettings>("load_settings");
export const saveSettings = (settings: AppSettings) =>
  invoke<void>("save_settings", { settings });
export const getHistory = () => invoke<HistoryItem[]>("get_history");
export const clearHistory = () => invoke<void>("clear_history");
export const addHistory = (item: HistoryItem) =>
  invoke<number>("add_history", { item });
export const analyzeDuplicates = (paths: string[]) =>
  invoke<DuplicateItem[]>("analyze_duplicates", { paths });
export const moveDuplicate = (path: string, folder: string) =>
  invoke<string>("move_duplicate", { path, folder });
export const deleteDuplicate = (path: string) =>
  invoke<void>("delete_duplicate", { path });
export const listWatchFiles = (folder: string) =>
  invoke<string[]>("list_watch_files", { folder });
