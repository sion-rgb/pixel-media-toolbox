import { describe, expect, it } from "vitest";
import type { EditProject, MontageClip } from "../types";
import { buildVisualTimeline, exportCompositionOptions, previewAudioState, reflowVisualTrack, visualOutputDuration } from "./composition";

const clip = (id: string, duration: number, volume = 0): MontageClip => ({
  id, source: `${id}.mp4`, kind: "video", order: 0, duration, sourceIn: 1, sourceOut: 1 + duration,
  sourceDuration: 20, timelineStart: 0, timelineDuration: duration, sourceStart: 1,
  sourceMediaDuration: 20, speed: 1, volume, audioFadeIn: 1, audioFadeOut: 1,
  fit: "fit", cropX: .5, cropY: .5, cropScale: 1, motion: "auto", transition: "cut",
  transitionDuration: 0, locked: false, score: 1, suggestedIns: [], reason: "test",
});

const project = (): EditProject => ({
  format: "pixel-media-toolbox-edit-project", version: 2, name: "test", createdAt: "", updatedAt: "",
  mode: "manual", aspectRatio: "16:9", outputSize: "1920x1080", previewQuality: "auto",
  mediaBin: [], visualTrack: [clip("one", 4, 1), clip("two", 3)], textTrack: [{
    id: "text", start: 6, duration: 5, text: "字", x: .5, y: .5, fontFamily: "Microsoft JhengHei",
    fontSize: 64, bold: false, italic: false, align: "center", color: "#fff", opacity: 1,
    outline: 1, shadow: 1, background: false, animation: "fade", fadeIn: .2, fadeOut: .2,
  }], musicTrack: [{ id: "music", source: "music.wav", timelineStart: 0, timelineDuration: 30,
    sourceStart: 2, sourceDuration: 40, volume: .8, fadeIn: 1, fadeOut: 1 }],
  autoDucking: true, safeArea: true, style: "auto", targetDuration: 7, locks: [],
  exportSettings: { quality: "balanced", fit: "fit", hdrMode: "preserve" },
});

describe("Edit Studio composition", () => {
  it("reflows a simple visual track and makes it the authoritative duration", () => {
    const clips = reflowVisualTrack([clip("a", 2), clip("b", 3)]);
    expect(clips[1].timelineStart).toBe(2);
    expect(visualOutputDuration(clips)).toBe(5);
  });

  it("applies source fades and ducks music only for audible source audio", () => {
    const value = project();
    const segment = buildVisualTimeline(value.visualTrack)[0];
    const opening = previewAudioState(value, segment, .5);
    expect(opening.sourceVolume).toBeCloseTo(.5);
    expect(opening.musicVolume).toBeCloseTo(.8 * .5 * .28);
    value.visualTrack[0].volume = 0;
    const muted = previewAudioState(value, buildVisualTimeline(value.visualTrack)[0], .5);
    expect(muted.sourceVolume).toBe(0);
    expect(muted.musicVolume).toBeCloseTo(.4);
  });

  it("clamps text and music to the visual output instead of creating tails", () => {
    const composition = exportCompositionOptions(project());
    expect(composition.textClips[0].start + composition.textClips[0].duration).toBe(7);
    expect(composition.musicClips[0].timelineDuration).toBe(7);
  });
});
