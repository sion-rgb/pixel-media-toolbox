import type { EditProject, MontageClip, MusicClip } from "../types";

export interface VisualSegment {
  clip: MontageClip;
  index: number;
  start: number;
  end: number;
  transitionDuration: number;
}

export interface PreviewAudioState {
  sourceTime: number;
  sourceVolume: number;
  musicTime?: number;
  musicVolume: number;
}

export const transitionOverlap = (clip: MontageClip) => {
  if (clip.transition === "cut") return 0;
  const automatic = clip.transition === "dissolve" || clip.transition === "crossfade" ? .45 : .35;
  return Math.min(clip.transitionDuration > 0 ? clip.transitionDuration : automatic, clip.timelineDuration / 3);
};

export const normalizeVisualClip = (clip: MontageClip, order = clip.order): MontageClip => {
  const speed = Number.isFinite(clip.speed) && clip.speed > 0 ? clip.speed : 1;
  const sourceStart = Number.isFinite(clip.sourceStart) ? clip.sourceStart : (clip.sourceIn || 0);
  const timelineDuration = Math.max(.3, clip.timelineDuration || clip.duration || 3);
  const sourceMediaDuration = Math.max(
    sourceStart + timelineDuration * speed,
    clip.sourceMediaDuration || clip.sourceDuration || clip.sourceOut || timelineDuration,
  );
  const sourceEnd = Math.min(sourceMediaDuration, Math.max(sourceStart + .3, clip.sourceOut || sourceStart + timelineDuration * speed));
  return {
    ...clip,
    order,
    timelineStart: Math.max(0, clip.timelineStart || 0),
    timelineDuration,
    sourceStart,
    sourceMediaDuration,
    duration: timelineDuration,
    sourceIn: sourceStart,
    sourceOut: sourceEnd,
    sourceDuration: sourceMediaDuration,
    speed,
    volume: Number.isFinite(clip.volume) ? clip.volume : .8,
    audioFadeIn: Math.max(0, clip.audioFadeIn || 0),
    audioFadeOut: Math.max(0, clip.audioFadeOut || 0),
    fit: clip.fit || "fit",
    cropX: clip.cropX ?? .5,
    cropY: clip.cropY ?? .5,
    cropScale: clip.cropScale || 1,
    motion: clip.motion || "auto",
    transition: clip.transition || "cut",
    transitionDuration: Math.max(0, clip.transitionDuration || 0),
    locked: !!clip.locked,
    score: Number.isFinite(clip.score) ? clip.score : 0,
    suggestedIns: clip.suggestedIns || [],
    reason: clip.reason || "project clip",
  };
};

export const buildVisualTimeline = (clips: MontageClip[]): VisualSegment[] => {
  let cursor = 0;
  return clips.map((value, index) => {
    const clip = normalizeVisualClip(value, index);
    const transitionDuration = index ? transitionOverlap(clip) : 0;
    const requestedStart = Number.isFinite(value.timelineStart) && value.timelineStart > 0 ? value.timelineStart : cursor - transitionDuration;
    const start = Math.max(0, requestedStart);
    const end = start + clip.timelineDuration;
    clip.timelineStart = start;
    cursor = end;
    return { clip, index, start, end, transitionDuration };
  });
};

export const reflowVisualTrack = (clips: MontageClip[]) => buildVisualTimeline(clips.map((clip) => ({ ...clip, timelineStart: 0 })))
  .map(({ clip, start }, order) => ({ ...clip, order, timelineStart: start }));

export const visualOutputDuration = (clips: MontageClip[]) => {
  const layout = buildVisualTimeline(clips);
  return layout.length ? layout[layout.length - 1].end : 0;
};

export const normalizeMusicClip = (clip: MusicClip, outputDuration: number): MusicClip => ({
  ...clip,
  timelineStart: Math.max(0, clip.timelineStart || 0),
  timelineDuration: Math.max(0, Math.min(clip.timelineDuration || outputDuration, outputDuration - Math.max(0, clip.timelineStart || 0))),
  sourceStart: Math.max(0, clip.sourceStart || 0),
  sourceDuration: Math.max(0, clip.sourceDuration || clip.timelineDuration || outputDuration),
  volume: Number.isFinite(clip.volume) ? Math.max(0, Math.min(1.5, clip.volume)) : .72,
  fadeIn: Math.max(0, clip.fadeIn || 0),
  fadeOut: Math.max(0, clip.fadeOut || 0),
});

const envelope = (localTime: number, duration: number, fadeIn: number, fadeOut: number) => {
  if (localTime < 0 || localTime >= duration) return 0;
  const head = fadeIn > 0 ? Math.min(1, localTime / fadeIn) : 1;
  const tail = fadeOut > 0 ? Math.min(1, (duration - localTime) / fadeOut) : 1;
  return Math.max(0, Math.min(head, tail));
};

/** Shared state calculation used by the browser preview and FFmpeg option builder. */
export const previewAudioState = (
  project: EditProject,
  segment: VisualSegment | undefined,
  playhead: number,
): PreviewAudioState => {
  const clip = segment?.clip;
  const clipLocal = segment ? playhead - segment.start : -1;
  const sourceVolume = clip?.kind === "video"
    ? Math.max(0, Math.min(1, clip.volume * envelope(clipLocal, clip.timelineDuration, clip.audioFadeIn || 0, clip.audioFadeOut || 0)))
    : 0;
  const sourceTime = clip && segment ? clip.sourceStart + Math.max(0, clipLocal) * clip.speed : 0;
  const music = project.musicTrack.find((item) => playhead >= item.timelineStart && playhead < item.timelineStart + item.timelineDuration);
  if (!music) return { sourceTime, sourceVolume, musicVolume: 0 };
  const local = playhead - music.timelineStart;
  const duck = project.autoDucking && sourceVolume > .001 ? .28 : 1;
  return {
    sourceTime,
    sourceVolume,
    musicTime: music.sourceStart + local,
    musicVolume: Math.max(0, Math.min(1, music.volume * envelope(local, music.timelineDuration, music.fadeIn, music.fadeOut) * duck)),
  };
};

export const exportCompositionOptions = (project: EditProject) => ({
  timeline: buildVisualTimeline(project.visualTrack).map(({ clip, start }) => ({
    ...clip,
    timelineStart: start,
    duration: clip.timelineDuration,
    sourceIn: clip.sourceStart,
    sourceOut: clip.sourceStart + clip.timelineDuration * clip.speed,
  })),
  textClips: project.textTrack.map((text) => ({
    ...text,
    start: Math.min(text.start, Math.max(0, visualOutputDuration(project.visualTrack) - .05)),
    duration: Math.max(0, Math.min(text.duration, visualOutputDuration(project.visualTrack) - text.start)),
  })).filter((text) => text.duration > 0),
  musicClips: project.musicTrack.map((clip) => normalizeMusicClip(clip, visualOutputDuration(project.visualTrack))),
  autoDucking: project.autoDucking,
});
