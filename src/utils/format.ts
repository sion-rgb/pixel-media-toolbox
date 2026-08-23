export function fileName(path: string): string { return path.split(/[\\/]/).pop() || path; }
export function extensionOf(path: string): string { const match = fileName(path).match(/\.([^.]+)$/); return match?.[1]?.toLowerCase() ?? ""; }
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"]; const index = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), units.length - 1);
  return `${(bytes / 1024 ** index).toFixed(index > 1 ? 1 : 0)} ${units[index]}`;
}
export function formatTime(seconds?: number): string {
  if (seconds == null || !Number.isFinite(seconds)) return "--:--";
  const total = Math.max(0, Math.round(seconds)); const h = Math.floor(total / 3600); const m = Math.floor((total % 3600) / 60); const s = total % 60;
  return h ? `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}` : `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}
export function savedPercent(original: number, result: number): number { return original > 0 ? Math.max(0, Math.round((1 - result / original) * 100)) : 0; }
