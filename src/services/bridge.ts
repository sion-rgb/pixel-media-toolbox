import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { AppSettings, HistoryItem, JobResult, MediaInfo, PaletteColor, ToolStatus, WebScanResult } from "../types";

export async function chooseFiles(multiple = true): Promise<string[]> {
  const selected = await open({ multiple, directory: false });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function chooseFolder(): Promise<string | undefined> {
  const selected = await open({ multiple: false, directory: true });
  return typeof selected === "string" ? selected : undefined;
}

export async function chooseSave(defaultPath: string, filters?: { name: string; extensions: string[] }[]): Promise<string | undefined> {
  return (await save({ defaultPath, filters })) ?? undefined;
}

export const suggestOutput = (input: string, suffix: string, extension: string, folder?: string) =>
  invoke<string>("suggest_output", { input, suffix, extension, folder: folder || null });

export const runJob = (request: { jobId: string; action: string; inputs: string[]; output: string; options: Record<string, unknown> }) =>
  invoke<JobResult>("process_media_job", { request });

export const cancelJob = (jobId: string) => invoke<boolean>("cancel_job", { jobId });
export const inspectMedia = (path: string, ffprobePath = "") => invoke<MediaInfo>("inspect_media", { path, ffprobePath: ffprobePath || null });
export const detectTools = () => invoke<ToolStatus>("detect_tools");
export const readMetadata = (path: string, exiftoolPath = "") => invoke<Record<string, unknown>>("read_metadata", { path, exiftoolPath: exiftoolPath || null });
export const extractPalette = (path: string, count = 6) => invoke<PaletteColor[]>("extract_palette", { path, count });
export const exportPalette = (colors: PaletteColor[], output: string) => invoke<string>("export_palette", { colors, output });
export const exportSafeArea = (preset: string, output: string) => invoke<string>("export_safe_area", { preset, output });
export const scanWebsite = (kind: string, url: string, maxPages = 10, maxLinks = 100) => invoke<WebScanResult>("scan_website", { request: { kind, url, maxPages, maxLinks } });
export const loadSettings = () => invoke<AppSettings>("load_settings");
export const saveSettings = (settings: AppSettings) => invoke<void>("save_settings", { settings });
export const getHistory = () => invoke<HistoryItem[]>("get_history");
export const clearHistory = () => invoke<void>("clear_history");
export const addHistory = (item: HistoryItem) => invoke<number>("add_history", { item });
