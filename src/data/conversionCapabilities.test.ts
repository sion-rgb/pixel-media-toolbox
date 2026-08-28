import { describe, expect, it } from "vitest";
import { canSmartRemux, sharedConversionFormats, validConversionFormats } from "./conversionCapabilities";
import type { MediaInfo } from "../types";

const media = (patch: Partial<MediaInfo>): MediaInfo => ({
  path: "sample", mediaType: "video", duration: 10, size: 1, isHdr: false,
  hasAlpha: false, isAnimated: false, metadataCount: 0, audioStreams: [], ...patch,
});

describe("universal conversion capability model", () => {
  it("derives cross-media outputs from an inspected video", () => {
    const formats = validConversionFormats(media({ videoCodec: "hevc", audioCodec: "aac" }));
    expect(formats.some((item) => item.destination === "video" && item.id === "mp4")).toBe(true);
    expect(formats.some((item) => item.destination === "audio" && item.id === "mp3")).toBe(true);
    expect(formats.some((item) => item.destination === "image" && item.id === "jpg")).toBe(true);
  });
  it("does not expose impossible shared outputs for mixed media", () => {
    const shared = sharedConversionFormats([media({}), media({ mediaType: "audio", videoCodec: undefined })]);
    expect(shared.every((item) => item.destination === "audio")).toBe(true);
  });
  it("recognizes a compatible no-quality-loss remux", () => {
    const info = media({ videoCodec: "h264", audioCodec: "aac", container: "matroska" });
    const mp4 = validConversionFormats(info).find((item) => item.id === "mp4")!;
    expect(canSmartRemux(info, mp4)).toBe(true);
    expect(canSmartRemux(media({ videoCodec: "hevc", audioCodec: "aac" }), mp4)).toBe(false);
  });
});
