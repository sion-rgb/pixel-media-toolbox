import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import type { AppSettings, EditProject, EditTextClip, MontageClip, MusicClip, RecentProject, ToolDefinition } from "../types";
import type { EnqueueSpec } from "../hooks/useQueue";
import {
  analyzeSmartMontage,
  autosaveEditProject,
  chooseFiles,
  chooseProject,
  chooseSave,
  generatePreviewProxy,
  generatePreviewThumbnail,
  generatePreviewAudio,
  inspectMedia,
  listRecentProjects,
  loadEditProject,
  missingProjectMedia,
  recoverEditProject,
  saveEditProject,
} from "../services/bridge";
import { explainContext } from "../data/pixieHelp";
import { PixieHelpButton } from "./PixieHelpButton";
import { DropZone } from "./DropZone";
import { fileName, formatTime } from "../utils/format";
import { localized } from "../i18n";
import { buildVisualTimeline, exportCompositionOptions, normalizeVisualClip, previewAudioState, reflowVisualTrack, visualOutputDuration } from "../editing/composition";

type Screen = "start" | "auto" | "editor";
type ClipPanel = "trim" | "speed" | "volume" | "photo" | "transition";
const audioPattern = /[.](mp3|wav|m4a|aac|flac|ogg|opus|aiff?|alac|wma|ac3|eac3|ape|mka)$/i;
const imagePattern = /[.](jpe?g|png|webp|avif|heic|heif|hif|tiff?|bmp|gif)$/i;
const mediaPattern = /[.](mp4|mov|mkv|avi|webm|m4v|mpg|mpeg|mts|m2ts|ts|vob|mxf|wmv|flv|3gp|h264|264|h265|265|hevc|jpe?g|png|webp|avif|heic|heif|hif|tiff?|bmp|gif)$/i;

const now = () => new Date().toISOString();
const emptyProject = (): EditProject => ({
  format: "pixel-media-toolbox-edit-project", version: 2, name: "Untitled Edit",
  createdAt: now(), updatedAt: now(), mode: "manual", aspectRatio: "16:9",
  outputSize: "1920x1080", previewQuality: "auto", mediaBin: [], visualTrack: [],
  textTrack: [], musicTrack: [], autoDucking: true, safeArea: true,
  style: "auto", targetDuration: 30, locks: [],
  exportSettings: { quality: "balanced", fit: "fit", hdrMode: "preserve" },
});
const normalizeClip = normalizeVisualClip;
const withOrder = reflowVisualTrack;
const newText = (start: number): EditTextClip => ({
  id: crypto.randomUUID(), start, duration: 3, text: "Your title", x: .5, y: .78,
  fontFamily: "Microsoft JhengHei", fontSize: 64, bold: true, italic: false,
  align: "center", color: "#FFFFFF", opacity: 1, outline: 2, shadow: 2,
  background: false, animation: "fade", fadeIn: .3, fadeOut: .3,
});
const textPreviewMotion = (text: EditTextClip, playhead: number) => {
  const local = Math.max(0, playhead - text.start);
  const fadeIn = text.fadeIn > 0 ? Math.min(1, local / text.fadeIn) : 1;
  const remaining = text.duration - local;
  const fadeOut = text.fadeOut > 0 ? Math.min(1, remaining / text.fadeOut) : 1;
  const progress = text.fadeIn > 0 ? Math.min(1, local / text.fadeIn) : 1;
  const motion = text.animation === "slide" ? ` translateX(${(1-progress)*-8}vw)`
    : text.animation === "pop" ? ` scale(${.7 + progress * .3})` : "";
  return { opacity: text.opacity * Math.max(0, Math.min(fadeIn, fadeOut)), transform: `translate(-50%,-50%)${motion}` };
};

export function EditStudioWorkspace({ tool: _tool, files, onFiles, settings, enqueue }: {
  tool: ToolDefinition;
  files: string[];
  onFiles: (files: string[]) => void;
  settings: AppSettings;
  enqueue: (spec: EnqueueSpec) => Promise<void>;
}) {
  const l = (zh: string, en: string, ja: string) => localized(settings.language, zh, en, ja);
  const [screen, setScreen] = useState<Screen>("start");
  const [project, setProject] = useState<EditProject>(emptyProject);
  const [selectedClipId, setSelectedClipId] = useState("");
  const [selectedTextId, setSelectedTextId] = useState("");
  const [clipPanel, setClipPanel] = useState<ClipPanel>();
  const [playhead, setPlayhead] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [target, setTarget] = useState(30);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [saved, setSaved] = useState("");
  const [recovery, setRecovery] = useState<EditProject | null>(null);
  const [recentProjects, setRecentProjects] = useState<RecentProject[]>([]);
  const [missing, setMissing] = useState<string[]>([]);
  const [proxy, setProxy] = useState<{ source: string; path: string }>();
  const [previewFailed, setPreviewFailed] = useState(false);
  const [musicProxy, setMusicProxy] = useState<{ source: string; path: string }>();
  const [dragClip, setDragClip] = useState<number>();
  const past = useRef<EditProject[]>([]);
  const future = useRef<EditProject[]>([]);
  const gestureOrigin = useRef<EditProject | undefined>(undefined);
  const videoRef = useRef<HTMLVideoElement>(null);
  const musicRef = useRef<HTMLAudioElement>(null);
  const previewRef = useRef<HTMLDivElement>(null);
  const textTrackRef = useRef<HTMLDivElement>(null);
  const textGesture = useRef<{ id: string; mode: "move" | "left" | "right"; offset: number } | undefined>(undefined);
  const analysisGeneration = useRef(0);

  const commit = useCallback((change: (current: EditProject) => EditProject) => {
    setProject((current) => {
      const next = { ...change(current), updatedAt: now() };
      if (JSON.stringify(next) === JSON.stringify(current)) return current;
      past.current = [...past.current, current].slice(-60);
      future.current = [];
      setSaved("");
      return next;
    });
  }, []);
  const live = (change: (current: EditProject) => EditProject) => setProject((current) => ({ ...change(current), updatedAt: now() }));
  const beginGesture = () => { gestureOrigin.current ||= project; };
  const endGesture = () => {
    if (gestureOrigin.current) {
      past.current = [...past.current, gestureOrigin.current].slice(-60);
      future.current = [];
      gestureOrigin.current = undefined;
    }
  };
  const undo = useCallback(() => {
    const previous = past.current.pop();
    if (!previous) return;
    setProject((current) => { future.current = [current, ...future.current].slice(0, 60); return previous; });
  }, []);
  const redo = useCallback(() => {
    const next = future.current.shift();
    if (!next) return;
    setProject((current) => { past.current = [...past.current, current].slice(-60); return next; });
  }, []);

  const layout = useMemo(() => buildVisualTimeline(project.visualTrack), [project.visualTrack]);
  const lastSegment = layout.length ? layout[layout.length - 1] : undefined;
  const totalDuration = lastSegment?.end || 0;
  const activeSegment = layout.find(({ start, end }) => playhead >= start && playhead < end) || lastSegment;
  const selectedClipIndex = project.visualTrack.findIndex((clip) => clip.id === selectedClipId);
  const selectedClip = project.visualTrack[selectedClipIndex];
  const selectedText = project.textTrack.find((text) => text.id === selectedTextId);
  const musicClip = project.musicTrack[0];

  useEffect(() => {
    void Promise.all([recoverEditProject().catch(() => null), listRecentProjects().catch(() => [])])
      .then(([recoverable, recent]) => { setRecovery(recoverable); setRecentProjects(recent); });
  }, []);
  useEffect(() => {
    if (screen !== "editor" || (!project.visualTrack.length && !project.textTrack.length)) return;
    const timer = window.setTimeout(() => void autosaveEditProject(project).catch(() => undefined), 900);
    return () => window.clearTimeout(timer);
  }, [project, screen]);
  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (!event.ctrlKey) return;
      if (event.key.toLowerCase() === "z") { event.preventDefault(); event.shiftKey ? redo() : undo(); }
      if (event.key.toLowerCase() === "y") { event.preventDefault(); redo(); }
      if (event.key.toLowerCase() === "s") { event.preventDefault(); void saveProject(false); }
    };
    addEventListener("keydown", key); return () => removeEventListener("keydown", key);
  });
  useEffect(() => {
    const clip = activeSegment?.clip;
    if (!clip || clip.kind !== "video") { setProxy(undefined); return; }
    setPreviewFailed(false);
    let alive = true;
    generatePreviewProxy(clip.source, project.previewQuality, settings.ffmpegPath)
      .then((path) => alive && setProxy({ source: clip.source, path })).catch(() => alive && setProxy(undefined));
    return () => { alive = false; };
  }, [activeSegment?.clip.source, project.previewQuality, settings.ffmpegPath]);
  useEffect(() => {
    const source = project.musicTrack[0]?.source;
    if (!source) { setMusicProxy(undefined); return; }
    let alive = true;
    generatePreviewAudio(source, settings.ffmpegPath)
      .then((path) => alive && setMusicProxy({ source, path }))
      .catch(() => alive && setMusicProxy(undefined));
    return () => { alive = false; };
  }, [project.musicTrack[0]?.source, settings.ffmpegPath]);

  useEffect(() => {
    if (!playing || totalDuration <= 0) return;
    const initial = playhead, started = performance.now(); let frame = 0;
    const tick = (time: number) => {
      const next = initial + (time - started) / 1000;
      if (next >= totalDuration) { setPlayhead(totalDuration); setPlaying(false); return; }
      setPlayhead(next); frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick); return () => cancelAnimationFrame(frame);
  }, [playing, totalDuration]);
  useEffect(() => {
    const video = videoRef.current;
    if (!activeSegment || !video) return;
    video.playbackRate = activeSegment.clip.speed;
    const state = previewAudioState(project, activeSegment, playhead);
    video.volume = state.sourceVolume;
    video.muted = state.sourceVolume <= .001;
    const expected = state.sourceTime;
    if (Math.abs(video.currentTime - expected) > .35 || !playing) video.currentTime = expected;
    if (playing) void video.play().catch(() => undefined); else video.pause();
  }, [activeSegment?.clip.id, activeSegment?.clip.speed, activeSegment?.clip.volume, activeSegment?.clip.audioFadeIn, activeSegment?.clip.audioFadeOut, playhead, playing]);
  useEffect(() => {
    const audio = musicRef.current; if (!audio) return;
    const state = previewAudioState(project, activeSegment, playhead);
    audio.volume = state.musicVolume;
    if (playing && state.musicTime !== undefined && state.musicVolume > .001) { if (Math.abs(audio.currentTime - state.musicTime) > .4) audio.currentTime = state.musicTime; void audio.play().catch(() => undefined); }
    else audio.pause();
  }, [playing, playhead, project.musicTrack, project.autoDucking, activeSegment?.clip.id, activeSegment?.clip.volume, activeSegment?.clip.audioFadeIn, activeSegment?.clip.audioFadeOut]);

  const createClips = async (paths: string[], volume = .8) => Promise.all(paths.filter((path) => mediaPattern.test(path)).map(async (source, index): Promise<MontageClip> => {
    const kind = imagePattern.test(source) ? "photo" : "video";
    const info = kind === "video" ? await inspectMedia(source, settings.ffprobePath).catch(() => undefined) : undefined;
    const thumbnailPath = await generatePreviewThumbnail(source, settings.ffmpegPath).catch(() => undefined);
    const sourceDuration = kind === "photo" ? 3 : Math.max(.3, info?.duration || 3);
    const duration = kind === "photo" ? 3 : Math.min(6, sourceDuration);
    return { id: crypto.randomUUID(), source, kind, order: index, duration, sourceIn: 0,
      sourceOut: kind === "photo" ? duration : duration, sourceDuration, timelineStart: 0,
      timelineDuration: duration, sourceStart: 0, sourceMediaDuration: sourceDuration, speed: 1, volume,
      audioFadeIn: 0, audioFadeOut: 0, fit: "fit", cropX: .5, cropY: .5, cropScale: 1,
      motion: "auto", transition: "crossfade", transitionDuration: 0, locked: false,
      score: 1, suggestedIns: [], reason: "manual edit", thumbnailPath };
  }));
  const importMedia = async (addToTimeline = false) => {
    const picked = (await chooseFiles(true)).filter((path) => mediaPattern.test(path));
    if (!picked.length) return;
    const unique = [...new Set([...project.mediaBin, ...picked])]; onFiles([...unique, ...project.musicTrack.map((item) => item.source)]);
    if (addToTimeline) {
      const clips = await createClips(picked);
      commit((current) => ({ ...current, mediaBin: unique, visualTrack: withOrder([...current.visualTrack, ...clips]) }));
      setSelectedClipId(clips[0]?.id || "");
    } else commit((current) => ({ ...current, mediaBin: unique }));
  };
  const addMusic = async () => {
    const picked = (await chooseFiles(true)).filter((path) => audioPattern.test(path));
    if (!picked.length) return;
    const additions: MusicClip[] = [];
    for (const source of picked.slice(0, 1)) {
      const info = await inspectMedia(source, settings.ffprobePath).catch(() => undefined);
      const sourceDuration = Math.max(0, info?.duration || target || 30);
      additions.push({ id: crypto.randomUUID(), source, timelineStart: 0,
        timelineDuration: totalDuration || Math.min(target, sourceDuration), sourceStart: 0,
        sourceDuration, volume: .72, fadeIn: .4, fadeOut: 1 });
    }
    commit((current) => ({ ...current, musicTrack: additions }));
    onFiles([...project.mediaBin, ...project.musicTrack.map((item) => item.source), ...picked]);
  };
  const startManual = async () => {
    const media = files.filter((path) => mediaPattern.test(path));
    const next = { ...emptyProject(), mode: "manual" as const, mediaBin: media };
    setProject(next); past.current = []; future.current = []; setSelectedClipId("");
    setScreen("editor"); explainContext("edit-manual", "MANUAL PROJECT");
  };
  const openAuto = () => {
    const media = files.filter((path) => mediaPattern.test(path));
    const music = files.filter((path) => audioPattern.test(path));
    setProject((current) => ({ ...current, mode: "auto", mediaBin: [...new Set([...current.mediaBin, ...media])], musicTrack: current.musicTrack.length ? current.musicTrack : music.slice(0,1).map((source): MusicClip => ({ id: crypto.randomUUID(), source, timelineStart: 0, timelineDuration: target, sourceStart: 0, sourceDuration: target, volume: .72, fadeIn: .4, fadeOut: 1 })) }));
    setScreen("auto"); explainContext("edit-auto", "AUTO EDIT");
  };
  const runAuto = async (remix = false) => {
    const media = project.mediaBin.filter((path) => mediaPattern.test(path));
    if (!media.length || !project.musicTrack.length) { setError(l("請加入相片／影片和音樂。", "Add photos/videos and music first.", "写真・動画と音楽を追加してください。")); return; }
    const generation = ++analysisGeneration.current;
    setBusy(true); setError("");
    try {
      const result = await analyzeSmartMontage({ media, music: project.musicTrack.map((item) => item.source), targetDuration: target,
        style: project.style, lockedClips: remix ? project.visualTrack.filter((clip) => clip.locked) : [],
        ffmpegPath: settings.ffmpegPath, ffprobePath: settings.ffprobePath,
        hardwareAcceleration: settings.hardwareAcceleration });
      if (generation !== analysisGeneration.current) return;
      const timeline = withOrder(result.timeline.map((clip) => ({ ...clip, fit: "fit" as const })));
      const outputDuration = visualOutputDuration(timeline);
      commit((current) => ({ ...current, mode: "auto", visualTrack: timeline,
        musicTrack: current.musicTrack.map((item) => ({ ...item, timelineDuration: Math.min(outputDuration, Math.max(0, item.sourceDuration - item.sourceStart)) })),
        autoEditState: result, targetDuration: target, locks: timeline.filter((clip) => clip.locked).map((clip) => clip.id) }));
      setSelectedClipId(timeline[0]?.id || ""); setPlayhead(0); setScreen("editor");
      explainContext(remix ? "montage-remix" : "montage-ready", remix ? "REMIX" : "AUTO EDIT READY");
    } catch (reason) { if (generation === analysisGeneration.current) setError(String(reason)); } finally { if (generation === analysisGeneration.current) setBusy(false); }
  };

  const loadProjectState = async (loaded: EditProject, path?: string) => {
    const visualTrack = withOrder(loaded.visualTrack || []);
    const outputDuration = visualOutputDuration(visualTrack);
    const rawMusic = (loaded.musicTrack || []) as Array<MusicClip | string>;
    const musicTrack = await Promise.all(rawMusic.map(async (value, index): Promise<MusicClip> => {
      const base: MusicClip = typeof value === "string"
        ? { id: `legacy-music-${index}`, source: value, timelineStart: 0, timelineDuration: outputDuration, sourceStart: 0, sourceDuration: outputDuration, volume: .72, fadeIn: .4, fadeOut: 1 }
        : value;
      const info = await inspectMedia(base.source, settings.ffprobePath).catch(() => undefined);
      return { ...base, timelineDuration: Math.min(base.timelineDuration || outputDuration, outputDuration), sourceDuration: Math.max(base.sourceDuration || 0, info?.duration || 0) };
    }));
    const normalized: EditProject = { ...emptyProject(), ...loaded, projectPath: path || loaded.projectPath,
      version: 2, visualTrack, textTrack: loaded.textTrack || [], mediaBin: loaded.mediaBin || [], musicTrack };
    setProject(normalized); past.current = []; future.current = []; setScreen("editor");
    void Promise.all(visualTrack.map(async (clip) => ({ id: clip.id, thumbnailPath: clip.thumbnailPath || await generatePreviewThumbnail(clip.source, settings.ffmpegPath).catch(() => undefined) })))
      .then((thumbnails) => setProject((current) => ({ ...current, visualTrack: current.visualTrack.map((clip) => ({ ...clip, thumbnailPath: thumbnails.find((item) => item.id === clip.id)?.thumbnailPath })) })));
    setSelectedClipId(normalized.visualTrack[0]?.id || ""); setSelectedTextId(normalized.textTrack[0]?.id || "");
    setMissing(await missingProjectMedia([...normalized.mediaBin, ...normalized.musicTrack.map((item) => item.source)]));
    onFiles([...normalized.mediaBin, ...normalized.musicTrack.map((item) => item.source)]);
  };
  const openProject = async (path?: string) => {
    const selected = path || await chooseProject(); if (!selected) return;
    try { await loadProjectState(await loadEditProject(selected), selected); }
    catch (reason) { setError(String(reason)); }
  };
  const saveProject = async (saveAs: boolean) => {
    let path = !saveAs ? project.projectPath : undefined;
    if (!path) path = await chooseSave(`${project.name || "Untitled Edit"}.pmtproject`, [{ name: "Pixel Media Toolbox Project", extensions: ["pmtproject"] }]);
    if (!path) return;
    const next = { ...project, projectPath: path, updatedAt: now() };
    try { const actual = await saveEditProject(path, next); setProject({ ...next, projectPath: actual }); setSaved(actual); setRecentProjects(await listRecentProjects()); }
    catch (reason) { setError(String(reason)); }
  };
  const relink = async (oldPath: string) => {
    const replacement = (await chooseFiles(false))[0]; if (!replacement) return;
    commit((current) => ({ ...current,
      mediaBin: current.mediaBin.map((path) => path === oldPath ? replacement : path),
      musicTrack: current.musicTrack.map((item) => item.source === oldPath ? { ...item, source: replacement } : item),
      visualTrack: current.visualTrack.map((clip) => clip.source === oldPath ? { ...clip, source: replacement, thumbnailPath: undefined } : clip),
    }));
    setMissing((current) => current.filter((path) => path !== oldPath)); explainContext("edit-relink", "MEDIA RELINKED");
  };
  const updateClip = (patch: Partial<MontageClip>, direct = false) => {
    if (selectedClipIndex < 0) return;
    const change = (current: EditProject) => ({ ...current, visualTrack: withOrder(current.visualTrack.map((clip, index) => {
      if (index !== selectedClipIndex) return clip;
      const merged = { ...clip, ...patch };
      const sourceStart = patch.sourceStart ?? patch.sourceIn ?? clip.sourceStart;
      const timelineDuration = patch.timelineDuration ?? patch.duration ?? clip.timelineDuration;
      const sourceMediaDuration = patch.sourceMediaDuration ?? patch.sourceDuration ?? clip.sourceMediaDuration;
      return normalizeClip({ ...merged, sourceStart, timelineDuration, sourceMediaDuration,
        duration: timelineDuration, sourceIn: sourceStart, sourceDuration: sourceMediaDuration,
        sourceOut: patch.sourceOut ?? sourceStart + timelineDuration * (patch.speed ?? clip.speed) });
    })) });
    direct ? live(change) : commit(change);
  };
  const updateMusic = (patch: Partial<MusicClip>, direct = false) => {
    const change = (current: EditProject) => ({ ...current, musicTrack: current.musicTrack.map((item, index) => index === 0 ? { ...item, ...patch } : item) });
    direct ? live(change) : commit(change);
  };
  const deleteClip = () => {
    if (selectedClipIndex < 0) return;
    commit((current) => ({ ...current, visualTrack: withOrder(current.visualTrack.filter((_, index) => index !== selectedClipIndex)) }));
    setSelectedClipId("");
  };
  const splitClip = () => {
    if (!selectedClip || !activeSegment || activeSegment.clip.id !== selectedClip.id) return;
    const local = playhead - activeSegment.start;
    if (local < .3 || selectedClip.duration - local < .3) return;
    const left = normalizeClip({ ...selectedClip, id: crypto.randomUUID(), duration: local, timelineDuration: local, sourceOut: selectedClip.kind === "video" ? selectedClip.sourceStart + local * selectedClip.speed : local });
    const rightDuration = selectedClip.timelineDuration - local;
    const rightStart = selectedClip.kind === "video" ? selectedClip.sourceStart + local * selectedClip.speed : 0;
    const right = normalizeClip({ ...selectedClip, id: crypto.randomUUID(), duration: rightDuration, timelineDuration: rightDuration, sourceIn: rightStart, sourceStart: rightStart });
    commit((current) => { const next = [...current.visualTrack]; next.splice(selectedClipIndex, 1, left, right); return { ...current, visualTrack: withOrder(next) }; });
    setSelectedClipId(right.id); explainContext("edit-split", "SPLIT AT PLAYHEAD");
  };
  const replaceClip = async () => {
    const source = (await chooseFiles(false))[0]; if (!source || !mediaPattern.test(source) || !selectedClip) return;
    const [created] = await createClips([source], selectedClip.volume);
    const duration = Math.min(selectedClip.timelineDuration, created.sourceMediaDuration);
    updateClip({ ...created, id: selectedClip.id, duration, timelineDuration: duration, locked: selectedClip.locked });
  };
  const tryAnotherMoment = () => {
    if (!selectedClip || selectedClip.kind !== "video" || !selectedClip.suggestedIns.length) return;
    const ordered = [...selectedClip.suggestedIns].sort((a,b) => a-b);
    const sourceStart = ordered.find((value) => value > selectedClip.sourceStart + .2) ?? ordered[0];
    const timelineDuration = Math.min(selectedClip.timelineDuration, Math.max(.3, (selectedClip.sourceMediaDuration - sourceStart) / selectedClip.speed));
    updateClip({ sourceStart, sourceIn: sourceStart, timelineDuration, duration: timelineDuration,
      sourceOut: sourceStart + timelineDuration * selectedClip.speed });
    explainContext("montage-try-moment", "TRY ANOTHER MOMENT");
  };
  const addText = () => { const text = newText(Math.min(playhead, Math.max(0, totalDuration - 1))); commit((current) => ({ ...current, textTrack: [...current.textTrack, text] })); setSelectedTextId(text.id); explainContext("edit-text-track", "TEXT TRACK"); };
  const updateText = (patch: Partial<EditTextClip>, direct = false) => {
    const change = (current: EditProject) => ({ ...current, textTrack: current.textTrack.map((text) => text.id === selectedTextId ? { ...text, ...patch } : text) });
    direct ? live(change) : commit(change);
  };
  const exportProject = async () => {
    if (!project.visualTrack.length) return;
    const composition = exportCompositionOptions(project);
    const firstMusic = composition.musicClips[0];
    await enqueue({ action: "video.photo_video", title: "EDIT STUDIO EXPORT",
      inputs: [...project.mediaBin, ...project.musicTrack.map((item) => item.source)], suffix: "edit-studio", extension: "mp4", group: true, outputTitle: project.name || "edit-studio",
      options: { ...composition, musicPaths: composition.musicClips.map((item) => item.source),
        musicVolume: firstMusic?.volume || 0, musicTrimStart: firstMusic?.sourceStart || 0, musicFadeIn: firstMusic?.fadeIn || 0,
        musicFadeOut: firstMusic?.fadeOut || 0, size: project.outputSize,
        quality: project.exportSettings.quality, fit: project.exportSettings.fit, hdrMode: project.exportSettings.hdrMode } });
  };

  const seek = (value: number) => { setPlayhead(Math.max(0, Math.min(totalDuration, value))); const segment = layout.find(({ start, end }) => value >= start && value < end); if (segment) setSelectedClipId(segment.clip.id); };
  const previewText = project.textTrack.filter((text) => text.id === selectedTextId || (playhead >= text.start && playhead < text.start + text.duration));
  const previewSource = activeSegment?.clip.kind === "video" && proxy?.source === activeSegment.clip.source
    ? (proxy?.path || activeSegment.clip.source)
    : activeSegment?.clip.source;
  const previewMediaStyle = activeSegment ? {
    width: "100%", height: "100%",
    objectFit: activeSegment.clip.fit === "fill" ? "cover" as const : "contain" as const,
    objectPosition: `${(activeSegment.clip.cropX ?? .5) * 100}% ${(activeSegment.clip.cropY ?? .5) * 100}%`,
    transform: activeSegment.clip.fit === "fill" ? `scale(${activeSegment.clip.cropScale || 1})` : undefined,
  } : undefined;

  if (screen === "start") return <div className="page edit-studio-launch">
    <header><div className="eyebrow"><span/> LIGHTWEIGHT VIDEO EDITOR</div><h1>EDIT STUDIO</h1><p>{l("自動剪輯先行，簡單微調其次。兩種開始方式共用同一個專案與時間軸。", "Automatic editing first, simple fine-tuning second. Both starting points share one project and timeline.", "自動編集を先に、簡単な微調整を次に。どちらも同じプロジェクトとタイムラインを使います。")}</p></header>
    <div className="edit-launch-cards"><button onClick={openAuto}><span>✦</span><div><b>AUTO EDIT</b><p>{l("加入相片、影片和音樂，建立可編輯的節拍同步初剪。", "Add photos, videos and music for an editable beat-synced first cut.", "写真・動画・音楽から編集可能なビート同期初稿を作成。")}</p></div><em>{l("最快", "FASTEST", "最速")}</em></button><button onClick={() => void startManual()}><span>✂</span><div><b>MANUAL PROJECT</b><p>{l("從空白時間軸開始，自己安排畫面、文字和音樂。", "Start with an empty timeline and arrange visuals, text and music yourself.", "空のタイムラインから映像・文字・音楽を配置。")}</p></div></button></div>
    <div className="project-launch-actions"><button onClick={() => void openProject()}>▣ {l("開啟專案", "OPEN PROJECT", "プロジェクトを開く")}</button>{recovery && <button className="recover" onClick={() => void loadProjectState(recovery)}>↺ {l("復原上次專案", "RECOVER LAST PROJECT", "前回のプロジェクトを復元")}</button>}</div>
    {!!recentProjects.length && <section className="recent-projects"><h2>{l("最近專案", "RECENT PROJECTS", "最近のプロジェクト")}</h2>{recentProjects.map((recent) => <button key={recent.path} onClick={() => void openProject(recent.path)}><span>▣</span><div><b>{recent.name}</b><small>{recent.updatedAt || fileName(recent.path)}</small></div><i>›</i></button>)}</section>}
  </div>;

  if (screen === "auto") return <div className="page auto-edit-setup">
    <button className="back-button" onClick={() => setScreen("start")}>← {l("返回", "BACK", "戻る")}</button><header className="workspace-header"><span className="tool-icon large">✦</span><div><div className="eyebrow"><span/> AUTO EDIT · FIRST CUT</div><h1>AUTO EDIT</h1><p>{l("分析節拍和素材，完成後會直接進入可自由修改的 Edit Studio。", "Analyze music and media, then continue directly in the fully editable Edit Studio.", "音楽と素材を解析し、編集可能な Edit Studio へ進みます。")}</p></div></header>
    <div className="auto-setup-grid"><section><h2>1 · {l("相片＋影片", "PHOTOS + VIDEOS", "写真＋動画")}</h2><DropZone files={project.mediaBin} onFiles={(paths) => commit((current) => ({ ...current, mediaBin: paths.filter((path) => mediaPattern.test(path)) }))} multi language={settings.language}/><button onClick={() => void importMedia(false)}>＋ {l("加入更多媒體", "ADD MORE MEDIA", "素材を追加")}</button></section><section><h2>2 · {l("音樂", "MUSIC", "音楽")}</h2><button className="music-picker" onClick={() => void addMusic()}>♫ <span>{project.musicTrack.length ? project.musicTrack.map((item) => fileName(item.source)).join(" · ") : l("加入背景音樂", "ADD BACKGROUND MUSIC", "BGMを追加")}</span></button><h2>3 · {l("建立精華", "CREATE HIGHLIGHT", "ハイライト作成")}</h2><div className="highlight-lengths">{[15,30,60,90].map((seconds) => <button key={seconds} className={target === seconds ? "active" : ""} onClick={() => setTarget(seconds)}>{seconds} SEC</button>)}</div><label>{l("風格", "STYLE", "スタイル")}<select value={project.style} onChange={(event) => commit((current) => ({ ...current, style: event.target.value }))}><option value="auto">AUTO</option><option value="energetic">ENERGETIC</option><option value="cinematic">CINEMATIC</option><option value="memories">MEMORIES</option></select></label><button className="pixel-button primary" disabled={busy} onClick={() => void runAuto(false)}>{busy ? l("本機分析中…", "ANALYZING LOCALLY…", "ローカル解析中…") : "CREATE FIRST CUT"}</button></section></div>{error && <div className="notice error">{error}</div>}
  </div>;

  return <div className="page edit-studio">
    <header className="studio-topbar"><button onClick={() => setScreen("start")}>← HOME</button><input aria-label="Project name" value={project.name} onChange={(event) => commit((current) => ({ ...current, name: event.target.value }))}/><span>{saved ? l("已儲存", "SAVED", "保存済み") : l("自動儲存中", "AUTOSAVED", "自動保存")}</span><button onClick={undo} disabled={!past.current.length}>↶ UNDO</button><button onClick={redo} disabled={!future.current.length}>↷ REDO</button><button onClick={() => void openProject()}>OPEN</button><button onClick={() => void saveProject(false)}>SAVE</button><button onClick={() => void saveProject(true)}>SAVE AS</button><PixieHelpButton optionId="project-save"/><button className="remix-button" disabled={busy || project.mode !== "auto"} onClick={() => void runAuto(true)}>↻ REMIX</button><button className="pixel-button primary" onClick={() => void exportProject()}>⚡ EXPORT</button></header>
    {!!missing.length && <section className="missing-media"><b>{l("找不到媒體", "MISSING MEDIA", "素材が見つかりません")}</b>{missing.map((path) => <button key={path} onClick={() => void relink(path)}><span>{fileName(path)}</span><em>RELINK</em></button>)}</section>}
    <div className="studio-layout">
        <aside className="media-bin"><header><div><b>MEDIA BIN</b><small>{project.mediaBin.length} ITEMS</small></div><button onClick={() => void importMedia(false)}>＋ IMPORT</button></header><div>{project.mediaBin.map((path) => { const used = project.visualTrack.some((clip) => clip.source === path); return <button key={path} draggable onDragStart={(event) => event.dataTransfer.setData("application/x-pmt-media", path)} className={used ? "used" : "unused"} onDoubleClick={() => void createClips([path]).then((clips) => commit((current) => ({ ...current, visualTrack: withOrder([...current.visualTrack, ...clips]) })))}><span>{imagePattern.test(path) ? "▧" : "▶"}</span><div><b>{fileName(path)}</b><small>{used ? l("已使用", "USED", "使用中") : l("未使用 · 拖動或雙擊加入", "UNUSED · DRAG OR DOUBLE-CLICK", "未使用 · ドラッグまたはダブルクリック")}</small></div></button>; })}</div><footer><button onClick={() => commit((current) => ({ ...current, mediaBin: current.mediaBin.filter((path) => current.visualTrack.some((clip) => clip.source === path)) }))}>{l("移除未使用素材", "REMOVE UNUSED", "未使用を削除")}</button><button onClick={() => void importMedia(true)}>＋ {l("加入時間軸", "ADD TO TIMELINE", "タイムラインへ追加")}</button></footer></aside>
      <main className="studio-main">
        <div className="studio-preview" ref={previewRef} style={{ aspectRatio: project.aspectRatio.replace(":", "/") }}>
          {activeSegment ? activeSegment.clip.kind === "video" && !previewFailed ? <video key={previewSource} ref={videoRef} src={convertFileSrc(previewSource || activeSegment.clip.source)} style={previewMediaStyle} muted={activeSegment.clip.volume <= 0} playsInline onError={()=>{if(proxy?.path){setProxy(undefined);}else{setPreviewFailed(true);}}}/> : <img src={convertFileSrc(activeSegment.clip.thumbnailPath || activeSegment.clip.source)} style={previewMediaStyle} className={`motion-${activeSegment.clip.motion}`} alt="Preview fallback"/> : <div className="empty-preview"><span>＋</span><b>{l("從素材箱加入片段", "ADD A CLIP FROM THE MEDIA BIN", "メディアビンからクリップを追加")}</b></div>}
          {project.safeArea && (
            <div className={`studio-safe-area ratio-${project.aspectRatio.replace(":", "x")}`}/>
          )}
          {previewText.map((text) => <div key={text.id} className={`preview-text ${text.id === selectedTextId ? "selected" : ""}`} style={{ left: `${text.x*100}%`, top: `${text.y*100}%`, fontFamily: text.fontFamily, fontSize: `${Math.max(12, text.fontSize/3)}px`, fontWeight: text.bold ? 700 : 400, fontStyle: text.italic ? "italic" : "normal", textAlign: text.align, color: text.color, ...textPreviewMotion(text,playhead), WebkitTextStroke: `${text.outline/2}px #000`, textShadow: text.shadow ? `0 ${text.shadow}px ${text.shadow*2}px #000` : undefined, background: text.background ? "rgba(0,0,0,.58)" : undefined }} onClick={(event) => { event.stopPropagation(); setSelectedTextId(text.id); }} onPointerDown={(event) => { event.currentTarget.setPointerCapture(event.pointerId); beginGesture(); explainContext("edit-text-move", "MOVE TEXT"); }} onPointerMove={(event) => { if (!event.currentTarget.hasPointerCapture(event.pointerId) || !previewRef.current) return; const box=previewRef.current.getBoundingClientRect(); setSelectedTextId(text.id); live((current) => ({ ...current, textTrack: current.textTrack.map((item) => item.id === text.id ? { ...item, x: Math.max(.03,Math.min(.97,(event.clientX-box.left)/box.width)), y: Math.max(.05,Math.min(.95,(event.clientY-box.top)/box.height)) } : item) })); }} onPointerUp={(event) => { event.currentTarget.releasePointerCapture(event.pointerId); endGesture(); }}>{text.text}<i/></div>)}
        </div>
        <div className="studio-transport"><button onClick={() => setPlaying((value) => !value)}>{playing ? "Ⅱ PAUSE" : "▶ PLAY"}</button><input type="range" min="0" max={Math.max(.1,totalDuration)} step=".02" value={Math.min(playhead,totalDuration)} onChange={(event) => seek(Number(event.target.value))}/><time>{formatTime(playhead)} / {formatTime(totalDuration)}</time><label>PREVIEW <PixieHelpButton optionId="preview-proxy"/><select value={project.previewQuality} onChange={(event) => commit((current) => ({ ...current, previewQuality: event.target.value as EditProject["previewQuality"] }))}><option value="auto">AUTO</option><option value="low">LOW</option><option value="medium">MEDIUM</option><option value="high">HIGH</option></select></label><button className={project.safeArea ? "active" : ""} onClick={() => commit((current) => ({ ...current, safeArea: !current.safeArea }))}>SAFE AREA</button></div>
      </main>
      <aside className="studio-inspector">
        {selectedText ? <TextInspector text={selectedText} language={settings.language} onChange={(patch) => updateText(patch)} onDelete={() => { commit((current) => ({ ...current, textTrack: current.textTrack.filter((text) => text.id !== selectedText.id) })); setSelectedTextId(""); }} onDuplicate={() => { const copy={...selectedText,id:crypto.randomUUID(),start:Math.min(totalDuration,selectedText.start+.5)}; commit((current) => ({...current,textTrack:[...current.textTrack,copy]})); setSelectedTextId(copy.id); }}/>
        : selectedClip ? <><header><b>{selectedClip.kind.toUpperCase()} CLIP</b><span>{selectedClip.timelineDuration.toFixed(1)}s</span></header><div className="inspector-actions">{selectedClip.kind === "video" && <><button onClick={() => setClipPanel("trim")}>✂ TRIM</button><button onClick={splitClip}>┆ SPLIT</button><button onClick={() => setClipPanel("speed")}>» SPEED</button><button onClick={() => setClipPanel("volume")}>♫ VOLUME</button>{!!selectedClip.suggestedIns.length&&<button onClick={tryAnotherMoment}>↻ TRY ANOTHER MOMENT</button>}</>} {selectedClip.kind === "photo" && <button onClick={() => setClipPanel("photo")}>▧ PHOTO</button>}<button onClick={() => setClipPanel("transition")}>◇ CUT</button><button className={selectedClip.locked ? "active" : ""} onClick={() => updateClip({locked:!selectedClip.locked})}>● LOCK</button><button onClick={() => void replaceClip()}>⇄ REPLACE</button><button className="danger" onClick={deleteClip}>× DELETE</button></div>
          {clipPanel === "trim" && selectedClip.kind === "video" && <div className="inspector-panel"><b>{l("拖動左右兩邊保留需要範圍", "DRAG BOTH SIDES TO KEEP THE MOMENT", "左右をドラッグして範囲を選択")}</b><div className="trim-mini"><span style={{left:`${selectedClip.sourceStart/selectedClip.sourceMediaDuration*100}%`,right:`${100-selectedClip.sourceOut/selectedClip.sourceMediaDuration*100}%`}}/></div><input type="range" min="0" max={selectedClip.sourceOut-.3} step=".05" value={selectedClip.sourceStart} onPointerDown={beginGesture} onChange={(event)=>{const sourceStart=Number(event.target.value);const timelineDuration=(selectedClip.sourceOut-sourceStart)/selectedClip.speed;updateClip({sourceStart,sourceIn:sourceStart,timelineDuration,duration:timelineDuration},true);}} onPointerUp={endGesture}/><input type="range" min={selectedClip.sourceStart+.3} max={selectedClip.sourceMediaDuration} step=".05" value={selectedClip.sourceOut} onPointerDown={beginGesture} onChange={(event)=>{const sourceOut=Number(event.target.value);const timelineDuration=(sourceOut-selectedClip.sourceStart)/selectedClip.speed;updateClip({sourceOut,timelineDuration,duration:timelineDuration},true);}} onPointerUp={endGesture}/></div>}
          {clipPanel === "speed" && <div className="inspector-panel choices">{[.5,1,1.5,2,4].map((speed)=><button key={speed} className={selectedClip.speed===speed?"active":""} onClick={()=>{const timelineDuration=(selectedClip.sourceOut-selectedClip.sourceStart)/speed;updateClip({speed,timelineDuration,duration:timelineDuration});}}>{speed}×</button>)}</div>}
          {clipPanel === "volume" && <div className="inspector-panel"><label>VOLUME<input type="range" min="0" max="1.5" step=".05" value={selectedClip.volume} onPointerDown={beginGesture} onChange={(event)=>updateClip({volume:Number(event.target.value)},true)} onPointerUp={endGesture}/></label><button onClick={()=>updateClip({volume:selectedClip.volume?0:.8})}>{selectedClip.volume?"MUTE":"UNMUTE"}</button><label>FADE IN<input type="range" min="0" max="3" step=".1" value={selectedClip.audioFadeIn||0} onPointerDown={beginGesture} onChange={(event)=>updateClip({audioFadeIn:Number(event.target.value)},true)} onPointerUp={endGesture}/></label><label>FADE OUT<input type="range" min="0" max="3" step=".1" value={selectedClip.audioFadeOut||0} onPointerDown={beginGesture} onChange={(event)=>updateClip({audioFadeOut:Number(event.target.value)},true)} onPointerUp={endGesture}/></label></div>}
          {clipPanel === "photo" && <div className="inspector-panel"><div className="choices">{[1.5,3,5].map((duration)=><button key={duration} className={Math.abs(selectedClip.timelineDuration-duration)<.1?"active":""} onClick={()=>updateClip({duration,timelineDuration:duration,sourceOut:duration})}>{duration===1.5?"SHORT":duration===3?"NORMAL":"LONG"}</button>)}</div><label>FIT / FILL<select value={selectedClip.fit} onChange={(event)=>updateClip({fit:event.target.value as MontageClip["fit"]})}><option value="fit">FIT</option><option value="fill">FILL / CROP</option></select></label>{selectedClip.fit==="fill"&&<><label>CROP X<input type="range" min="0" max="1" step=".01" value={selectedClip.cropX} onPointerDown={beginGesture} onChange={(event)=>updateClip({cropX:Number(event.target.value)},true)} onPointerUp={endGesture}/></label><label>CROP Y<input type="range" min="0" max="1" step=".01" value={selectedClip.cropY} onPointerDown={beginGesture} onChange={(event)=>updateClip({cropY:Number(event.target.value)},true)} onPointerUp={endGesture}/></label><label>ZOOM<input type="range" min="1" max="2" step=".05" value={selectedClip.cropScale} onPointerDown={beginGesture} onChange={(event)=>updateClip({cropScale:Number(event.target.value)},true)} onPointerUp={endGesture}/></label></>}<label>MOTION<select value={selectedClip.motion} onChange={(event)=>updateClip({motion:event.target.value as MontageClip["motion"]})}><option value="auto">AUTO</option><option value="zoom-in">ZOOM IN</option><option value="zoom-out">ZOOM OUT</option><option value="pan-left">PAN LEFT</option><option value="pan-right">PAN RIGHT</option><option value="still">STILL</option></select></label></div>}
          {clipPanel === "transition" && <div className="inspector-panel choices"><button className="active" onClick={()=>updateClip({transition:"cut",transitionDuration:0})}>CUT</button><small>{l("此版本只顯示預覽與輸出完全一致的硬切。", "Only frame-accurate cuts are exposed in this reliability release.", "この版ではプレビューと出力が一致するカットのみ表示します。")}</small></div>}</>
        : <div className="inspector-empty"><span>✦</span><b>{l("選擇片段或文字", "SELECT A CLIP OR TEXT", "クリップまたは文字を選択")}</b></div>}
      </aside>
    </div>
    <section className="studio-timeline">
      <div className="timeline-ruler"><span style={{left:`${playhead/Math.max(.1,totalDuration)*100}%`}}/>{Array.from({length:6},(_,index)=><i key={index} style={{left:`${index*20}%`}}>{formatTime(totalDuration*index/5)}</i>)}</div>
      <div className="track visual-track"><header><b>VISUAL</b><button onClick={() => void importMedia(true)}>＋</button></header><div onDragOver={(event)=>event.preventDefault()} onDrop={(event)=>{const path=event.dataTransfer.getData("application/x-pmt-media");if(path)void createClips([path]).then((clips)=>{commit((current)=>({...current,visualTrack:withOrder([...current.visualTrack,...clips])}));setSelectedClipId(clips[0]?.id||"");});}}>{project.visualTrack.map((clip,index)=><button key={clip.id} draggable onDragStart={(event)=>{event.dataTransfer.setData("application/x-pmt-clip",String(index));setDragClip(index);}} onDragOver={(event)=>event.preventDefault()} onDrop={()=>{if(dragClip==null||dragClip===index)return;const next=[...project.visualTrack];const[moved]=next.splice(dragClip,1);next.splice(index,0,moved);commit((current)=>({...current,visualTrack:withOrder(next)}));setDragClip(undefined);}} className={clip.id===selectedClipId?"selected":""} style={{flexGrow:Math.max(.5,clip.duration)}} onClick={()=>{setSelectedClipId(clip.id);setSelectedTextId("");seek(layout[index]?.start||0);}}><span style={{backgroundImage:`url(${convertFileSrc(clip.thumbnailPath||clip.source)})`}}/><b>{fileName(clip.source)}</b><small>{clip.duration.toFixed(1)}s {clip.locked?"●":""}</small></button>)}</div></div>
      <div className="track text-track">
        <header><b>TEXT</b><button onClick={addText}>＋</button></header>
        <div
          ref={textTrackRef}
          onPointerMove={(event) => {
            const gesture = textGesture.current;
            const box = textTrackRef.current?.getBoundingClientRect();
            if (!gesture || !box) return;
            const time = Math.max(0, Math.min(totalDuration, ((event.clientX - box.left) / box.width) * totalDuration));
            const text = project.textTrack.find((item) => item.id === gesture.id);
            if (!text) return;
            setSelectedTextId(text.id);
            const change = (current: EditProject) => ({ ...current, textTrack: current.textTrack.map((item) => {
              if (item.id !== text.id) return item;
              if (gesture.mode === "move") return { ...item, start: Math.max(0, Math.min(totalDuration - item.duration, time - gesture.offset)) };
              if (gesture.mode === "left") { const end = item.start + item.duration; const start = Math.min(end - .2, time); return { ...item, start, duration: end - start }; }
              return { ...item, duration: Math.max(.2, time - item.start) };
            }) });
            live(change);
          }}
          onPointerUp={() => { textGesture.current = undefined; endGesture(); }}
          onPointerLeave={() => { if (textGesture.current) { textGesture.current = undefined; endGesture(); } }}
        >
          {project.textTrack.map((text) => <button
            key={text.id}
            className={text.id === selectedTextId ? "selected" : ""}
            style={{ left: `${text.start / Math.max(.1, totalDuration) * 100}%`, width: `${text.duration / Math.max(.1, totalDuration) * 100}%` }}
            onClick={() => { setSelectedTextId(text.id); setSelectedClipId(""); }}
            onPointerDown={(event) => {
              const box = textTrackRef.current?.getBoundingClientRect();
              if (!box) return;
              setSelectedTextId(text.id); beginGesture();
              textGesture.current = { id: text.id, mode: "move", offset: ((event.clientX - box.left) / box.width) * totalDuration - text.start };
            }}
          >
            <i className="left" onPointerDown={(event) => { event.stopPropagation(); setSelectedTextId(text.id); beginGesture(); textGesture.current = { id: text.id, mode: "left", offset: 0 }; }}/>
            <span>{text.text}</span>
            <i className="right" onPointerDown={(event) => { event.stopPropagation(); setSelectedTextId(text.id); beginGesture(); textGesture.current = { id: text.id, mode: "right", offset: 0 }; }}/>
          </button>)}
        </div>
      </div>
      <div className="track music-track"><header><b>MUSIC</b><button onClick={() => void addMusic()}>＋</button></header><div className="music-wave"><span style={{width:`${musicClip?100:0}%`}}>{musicClip ? fileName(musicClip.source) : l("加入音樂", "ADD MUSIC", "音楽を追加")}</span></div>{musicClip && <aside><label>VOL<input type="range" min="0" max="1" step=".05" value={musicClip.volume} onPointerDown={beginGesture} onChange={(event)=>updateMusic({volume:Number(event.target.value)},true)} onPointerUp={endGesture}/></label><label>{l("音樂起點", "MUSIC START", "音楽開始")}<input type="range" min="0" max={Math.max(0,musicClip.sourceDuration-musicClip.timelineDuration)} step=".1" value={musicClip.sourceStart} onPointerDown={beginGesture} onChange={(event)=>updateMusic({sourceStart:Number(event.target.value)},true)} onPointerUp={endGesture}/></label><label>FADE IN<input type="range" min="0" max="5" step=".1" value={musicClip.fadeIn} onPointerDown={beginGesture} onChange={(event)=>updateMusic({fadeIn:Number(event.target.value)},true)} onPointerUp={endGesture}/></label><label>FADE OUT<input type="range" min="0" max="5" step=".1" value={musicClip.fadeOut} onPointerDown={beginGesture} onChange={(event)=>updateMusic({fadeOut:Number(event.target.value)},true)} onPointerUp={endGesture}/></label><div className="auto-ducking-control"><button className={project.autoDucking?"active":""} onClick={()=>commit((current)=>({...current,autoDucking:!current.autoDucking}))}>AUTO DUCKING</button><PixieHelpButton optionId="auto-ducking"/></div></aside>}</div>
      {project.autoEditState && <div className="editor-waveform">{project.autoEditState.music.energy.map((point,index)=><i key={index} style={{height:`${Math.max(6,point.value*100)}%`}}/>)}{project.autoEditState.music.strongBeats.map((beat,index)=><b key={index} style={{left:`${beat/Math.max(.1,totalDuration)*100}%`}}/>)}</div>}
    </section>
    <footer className="studio-status"><span>{project.aspectRatio} · {project.outputSize}</span><label>ASPECT<select value={project.aspectRatio} onChange={(event)=>{const aspect=event.target.value as EditProject["aspectRatio"];commit((current)=>({...current,aspectRatio:aspect,outputSize:aspect==="9:16"?"1080x1920":aspect==="1:1"?"1080x1080":"1920x1080"}));}}><option>16:9</option><option>9:16</option><option>1:1</option></select></label><span>{project.visualTrack.length} CLIPS · {project.textTrack.length} TEXT · {formatTime(totalDuration)}</span></footer>
    {musicClip && musicProxy?.source === musicClip.source && <audio ref={musicRef} src={convertFileSrc(musicProxy.path)} preload="metadata"/>}{error&&<div className="notice error studio-error">{error}</div>}
  </div>;
}

function TextInspector({ text, language, onChange, onDelete, onDuplicate }: { text: EditTextClip; language: string; onChange: (patch: Partial<EditTextClip>) => void; onDelete: () => void; onDuplicate: () => void }) {
  const l = (zh: string, en: string, ja: string) => localized(language, zh, en, ja);
  return <div className="text-inspector"><header><b>TEXT TRACK</b><PixieHelpButton optionId="project-save"/></header><textarea value={text.text} onChange={(event)=>onChange({text:event.target.value})}/><div className="quick-position"><button onClick={()=>onChange({y:.16})}>TOP</button><button onClick={()=>onChange({x:.5,y:.5})}>CENTER</button><button onClick={()=>onChange({y:.84})}>BOTTOM</button></div><label>{l("字型", "FONT", "フォント")}<select value={text.fontFamily} onChange={(event)=>onChange({fontFamily:event.target.value})}><option>Microsoft JhengHei</option><option>Yu Gothic UI</option><option>Segoe UI</option><option>Arial</option></select></label><label>{l("大小", "SIZE", "サイズ")}<input type="range" min="18" max="160" value={text.fontSize} onChange={(event)=>onChange({fontSize:Number(event.target.value)})}/><b>{text.fontSize}</b></label><div className="text-style-buttons"><button className={text.bold?"active":""} onClick={()=>onChange({bold:!text.bold})}><b>B</b></button><button className={text.italic?"active":""} onClick={()=>onChange({italic:!text.italic})}><i>I</i></button>{(["left","center","right"] as const).map((align)=><button key={align} className={text.align===align?"active":""} onClick={()=>onChange({align})}>{align[0].toUpperCase()}</button>)}</div><label>COLOR<input type="color" value={text.color} onChange={(event)=>onChange({color:event.target.value})}/></label><label>OPACITY<input type="range" min=".1" max="1" step=".05" value={text.opacity} onChange={(event)=>onChange({opacity:Number(event.target.value)})}/></label><label>OUTLINE<input type="range" min="0" max="8" step=".5" value={text.outline} onChange={(event)=>onChange({outline:Number(event.target.value)})}/></label><label>SHADOW<input type="range" min="0" max="8" step=".5" value={text.shadow} onChange={(event)=>onChange({shadow:Number(event.target.value)})}/></label><button className={text.background?"active":""} onClick={()=>onChange({background:!text.background})}>BACKGROUND BOX</button><label>ANIMATION<select value={text.animation} onChange={(event)=>onChange({animation:event.target.value as EditTextClip["animation"]})}><option value="none">NONE</option><option value="fade">FADE</option><option value="slide">SLIDE</option><option value="pop">POP</option></select></label><div className="text-fades"><label>FADE IN<input type="number" min="0" max="3" step=".1" value={text.fadeIn} onChange={(event)=>onChange({fadeIn:Number(event.target.value)})}/></label><label>FADE OUT<input type="number" min="0" max="3" step=".1" value={text.fadeOut} onChange={(event)=>onChange({fadeOut:Number(event.target.value)})}/></label></div><footer><button onClick={onDuplicate}>⧉ {l("複製", "DUPLICATE", "複製")}</button><button className="danger" onClick={onDelete}>× {l("刪除", "DELETE", "削除")}</button></footer></div>;
}
