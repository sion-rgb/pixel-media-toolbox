import { useEffect, useMemo, useRef, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { analyzeSmartMontage, chooseFiles, inspectMedia } from "../services/bridge";
import type { AppSettings, MontageAnalysisResult, MontageClip, ToolDefinition } from "../types";
import type { EnqueueSpec } from "../hooks/useQueue";
import { DropZone } from "./DropZone";
import { fileName, formatTime } from "../utils/format";
import { localized, t, toolDescription, toolTitle } from "../i18n";
import { explainContext } from "../data/pixieHelp";
import { PixieHelpButton } from "./PixieHelpButton";
import { normalizeVisualClip, reflowVisualTrack, transitionOverlap } from "../editing/composition";

export type SmartMontageProps = {
  tool: ToolDefinition;
  files: string[];
  onFiles: (files: string[]) => void;
  settings: AppSettings;
  enqueue: (spec: EnqueueSpec) => Promise<void>;
  onBack: () => void;
};

type ClipTool = "trim" | "speed" | "volume" | "duration" | "motion" | "transition" | "advanced";
const audioPattern = /[.](mp3|wav|m4a|aac|flac|ogg|opus|aiff?|alac|wma|ac3|eac3|ape|mka)$/i;
const imagePattern = /[.](jpe?g|png|webp|avif|heic|heif|hif|tiff?|bmp|gif)$/i;
const mediaPattern = /[.](mp4|mov|mkv|avi|webm|m4v|mpg|mpeg|mts|m2ts|ts|vob|mxf|wmv|flv|3gp|h264|264|h265|265|hevc|jpe?g|png|webp|avif|heic|heif|hif|tiff?|bmp|gif)$/i;

function normalizeClip(clip: MontageClip): MontageClip {
  return normalizeVisualClip(clip);
}
function withOrder(clips: MontageClip[]) {
  return reflowVisualTrack(clips);
}
function clipPreview(clip: MontageClip) {
  return convertFileSrc(clip.thumbnailPath || clip.source);
}
export function SmartMontageWorkspace({ tool, files, onFiles, settings, enqueue, onBack }: SmartMontageProps) {
  const l = (zh: string, en: string, ja: string) => localized(settings.language, zh, en, ja);
  const [music, setMusic] = useState<string[]>([]);
  const [style, setStyle] = useState("auto");
  const [target, setTarget] = useState("30");
  const [customTarget, setCustomTarget] = useState(45);
  const [size, setSize] = useState("1920x1080");
  const [fit, setFit] = useState("blur");
  const [hdrMode, setHdrMode] = useState("preserve");
  const [quality, setQuality] = useState("balanced");
  const [analysis, setAnalysis] = useState<MontageAnalysisResult>();
  const [timeline, setTimeline] = useState<MontageClip[]>([]);
  const [selectedId, setSelectedId] = useState("");
  const [clipTool, setClipTool] = useState<ClipTool>();
  const [playhead, setPlayhead] = useState(0);
  const [playing, setPlaying] = useState(false);
  const [videoFailed, setVideoFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [dragging, setDragging] = useState<number>();
  const videoRef = useRef<HTMLVideoElement>(null);
  const musicRef = useRef<HTMLAudioElement>(null);
  const media = useMemo(() => files.filter((path) => mediaPattern.test(path)), [files]);
  const targetSeconds = target === "full" ? 0 : target === "custom" ? customTarget : Number(target);
  const layout = useMemo(() => {
    let cursor = 0;
    return timeline.map((clip, index) => {
      if (index > 0) cursor = Math.max(0, cursor - transitionOverlap(clip));
      const start = cursor;
      const end = start + Math.max(0.3, clip.duration);
      cursor = end;
      return { clip, index, start, end };
    });
  }, [timeline]);
  const totalDuration = layout[layout.length - 1]?.end || 0;
  const activeSegment = layout.find(({ start, end }) => playhead >= start && playhead < end) || layout[layout.length - 1];
  const selectedIndex = timeline.findIndex((clip) => clip.id === selectedId);
  const selectedClip = timeline[selectedIndex];

  const addMusic = async () => {
    const picked = await chooseFiles(true);
    setMusic((current) => [...current, ...picked.filter((path) => audioPattern.test(path))]);
  };
  const addMedia = async () => {
    const picked = await chooseFiles(true);
    if (picked.length) onFiles([...media, ...picked.filter((path) => mediaPattern.test(path))]);
  };
  const addClips = async () => {
    const picked = (await chooseFiles(true)).filter((path) => mediaPattern.test(path));
    if (!picked.length) return;
    const created = await Promise.all(picked.map(async (source, offset): Promise<MontageClip> => {
      const kind = imagePattern.test(source) ? "photo" : "video";
      const inspected = kind === "video"
        ? await inspectMedia(source, settings.ffprobePath).catch(() => undefined)
        : undefined;
      const sourceDuration = kind === "photo" ? 3 : Math.max(0.3, inspected?.duration || 3);
      const duration = Math.min(3, sourceDuration);
      return {
        id: `manual-${Date.now()}-${offset}`,
        source, kind, order: timeline.length + offset, duration,
        sourceIn: 0, sourceOut: duration, sourceDuration,
        timelineStart: 0, timelineDuration: duration, sourceStart: 0, sourceMediaDuration: sourceDuration,
        speed: 1, volume: 0, motion: "auto", transition: "crossfade",
        transitionDuration: 0, locked: false, score: 1,
        suggestedIns: [], reason: "manual addition",
      };
    }));
    onFiles([...media, ...picked]);
    setTimeline((current) => withOrder([...current, ...created]));
    setSelectedId(created[0].id);
    setClipTool(undefined);
    setPlaying(false);
  };
  const updateClip = (index: number, patch: Partial<MontageClip>) => {
    setTimeline((current) => withOrder(current.map((clip, position) => {
      if (position !== index) return clip;
      const sourceStart = patch.sourceStart ?? patch.sourceIn ?? clip.sourceStart;
      const timelineDuration = patch.timelineDuration ?? patch.duration ?? clip.timelineDuration;
      const sourceMediaDuration = patch.sourceMediaDuration ?? patch.sourceDuration ?? clip.sourceMediaDuration;
      return normalizeClip({ ...clip, ...patch, sourceStart, timelineDuration, sourceMediaDuration,
        duration: timelineDuration, sourceIn: sourceStart, sourceDuration: sourceMediaDuration,
        sourceOut: patch.sourceOut ?? sourceStart + timelineDuration * (patch.speed ?? clip.speed) });
    })));
  };
  const autoEdit = async (remix = false) => {
    setPlaying(false);
    setBusy(true);
    setError("");
    window.dispatchEvent(new CustomEvent("pixie-state", { detail: "media-analysis" }));
    const notice = window.setTimeout(() => window.dispatchEvent(new CustomEvent("pixie-state", { detail: "music-analysis" })), 900);
    try {
      const result = await analyzeSmartMontage({
        media, music, targetDuration: targetSeconds, style,
        lockedClips: remix ? timeline.filter((clip) => clip.locked) : [],
        ffmpegPath: settings.ffmpegPath, ffprobePath: settings.ffprobePath,
        hardwareAcceleration: settings.hardwareAcceleration,
      });
      const next = withOrder(result.timeline);
      setAnalysis(result);
      setTimeline(next);
      setSelectedId(next[0]?.id || "");
      setClipTool(undefined);
      setPlayhead(0);
      explainContext(remix ? "montage-remix" : "montage-ready", remix ? "REMIX" : "AUTO EDIT READY");
    } catch (reason) {
      setError(String(reason));
    } finally {
      window.clearTimeout(notice);
      setBusy(false);
    }
  };
  const replaceClip = async (index: number) => {
    const picked = await chooseFiles(false);
    if (!picked[0] || !mediaPattern.test(picked[0])) return;
    const kind = imagePattern.test(picked[0]) ? "photo" : "video";
    const inspected = kind === "video"
      ? await inspectMedia(picked[0], settings.ffprobePath).catch(() => undefined)
      : undefined;
    const sourceDuration = kind === "photo"
      ? timeline[index].duration
      : Math.max(0.3, inspected?.duration || timeline[index].duration);
    const duration = Math.min(timeline[index].duration, sourceDuration);
    if (!media.includes(picked[0])) onFiles([...media, picked[0]]);
    updateClip(index, {
      source: picked[0], kind, sourceIn: 0, sourceOut: duration, duration,
      sourceDuration, speed: 1, volume: 0, motion: "auto",
      thumbnailPath: undefined, suggestedIns: [], reason: "manual replacement",
    });
  };
  const anotherSection = (index: number) => {
    const clip = timeline[index];
    if (!clip.suggestedIns.length) return;
    const current = clip.suggestedIns.findIndex((value) => Math.abs(value - clip.sourceIn) < 0.05);
    const next = clip.suggestedIns[(current + 1 + clip.suggestedIns.length) % clip.suggestedIns.length];
    const span = clip.duration * clip.speed;
    updateClip(index, { sourceIn: next, sourceOut: Math.min(clip.sourceDuration || next + span, next + span) });
    explainContext("montage-another", "TRY ANOTHER MOMENT");
  };
  const removeClip = (index: number) => {
    setTimeline((current) => withOrder(current.filter((_, position) => position !== index)));
    setClipTool(undefined);
  };
  const exportDraft = async () => {
    if (!timeline.length) return;
    setPlaying(false);
    window.dispatchEvent(new CustomEvent("pixie-state", { detail: "exporting" }));
    await enqueue({
      action: "video.photo_video", title: "SMART MONTAGE", inputs: [...media, ...music],
      options: { timeline, musicPaths: music, style, targetDuration: totalDuration, size, fit, hdrMode, quality },
      suffix: "smart-montage", extension: "mp4", group: true, outputTitle: "smart-montage",
    });
  };

  const seek = (seconds: number, selectActive = true) => {
    const next = Math.max(0, Math.min(totalDuration, seconds));
    setPlayhead(next);
    const segment = layout.find(({ start, end }) => next >= start && next < end);
    if (segment && selectActive) setSelectedId(segment.clip.id);
    if (segment && videoRef.current) videoRef.current.currentTime = segment.clip.sourceIn + (next - segment.start) * segment.clip.speed;
    if (musicRef.current && Number.isFinite(musicRef.current.duration)) musicRef.current.currentTime = Math.min(next, Math.max(0, musicRef.current.duration - 0.05));
  };
  const selectClip = (index: number) => {
    const segment = layout[index];
    if (!segment) return;
    setPlaying(false);
    setSelectedId(segment.clip.id);
    setClipTool(undefined);
    seek(segment.start, false);
  };
  const togglePlayback = () => {
    if (!totalDuration) return;
    if (playing) {
      setPlaying(false);
      videoRef.current?.pause();
      musicRef.current?.pause();
    } else {
      if (playhead >= totalDuration - 0.05) seek(0);
      setPlaying(true);
    }
  };

  useEffect(() => {
    if (!playing || !totalDuration) return;
    const origin = performance.now();
    const initial = playhead;
    let frame = 0;
    const advance = (now: number) => {
      const next = initial + (now - origin) / 1000;
      if (next >= totalDuration) {
        setPlayhead(totalDuration);
        setPlaying(false);
        return;
      }
      setPlayhead(next);
      frame = window.requestAnimationFrame(advance);
    };
    frame = window.requestAnimationFrame(advance);
    return () => window.cancelAnimationFrame(frame);
  }, [playing, totalDuration]);

  useEffect(() => {
    if (!activeSegment) return;
    setVideoFailed(false);
    if (playing) setSelectedId(activeSegment.clip.id);
    const video = videoRef.current;
    if (video) {
      video.playbackRate = activeSegment.clip.speed;
      const local = Math.max(0, playhead - activeSegment.start);
      const fadeIn = activeSegment.clip.audioFadeIn ? Math.min(1, local / activeSegment.clip.audioFadeIn) : 1;
      const fadeOut = activeSegment.clip.audioFadeOut ? Math.min(1, (activeSegment.clip.duration - local) / activeSegment.clip.audioFadeOut) : 1;
      video.volume = Math.max(0, Math.min(1, activeSegment.clip.volume * Math.min(fadeIn, fadeOut)));
      const expected = activeSegment.clip.sourceIn + local * activeSegment.clip.speed;
      if (!playing || Math.abs(video.currentTime - expected) > .35) video.currentTime = expected;
      if (playing) void video.play().catch(() => setVideoFailed(true));
    }
  }, [activeSegment?.clip.id, activeSegment?.clip.speed, activeSegment?.clip.volume, activeSegment?.clip.audioFadeIn, activeSegment?.clip.audioFadeOut, playhead, playing]);
  useEffect(() => {
    const audio = musicRef.current;
    if (!audio) return;
    audio.volume = activeSegment?.clip.volume && activeSegment.clip.volume > .001 ? .22 : .72;
    if (playing) {
      if (Number.isFinite(audio.duration) && Math.abs(audio.currentTime - playhead) > 0.35) {
        audio.currentTime = Math.min(playhead, Math.max(0, audio.duration - 0.05));
      }
      void audio.play().catch(() => undefined);
    } else audio.pause();
  }, [playing, playhead, activeSegment?.clip.id, activeSegment?.clip.volume]);
  useEffect(() => {
    if (!selectedId || !timeline.some((clip) => clip.id === selectedId)) setSelectedId(timeline[0]?.id || "");
  }, [timeline, selectedId]);

  return (
    <div className="page workspace-page smart-montage">
      <button className="back-button" onClick={onBack}>← {t(settings.language, "common.back")}</button>
      <header className="workspace-header">
        <span className="tool-icon large">{tool.icon}</span>
        <div><div className="eyebrow"><span /> SMART MEDIA · VISUAL EDITOR</div><h1>{toolTitle(settings.language, tool.id, tool.title)}</h1><p>{toolDescription(settings.language, tool.id, tool.description)}</p></div>
      </header>
      <div className="montage-flowline">
        {[l("加入媒體", "DROP MEDIA", "メディア追加"), l("加入音樂", "ADD MUSIC", "音楽追加"), "AUTO EDIT", l("觀看與微調", "WATCH + FINE TUNE", "確認 + 微調整"), l("匯出", "EXPORT", "書き出し")].map((label, index) => (
          <span className={timeline.length ? "done" : index < 2 && media.length && music.length ? "done" : ""} key={label}><b>{index + 1}</b>{label}</span>
        ))}
      </div>

      {!analysis && <>
        <div className="montage-setup">
          <section><div className="step-label"><b>1</b><span>{l("相片 + 影片", "PHOTOS + VIDEOS", "写真 + 動画")}</span></div><DropZone files={media} onFiles={(paths) => onFiles(paths.filter((path) => mediaPattern.test(path)))} multi language={settings.language} hint="MP4 · MOV · MKV · MTS · MXF · HEIC · HEIF · HIF · JPG · PNG…"/><button className="field-button" onClick={addMedia}>＋ {l("加入更多媒體", "ADD MORE MEDIA", "メディアを追加")}</button></section>
          <section><div className="step-label"><b>2</b><span>{l("音樂", "MUSIC", "音楽")}</span></div><div className="music-drop"><span>♫</span><div><strong>{music.length ? music.map(fileName).join(" · ") : l("加入一首或多首音樂", "ADD ONE OR MORE MUSIC TRACKS", "1曲以上の音楽を追加")}</strong><small>{l("本機分析節拍、強拍、能量與段落", "Local beat, onset, energy and section analysis", "ローカルでビート・強拍・エネルギーを解析")}</small></div><button onClick={addMusic}>{t(settings.language, "common.add")}</button></div>{music.length > 0 && <div className="music-list">{music.map((path, index) => <button key={`${path}-${index}`} onClick={() => setMusic((current) => current.filter((_, position) => position !== index))}>♫ {fileName(path)} ×</button>)}</div>}</section>
        </div>
        <section className="auto-edit-panel">
          <div className="step-label"><b>3</b><span>AUTO EDIT</span></div>
          <div className="montage-options"><label><span>{l("風格", "STYLE", "スタイル")} <PixieHelpButton optionId="smart-style" label="SMART MONTAGE STYLE"/></span><div className="segments">{["auto", "energetic", "cinematic", "memories"].map((value) => <button key={value} className={style === value ? "selected" : ""} onClick={() => setStyle(value)}>{value.toUpperCase()}</button>)}</div></label><label><span>{l("目標長度", "TARGET LENGTH", "目標時間")}</span><select value={target} onChange={(event) => setTarget(event.target.value)}><option value="full">FULL SONG</option><option value="15">15 SEC</option><option value="30">30 SEC</option><option value="60">60 SEC</option><option value="90">90 SEC</option><option value="custom">CUSTOM</option></select></label>{target === "custom" && <label><span>{l("秒數", "SECONDS", "秒")}</span><input type="number" min="5" max="1800" value={customTarget} onChange={(event) => setCustomTarget(Number(event.target.value))}/></label>}</div>
          <button className="pixel-button primary start-button" disabled={!media.length || !music.length || busy} onClick={() => autoEdit(false)}>{busy ? l("本機分析中…", "ANALYZING LOCALLY…", "ローカル解析中…") : "AUTO EDIT"}</button>
          <small className="offline-analysis">{l("不會上傳媒體。使用低解析抽樣與快取，不建立大型永久代理檔。", "Nothing is uploaded. Low-resolution samples and cached metadata avoid full-resolution proxy files.", "アップロードしません。低解像度サンプルとキャッシュを使用します。")}</small>{error && <p className="notice error">{error}</p>}
        </section>
      </>}

      {analysis && activeSegment && <section className="montage-visual-editor">
        <header className="editor-global-bar">
          <label><span>{l("風格", "STYLE", "スタイル")} <PixieHelpButton optionId="smart-style" label="SMART MONTAGE STYLE"/></span><select value={style} onChange={(event) => setStyle(event.target.value)}><option value="auto">AUTO</option><option value="energetic">ENERGETIC</option><option value="cinematic">CINEMATIC</option><option value="memories">MEMORIES</option></select></label>
          <button onClick={addMusic}>♫ {l("音樂", "MUSIC", "音楽")}</button>
          <label><span>{l("格式", "FORMAT", "形式")}</span><select value={size} onChange={(event) => setSize(event.target.value)}><option value="1920x1080">16:9 · 1080P</option><option value="1080x1920">9:16 · VERTICAL</option><option value="1080x1080">1:1 · SQUARE</option><option value="3840x2160">16:9 · 4K</option></select></label>
          <button className="remix-button" disabled={busy} onClick={() => autoEdit(true)}>↻ {busy ? l("混音中…", "REMIXING…", "リミックス中…") : "REMIX"}</button>
          <button className="pixel-button primary" onClick={exportDraft}>⚡ {l("匯出", "EXPORT", "書き出し")}</button>
        </header>

        <div className="montage-preview-stage">
          <div className="montage-preview-media">
            {activeSegment.clip.kind === "video" && !videoFailed ? <video key={`${activeSegment.clip.id}-${activeSegment.clip.source}`} ref={videoRef} src={convertFileSrc(activeSegment.clip.source)} poster={clipPreview(activeSegment.clip)} muted={activeSegment.clip.volume <= 0} onError={() => setVideoFailed(true)} playsInline/> : <img key={activeSegment.clip.id} src={clipPreview(activeSegment.clip)} alt={l("目前片段預覽", "Current clip preview", "現在のクリップ")} className={`motion-${activeSegment.clip.motion}`}/>}<div className="preview-safe-frame"/><div className="preview-caption"><b>{activeSegment.clip.kind === "photo" ? "PHOTO" : "VIDEO"}</b><span>{activeSegment.index + 1} / {timeline.length}</span></div><button className="preview-play" onClick={togglePlayback}>{playing ? "Ⅱ" : "▶"}</button>
          </div>
          <div className="preview-transport"><button aria-label={l("上一個片段", "Previous clip", "前のクリップ")} onClick={() => selectClip(Math.max(0, activeSegment.index - 1))}>◀|</button><button className="transport-play" onClick={togglePlayback}>{playing ? l("暫停", "PAUSE", "一時停止") : l("播放", "PLAY", "再生")}</button><button aria-label={l("下一個片段", "Next clip", "次のクリップ")} onClick={() => selectClip(Math.min(timeline.length - 1, activeSegment.index + 1))}>|▶</button><input aria-label="Montage playhead" type="range" min="0" max={Math.max(0.1, totalDuration)} step="0.02" value={Math.min(playhead, totalDuration)} onChange={(event) => seek(Number(event.target.value))}/><time>{formatTime(playhead)} / {formatTime(totalDuration)}</time></div>
          <small className="preview-note">{videoFailed ? l("此格式使用分析縮圖預覽；匯出仍由完整 FFmpeg 引擎處理。", "This format uses its analyzed thumbnail for preview; export still uses the full FFmpeg engine.", "この形式は解析サムネイルで表示し、書き出しはFFmpegで処理します。") : l("即時預覽目前的自動剪輯節奏；最終轉場品質於匯出時套用。", "Live timing preview. Full-quality transitions are applied at export.", "自動編集のタイミングを確認。高品質トランジションは書き出し時に適用します。")}</small>
        </div>
        {music[0] && <audio ref={musicRef} src={convertFileSrc(music[0])} preload="metadata"/>}

        <div className="editor-rhythm-strip"><header><span>♫ {l("音樂節奏", "MUSIC RHYTHM", "音楽リズム")}</span><b>{analysis.music.bpm.toFixed(0)} BPM</b></header><div className="editor-waveform" onClick={(event) => { const box = event.currentTarget.getBoundingClientRect(); seek(((event.clientX - box.left) / box.width) * totalDuration); }}><div className="wave-energy">{analysis.music.energy.map((point, index) => <i key={`${point.time}-${index}`} style={{ height: `${Math.max(8, point.value * 100)}%` }}/>)}</div>{analysis.music.beats.map((beat, index) => <i className="beat-marker" key={`beat-${index}`} style={{ left: `${(beat / Math.max(0.1, totalDuration)) * 100}%` }}/>) }{analysis.music.strongBeats.map((beat, index) => <i className="beat-marker strong" key={`strong-${index}`} style={{ left: `${(beat / Math.max(0.1, totalDuration)) * 100}%` }}/>) }{layout.slice(1).map(({ start, clip }) => <i className="clip-boundary" key={`boundary-${clip.id}`} style={{ left: `${(start / totalDuration) * 100}%` }}/>) }<i className="wave-playhead" style={{ left: `${(playhead / Math.max(0.1, totalDuration)) * 100}%` }}/></div></div>

        <div className="montage-filmstrip" aria-label="Montage clip strip">{timeline.map((clip, index) => <button key={clip.id} className={`montage-film-clip ${clip.id === selectedId ? "selected" : ""}`} draggable onDragStart={() => setDragging(index)} onDragOver={(event) => event.preventDefault()} onDrop={() => { if (dragging == null || dragging === index) return; const next = [...timeline]; const [moved] = next.splice(dragging, 1); next.splice(index, 0, moved); setTimeline(withOrder(next)); setDragging(undefined); }} onClick={() => selectClip(index)}><span className="film-thumb">{clip.kind === "video" && !clip.thumbnailPath ? <video src={convertFileSrc(clip.source)} muted preload="metadata"/> : <img src={clipPreview(clip)} alt=""/>}<b>{clip.kind === "photo" ? "PHOTO" : "VIDEO"}</b>{clip.locked && <em aria-label="Locked">●</em>}</span><small>{clip.duration.toFixed(1)}s</small></button>)}<button className="montage-film-add" onClick={addClips}><b>＋</b><span>{l("加入", "ADD", "追加")}</span></button></div>

        {selectedClip && <div className="clip-context-panel">
          <header><div><b>{selectedClip.kind === "video" ? "VIDEO" : "PHOTO"}</b><span>{l("片段", "CLIP", "クリップ")} {selectedIndex + 1}</span></div><time>{selectedClip.duration.toFixed(1)}s</time></header>
          <div className="clip-tool-row">
            {selectedClip.kind === "video" ? <><button className={clipTool === "trim" ? "active" : ""} onClick={() => { setClipTool("trim"); explainContext("montage-trim", "TRIM"); }}>✂ {l("裁切", "TRIM", "トリム")}</button><button className={clipTool === "speed" ? "active" : ""} onClick={() => { setClipTool("speed"); explainContext("montage-speed", "SPEED"); }}>» {l("速度", "SPEED", "速度")}</button><button onClick={() => anotherSection(selectedIndex)} disabled={!selectedClip.suggestedIns.length}>↻ {l("另一時刻", "TRY ANOTHER MOMENT", "別の場面")}</button><button onClick={() => replaceClip(selectedIndex)}>⇄ {l("取代", "REPLACE", "置換")}</button><button className={clipTool === "volume" ? "active" : ""} onClick={() => setClipTool("volume")}>♫ {l("音量", "VOLUME", "音量")}</button></> : <><button className={clipTool === "duration" ? "active" : ""} onClick={() => setClipTool("duration")}>◷ {l("長度", "DURATION", "長さ")}</button><button className={clipTool === "motion" ? "active" : ""} onClick={() => { setClipTool("motion"); explainContext("montage-motion", "PHOTO MOTION"); }}>↗ {l("動態", "MOTION", "モーション")}</button><button onClick={() => replaceClip(selectedIndex)}>⇄ {l("取代", "REPLACE", "置換")}</button></>}
            <button className={clipTool === "transition" ? "active" : ""} onClick={() => setClipTool("transition")}>◇ {l("轉場", "TRANSITION", "トランジション")}</button><button className={selectedClip.locked ? "active" : ""} onClick={() => { updateClip(selectedIndex, { locked: !selectedClip.locked }); explainContext("montage-lock", "LOCK"); }}>{selectedClip.locked ? "●" : "○"} {l("鎖定", "LOCK", "ロック")}</button><button className="danger" onClick={() => removeClip(selectedIndex)}>× {l("刪除", "DELETE", "削除")}</button>
          </div>

          {clipTool === "trim" && selectedClip.kind === "video" && <div className="trim-visual-panel"><div className="trim-filmstrip">{Array.from({ length: 8 }).map((_, index) => <span key={index} style={{ backgroundImage: `url(${clipPreview(selectedClip)})` }}/>) }<i style={{ left: `${(selectedClip.sourceIn / Math.max(0.1, selectedClip.sourceDuration)) * 100}%`, right: `${100 - (selectedClip.sourceOut / Math.max(0.1, selectedClip.sourceDuration)) * 100}%` }}/></div><div className="dual-range"><input aria-label="Trim in" type="range" min="0" max={Math.max(0.3, selectedClip.sourceDuration)} step="0.05" value={selectedClip.sourceIn} onChange={(event) => { const sourceIn = Math.min(Number(event.target.value), selectedClip.sourceOut - 0.3); updateClip(selectedIndex, { sourceIn, duration: (selectedClip.sourceOut - sourceIn) / selectedClip.speed }); seek(layout[selectedIndex].start, false); }}/><input aria-label="Trim out" type="range" min="0.3" max={Math.max(0.3, selectedClip.sourceDuration)} step="0.05" value={selectedClip.sourceOut} onChange={(event) => { const sourceOut = Math.max(Number(event.target.value), selectedClip.sourceIn + 0.3); updateClip(selectedIndex, { sourceOut, duration: (sourceOut - selectedClip.sourceIn) / selectedClip.speed }); if (videoRef.current) videoRef.current.currentTime = Math.max(selectedClip.sourceIn, sourceOut - 0.05); }}/></div><time>{formatTime(selectedClip.sourceIn)} — {formatTime(selectedClip.sourceOut)}</time></div>}

          {clipTool === "speed" && selectedClip.kind === "video" && <div className="choice-panel">{[0.5, 1, 1.5, 2, 4].map((speed) => <button key={speed} className={selectedClip.speed === speed ? "selected" : ""} onClick={() => updateClip(selectedIndex, { speed, duration: (selectedClip.sourceOut - selectedClip.sourceIn) / speed })}>{speed}×</button>)}</div>}
          {clipTool === "volume" && selectedClip.kind === "video" && <div className="choice-panel">{[[0, l("靜音", "MUTE", "ミュート")], [0.35, l("低", "LOW", "小")], [0.8, l("正常", "NORMAL", "標準")], [1.2, l("突出", "BOOST", "強調")]].map(([volume, label]) => <button key={String(volume)} className={Math.abs(selectedClip.volume - Number(volume)) < 0.01 ? "selected" : ""} onClick={() => updateClip(selectedIndex, { volume: Number(volume) })}>{label}</button>)}</div>}
          {clipTool === "duration" && selectedClip.kind === "photo" && <div className="choice-panel">{[[1.5, l("短", "SHORT", "短い")], [3, l("正常", "NORMAL", "標準")], [5, l("長", "LONG", "長い")]].map(([duration, label]) => <button key={String(duration)} className={Math.abs(selectedClip.duration - Number(duration)) < 0.1 ? "selected" : ""} onClick={() => updateClip(selectedIndex, { duration: Number(duration), sourceOut: Number(duration) })}>{label}<small>{duration}s</small></button>)}</div>}
          {clipTool === "motion" && selectedClip.kind === "photo" && <div className="choice-panel motion-choices">{[["auto", "AUTO"], ["zoom-in", "ZOOM IN"], ["zoom-out", "ZOOM OUT"], ["pan-left", "PAN LEFT"], ["pan-right", "PAN RIGHT"], ["still", l("靜止", "STILL", "静止")]].map(([motion, label]) => <button key={String(motion)} className={selectedClip.motion === motion ? "selected" : ""} onClick={() => updateClip(selectedIndex, { motion: motion as MontageClip["motion"] })}>{label}</button>)}</div>}
          {clipTool === "transition" && <div className="choice-panel transition-choices">{(["cut", "fade", "crossfade", "dissolve", "slide"] as const).map((transition) => <button key={transition} className={selectedClip.transition === transition ? "selected" : ""} onClick={() => updateClip(selectedIndex, { transition })}><i className={`transition-icon ${transition}`}/>{transition.toUpperCase()}</button>)}</div>}

          <details className="clip-advanced" open={clipTool === "advanced"} onToggle={(event) => setClipTool(event.currentTarget.open ? "advanced" : undefined)}><summary>{l("進階", "ADVANCED", "詳細")}</summary><div className="clip-advanced-grid"><label>{l("精確長度", "EXACT DURATION", "正確な長さ")}<input type="number" min="0.3" step="0.05" value={Number(selectedClip.duration.toFixed(2))} onChange={(event) => { const duration = Math.max(0.3, Number(event.target.value)); updateClip(selectedIndex, selectedClip.kind === "video" ? { duration, sourceOut: Math.min(selectedClip.sourceDuration, selectedClip.sourceIn + duration * selectedClip.speed) } : { duration, sourceOut: duration }); }}/></label>{selectedClip.kind === "video" && <><label>IN<input type="number" min="0" max={Math.max(0, selectedClip.sourceOut - 0.3)} step="0.05" value={Number(selectedClip.sourceIn.toFixed(2))} onChange={(event) => { const sourceIn = Math.min(Number(event.target.value), selectedClip.sourceOut - 0.3); updateClip(selectedIndex, { sourceIn, duration: (selectedClip.sourceOut - sourceIn) / selectedClip.speed }); }}/></label><label>OUT<input type="number" min={selectedClip.sourceIn + 0.3} max={selectedClip.sourceDuration} step="0.05" value={Number(selectedClip.sourceOut.toFixed(2))} onChange={(event) => { const sourceOut = Math.max(selectedClip.sourceIn + 0.3, Math.min(selectedClip.sourceDuration, Number(event.target.value))); updateClip(selectedIndex, { sourceOut, duration: (sourceOut - selectedClip.sourceIn) / selectedClip.speed }); }}/></label></>}<label>{l("轉場秒數", "TRANSITION SECONDS", "トランジション秒")}<input type="number" min="0" max="2" step="0.05" value={Number(selectedClip.transitionDuration.toFixed(2))} onChange={(event) => updateClip(selectedIndex, { transitionDuration: Number(event.target.value) })}/></label><div className="clip-metadata"><b>SCORE {Math.round(selectedClip.score * 100)}</b><span>{selectedClip.reason}</span><small>{fileName(selectedClip.source)}</small></div></div></details>
        </div>}

        <details className="editor-project-info"><summary>{l("專案資訊與進階輸出", "PROJECT INFO + ADVANCED OUTPUT", "プロジェクト情報 + 詳細出力")}</summary><div className="draft-summary"><b>{formatTime(totalDuration)}</b><span>{timeline.length} CLIPS</span><span>{analysis.analyzedMedia} ANALYZED</span><span>{analysis.cacheHits} CACHE HITS</span><span>{analysis.rejectedMedia} REJECTED</span><span>AUTO CONCURRENCY · {analysis.concurrency}</span>{analysis.hardwareRoles.map((role) => <span key={role}>{role}</span>)}</div><div className="montage-export-options"><label>HDR<select value={hdrMode} onChange={(event) => setHdrMode(event.target.value)}><option value="preserve">PRESERVE HDR WHEN UNIFORM</option><option value="sdr">HDR → SDR COMPATIBILITY</option></select></label><label>{l("品質", "QUALITY", "品質")}<select value={quality} onChange={(event) => setQuality(event.target.value)}><option value="small">SMALLER</option><option value="balanced">BALANCED</option><option value="high">HIGH QUALITY</option></select></label><label>{l("畫面配合", "FIT", "フィット")}<select value={fit} onChange={(event) => setFit(event.target.value)}><option value="blur">BLURRED BACKGROUND</option><option value="fit">FIT</option><option value="fill">FILL</option></select></label></div></details>
        {error && <p className="notice error">{error}</p>}
      </section>}
    </div>
  );
}
