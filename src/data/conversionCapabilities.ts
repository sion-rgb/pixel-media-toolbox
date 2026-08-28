import type { MediaInfo, ToolStatus } from "../types";

export type ConversionDestination = "video" | "audio" | "image" | "animation";
export type ConversionPreset = "compatibility" | "small" | "quality" | "web" | "lossless";

export interface ConversionFormat {
  id: string;
  label: string;
  destination: ConversionDestination;
  extension: string;
  action: string;
  codec?: string;
  optionPatch?: Record<string, string | number | boolean>;
  description: string;
}

const videoFormats: ConversionFormat[] = [
  { id: "mp4", label: "MP4", destination: "video", extension: "mp4", action: "video.convert", codec: "h264", description: "Best compatibility for phones, TVs and the web." },
  { id: "mov", label: "MOV", destination: "video", extension: "mov", action: "video.convert", codec: "h264", description: "Creator-friendly QuickTime container." },
  { id: "mkv", label: "MKV", destination: "video", extension: "mkv", action: "video.convert", codec: "auto", description: "Flexible archive container for many codecs." },
  { id: "webm", label: "WEBM", destination: "video", extension: "webm", action: "video.convert", codec: "vp9", description: "Open web video with VP9/Opus." },
];

const audioFormats: ConversionFormat[] = [
  { id: "mp3", label: "MP3", destination: "audio", extension: "mp3", action: "audio.convert", description: "Small and widely compatible." },
  { id: "m4a", label: "M4A / AAC", destination: "audio", extension: "m4a", action: "audio.convert", description: "Efficient audio for phones and video workflows." },
  { id: "wav", label: "WAV", destination: "audio", extension: "wav", action: "audio.convert", description: "Uncompressed audio for editing." },
  { id: "flac", label: "FLAC", destination: "audio", extension: "flac", action: "audio.convert", description: "Lossless audio with smaller storage." },
  { id: "ogg", label: "OGG", destination: "audio", extension: "ogg", action: "audio.convert", description: "Open Vorbis audio." },
  { id: "opus", label: "OPUS", destination: "audio", extension: "opus", action: "audio.convert", description: "Efficient speech and music audio." },
];

const imageFormats: ConversionFormat[] = [
  { id: "jpg", label: "JPG", destination: "image", extension: "jpg", action: "image.convert", description: "Compact photo with broad support." },
  { id: "png", label: "PNG", destination: "image", extension: "png", action: "image.convert", description: "Lossless image with transparency support." },
  { id: "webp", label: "WEBP", destination: "image", extension: "webp", action: "image.convert", description: "Modern web image with small files." },
  { id: "avif", label: "AVIF", destination: "image", extension: "avif", action: "image.convert", description: "High-efficiency modern still image." },
  { id: "tiff", label: "TIFF", destination: "image", extension: "tiff", action: "image.convert", description: "High-quality archival image." },
];

const animationFormats: ConversionFormat[] = [
  { id: "gif", label: "GIF", destination: "animation", extension: "gif", action: "video.quick_edit", optionPatch: { operation: "gif" }, description: "Most compatible short looping animation." },
  { id: "animated-webp", label: "ANIMATED WEBP", destination: "animation", extension: "webp", action: "video.quick_edit", optionPatch: { operation: "animated-webp" }, description: "Smaller modern looping animation." },
];

export const destinationOrder: ConversionDestination[] = ["video", "audio", "image", "animation"];

const containsEncoder = (status: ToolStatus | undefined, name: string) =>
  status?.mediaEncoders?.includes(name) ?? false;
const containsMuxer = (status: ToolStatus | undefined, name: string) =>
  status?.mediaMuxers?.includes(name) ?? false;

export function validConversionFormats(info: MediaInfo, status?: ToolStatus): ConversionFormat[] {
  const result: ConversionFormat[] = [];
  if (info.mediaType === "video") {
    result.push(...videoFormats);
    result.push(...audioFormats.map((format) => ({ ...format, action: "video.extract_audio" })));
    result.push(...imageFormats.filter((format) => ["jpg", "png", "webp"].includes(format.id)).map((format) => ({ ...format, action: "video.extract_frames", optionPatch: { frameMode: "one", frameFormat: format.extension, timestamp: "0" } })));
    result.push(animationFormats[0]);
    if (containsEncoder(status, "libwebp_anim")) result.push(animationFormats[1]);
  } else if (info.mediaType === "audio") {
    result.push(...audioFormats);
  } else if (info.mediaType === "image") {
    result.push(...imageFormats);
    if (containsMuxer(status, "heif") && containsEncoder(status, "hevc")) {
      result.push({ id: "heif", label: "HEIC / HEIF", destination: "image", extension: "heic", action: "image.convert", description: "High-efficiency phone photo format." });
    }
  } else if (info.mediaType === "animation") {
    result.push(...videoFormats.filter((format) => format.id === "mp4" || format.id === "webm"));
    result.push(...imageFormats.filter((format) => ["jpg", "png", "webp"].includes(format.id)));
    result.push(animationFormats[0]);
    if (containsEncoder(status, "libwebp_anim")) result.push(animationFormats[1]);
  }
  return result.filter((format, index, list) => list.findIndex((item) => item.id === format.id && item.destination === format.destination) === index);
}

export function sharedConversionFormats(infos: MediaInfo[], status?: ToolStatus) {
  if (!infos.length) return [];
  const first = validConversionFormats(infos[0], status);
  return first.filter((format) => infos.slice(1).every((info) => validConversionFormats(info, status).some((candidate) => candidate.id === format.id && candidate.destination === format.destination)));
}

export function recommendedFormat(info: MediaInfo | undefined, formats: ConversionFormat[]) {
  if (!info) return formats[0];
  const preferred = info.mediaType === "video" || info.mediaType === "animation"
    ? "mp4"
    : info.mediaType === "audio"
      ? "mp3"
      : info.hasAlpha
        ? "png"
        : "jpg";
  return formats.find((format) => format.id === preferred) || formats[0];
}

export function canSmartRemux(info: MediaInfo, format: ConversionFormat) {
  if (format.destination !== "video" || !info.videoCodec) return false;
  const video = info.videoCodec;
  const audio = info.audioCodec;
  if (format.codec && format.codec !== "auto" && format.codec !== video) return false;
  if (format.id === "mkv") return true;
  if (["mp4", "mov"].includes(format.id)) {
    return ["h264", "hevc", "av1", "mpeg4", "prores"].includes(video)
      && (!audio || ["aac", "alac", "mp3", "ac3", "eac3"].includes(audio));
  }
  if (format.id === "webm") {
    return ["vp8", "vp9", "av1"].includes(video)
      && (!audio || ["opus", "vorbis"].includes(audio));
  }
  return false;
}

export function presetOptions(preset: ConversionPreset, format: ConversionFormat) {
  const base: Record<string, string | number | boolean> = {
    quality: preset === "small" || preset === "web" ? "small" : preset === "quality" || preset === "lossless" ? "high" : "balanced",
    smartCopy: true,
    codec: format.codec || "auto",
    hdrMode: "preserve",
  };
  if (preset === "compatibility" && format.destination === "video") base.codec = "h264";
  if (preset === "web" && format.destination === "video") base.advancedResolution = "1080p";
  if (preset === "lossless" && format.destination === "audio") base.bitrate = "320k";
  return { ...base, ...format.optionPatch };
}

export function groupByMediaType(infos: MediaInfo[]) {
  return infos.reduce<Record<string, MediaInfo[]>>((groups, info) => {
    (groups[info.mediaType] ||= []).push(info);
    return groups;
  }, {});
}
