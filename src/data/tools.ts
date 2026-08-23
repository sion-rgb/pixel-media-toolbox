import type { NavId, ToolDefinition } from "../types";

export const navItems: { id: NavId; label: string; icon: string }[] = [
  { id: "home", label: "HOME", icon: "⌂" }, { id: "download", label: "DOWNLOAD", icon: "↓" },
  { id: "video", label: "VIDEO", icon: "▶" },
  { id: "image", label: "IMAGE", icon: "▧" }, { id: "audio", label: "AUDIO", icon: "♫" },
  { id: "pdf", label: "PDF", icon: "PDF" },
  { id: "subtitle", label: "SUBTITLE", icon: "▤" }, { id: "design", label: "DESIGN", icon: "✦" },
  { id: "web", label: "WEB", icon: "◎" }, { id: "recent", label: "RECENT", icon: "↺" },
  { id: "settings", label: "SETTINGS", icon: "⚙" }, { id: "about", label: "ABOUT", icon: "i" },
];

export const categoryCopy: Record<string, { title: string; subtitle: string; icon: string }> = {
  download: { title: "WEB MEDIA DOWNLOAD", subtitle: "Analyze public media links, choose exactly what to save, and follow real transfer progress.", icon: "↓" },
  video: { title: "VIDEO TOOLS", subtitle: "Convert, compress and reshape video without codec homework.", icon: "▶" },
  image: { title: "IMAGE TOOLS", subtitle: "Batch-ready image essentials for everyday production.", icon: "▧" },
  audio: { title: "AUDIO TOOLS", subtitle: "Clean conversion, normalization and quick edits.", icon: "♫" },
  pdf: { title: "PDF TOOLBOX", subtitle: "Merge, compress, split, reorder and convert documents locally.", icon: "PDF" },
  subtitle: { title: "SUBTITLE TOOLS", subtitle: "Real cue parsing, timing fixes and language conversion.", icon: "▤" },
  design: { title: "DESIGN TOOLS", subtitle: "Practical social, color and SVG helpers.", icon: "✦" },
  web: { title: "WEB TOOLS", subtitle: "Safe, rate-limited audits for site essentials.", icon: "◎" },
};

export const tools: ToolDefinition[] = [
  { id: "download.media", category: "download", title: "WEB MEDIA DOWNLOAD", description: "Analyze and save public media you have permission to download.", icon: "↓", accepts: [] },
  { id: "video.convert", category: "video", title: "CONVERT", description: "Change video format with sensible defaults.", icon: "⇄", accepts: ["video"], batch: true },
  { id: "video.compress", category: "video", title: "COMPRESS", description: "Make files smaller and see exactly what you saved.", icon: "▥", accepts: ["video"], batch: true },
  { id: "video.resize", category: "video", title: "RESIZE", description: "4K to social ratios, always preserving proportions.", icon: "↗", accepts: ["video"], batch: true },
  { id: "video.extract_audio", category: "video", title: "EXTRACT AUDIO", description: "Pull a clean audio file from any video.", icon: "♫", accepts: ["video"], batch: true },
  { id: "video.extract_frames", category: "video", title: "EXTRACT FRAMES", description: "Capture one moment or a timed image sequence.", icon: "▦", accepts: ["video"], batch: true },
  { id: "video.merge", category: "video", title: "MERGE", description: "Reorder clips, then join compatible streams safely.", icon: "⊕", accepts: ["video"], multiRequired: true },
  { id: "image.convert", category: "image", title: "CONVERT", description: "JPG, PNG, WebP, AVIF, TIFF, BMP and GIF.", icon: "⇄", accepts: ["image"], batch: true },
  { id: "image.compress", category: "image", title: "COMPRESS", description: "Shrink a whole image batch in one pass.", icon: "▥", accepts: ["image"], batch: true },
  { id: "image.resize", category: "image", title: "RESIZE", description: "Resize by long edge, width, height or exact size.", icon: "↗", accepts: ["image"], batch: true },
  { id: "image.crop", category: "image", title: "CROP", description: "Quick, precise crops with a visual preview.", icon: "⌗", accepts: ["image"] },
  { id: "image.webp_avif", category: "image", title: "WEBP / AVIF", description: "Purpose-built web image conversion.", icon: "W", accepts: ["image"], batch: true },
  { id: "image.metadata", category: "image", title: "METADATA", description: "Inspect EXIF and remove sensitive fields safely.", icon: "i", accepts: ["image"] },
  { id: "audio.convert", category: "audio", title: "CONVERT", description: "MP3, WAV, AAC, FLAC, OGG and M4A.", icon: "⇄", accepts: ["audio"], batch: true },
  { id: "audio.normalize", category: "audio", title: "NORMALIZE", description: "Even out loudness with EBU loudnorm.", icon: "≋", accepts: ["audio"], batch: true },
  { id: "audio.trim", category: "audio", title: "TRIM", description: "Set start and end points, preview, export.", icon: "✂", accepts: ["audio"] },
  { id: "audio.extract", category: "audio", title: "EXTRACT", description: "Choose a track or use the primary stream.", icon: "♫", accepts: ["video", "audio"], batch: true },
  { id: "pdf.merge", category: "pdf", title: "MERGE PDF", description: "Reorder and combine two or more PDF files.", icon: "⊕", accepts: ["pdf"], multiRequired: true },
  { id: "pdf.compress", category: "pdf", title: "COMPRESS PDF", description: "Real qpdf stream and image optimization with three presets.", icon: "▥", accepts: ["pdf"] },
  { id: "pdf.split", category: "pdf", title: "SPLIT PDF", description: "Split every page, explicit ranges, or fixed page groups.", icon: "✂", accepts: ["pdf"] },
  { id: "pdf.reorder", category: "pdf", title: "REORDER PAGES", description: "Preview, drag, rotate and remove pages before export.", icon: "↕", accepts: ["pdf"] },
  { id: "pdf.images_to_pdf", category: "pdf", title: "IMAGES → PDF", description: "Build an ordered PDF using A4 or original image pages.", icon: "▧", accepts: ["image"], multiRequired: true },
  { id: "pdf.to_images", category: "pdf", title: "PDF → IMAGES", description: "Render pages as PNG, JPG or WebP at real DPI presets.", icon: "▦", accepts: ["pdf"] },
  { id: "subtitle.convert", category: "subtitle", title: "CONVERT", description: "Parse and convert SRT, VTT and ASS cues.", icon: "⇄", accepts: ["subtitle"], batch: true },
  { id: "subtitle.shift", category: "subtitle", title: "SHIFT TIME", description: "Move cues forward or back without negative time.", icon: "↔", accepts: ["subtitle"], batch: true },
  { id: "subtitle.merge", category: "subtitle", title: "MERGE", description: "Combine and order cues from multiple files.", icon: "⊕", accepts: ["subtitle"], multiRequired: true },
  { id: "subtitle.split", category: "subtitle", title: "SPLIT", description: "Split by cue index or timestamp.", icon: "✂", accepts: ["subtitle"] },
  { id: "subtitle.fix_encoding", category: "subtitle", title: "FIX ENCODING", description: "Detect common encodings and export UTF-8.", icon: "UTF", accepts: ["subtitle"], batch: true },
  { id: "subtitle.opencc", category: "subtitle", title: "繁簡轉換", description: "Traditional, Simplified, Hong Kong and Taiwan.", icon: "文", accepts: ["subtitle"], batch: true },
  { id: "design.social_resize", category: "design", title: "SOCIAL RESIZE", description: "Export platform dimensions from updateable presets.", icon: "▣", accepts: ["image"], batch: true },
  { id: "design.safe_area", category: "design", title: "SAFE AREA", description: "Preview where social UI may cover your content.", icon: "▤", accepts: [] },
  { id: "design.color_picker", category: "design", title: "COLOR PICKER", description: "HEX, RGB and HSL with one-click copy.", icon: "◉", accepts: [] },
  { id: "design.palette", category: "design", title: "PALETTE", description: "Extract 5–8 dominant colors locally.", icon: "▦", accepts: ["image"] },
  { id: "design.svg_optimize", category: "design", title: "SVG OPTIMIZE", description: "Clean comments and redundant SVG whitespace.", icon: "◇", accepts: ["svg"], batch: true },
  { id: "web.image_optimizer", category: "web", title: "IMAGE OPTIMIZER", description: "Shared WebP engine with a safe max width.", icon: "W", accepts: ["image"], batch: true },
  { id: "web.alt", category: "web", title: "ALT CHECKER", description: "Audit missing, empty and existing image ALT text.", icon: "ALT", accepts: [] },
  { id: "web.sitemap", category: "web", title: "SITEMAP CHECKER", description: "Validate sitemap and sitemap-index URLs.", icon: "☷", accepts: [] },
  { id: "web.broken", category: "web", title: "BROKEN LINKS", description: "A bounded, respectful status scan.", icon: "⌁", accepts: [] },
];

export const toolsFor = (category: string) => tools.filter((tool) => tool.category === category);
export const toolById = (id: string) => tools.find((tool) => tool.id === id);

export function categoryForPath(path: string): NavId | undefined {
  const ext = path.split(".").pop()?.toLowerCase() ?? "";
  if (["mp4", "mov", "mkv", "avi", "webm", "m4v"].includes(ext)) return "video";
  if (["jpg", "jpeg", "png", "webp", "avif", "tiff", "tif", "bmp", "gif"].includes(ext)) return "image";
  if (["mp3", "wav", "aac", "flac", "ogg", "m4a"].includes(ext)) return "audio";
  if (ext === "pdf") return "pdf";
  if (["srt", "vtt", "ass", "ssa"].includes(ext)) return "subtitle";
  if (ext === "svg") return "design";
}
