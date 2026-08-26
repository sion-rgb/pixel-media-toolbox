import { useMemo, useState } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { analyzeSmartMontage, chooseFiles } from "../services/bridge";
import type {
  AppSettings,
  MontageAnalysisResult,
  MontageClip,
  ToolDefinition,
} from "../types";
import type { EnqueueSpec } from "../hooks/useQueue";
import { DropZone } from "./DropZone";
import { fileName, formatTime } from "../utils/format";
import { localized, t, toolDescription, toolTitle } from "../i18n";

export type SmartMontageProps = {
  tool: ToolDefinition;
  files: string[];
  onFiles: (files: string[]) => void;
  settings: AppSettings;
  enqueue: (spec: EnqueueSpec) => Promise<void>;
  onBack: () => void;
};

const audioPattern =
  /[.](mp3|wav|m4a|aac|flac|ogg|opus|aiff?|alac|wma|ac3|eac3|ape|mka)$/i;
const imagePattern = /[.](jpe?g|png|webp|avif|heic|heif|hif|tiff?|bmp|gif)$/i;
const mediaPattern =
  /[.](mp4|mov|mkv|avi|webm|m4v|mpg|mpeg|mts|m2ts|ts|vob|mxf|wmv|flv|3gp|h264|264|h265|265|hevc|jpe?g|png|webp|avif|heic|heif|hif|tiff?|bmp|gif)$/i;

function withOrder(clips: MontageClip[]) {
  return clips.map((clip, order) => ({ ...clip, order }));
}

export function SmartMontageWorkspace({
  tool,
  files,
  onFiles,
  settings,
  enqueue,
  onBack,
}: SmartMontageProps) {
  const l = (zh: string, en: string, ja: string) =>
    localized(settings.language, zh, en, ja);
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
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [dragging, setDragging] = useState<number>();
  const media = useMemo(
    () => files.filter((path) => mediaPattern.test(path)),
    [files],
  );
  const targetSeconds =
    target === "full" ? 0 : target === "custom" ? customTarget : Number(target);

  const addMusic = async () => {
    const picked = await chooseFiles(true);
    setMusic((current) => [
      ...current,
      ...picked.filter((path) => audioPattern.test(path)),
    ]);
  };
  const addMedia = async () => {
    const picked = await chooseFiles(true);
    if (picked.length)
      onFiles([...media, ...picked.filter((path) => mediaPattern.test(path))]);
  };
  const autoEdit = async (regenerate = false) => {
    setBusy(true);
    setError("");
    window.dispatchEvent(new CustomEvent("pixie-state", { detail: "music-analysis" }));
    const analysisNotice = window.setTimeout(() => window.dispatchEvent(new CustomEvent("pixie-state", { detail: "media-analysis" })), 900);
    try {
      const result = await analyzeSmartMontage({
        media,
        music,
        targetDuration: targetSeconds,
        style,
        lockedClips: regenerate ? timeline.filter((clip) => clip.locked) : [],
        ffmpegPath: settings.ffmpegPath,
        ffprobePath: settings.ffprobePath,
      });
      setAnalysis(result);
      setTimeline(withOrder(result.timeline));
      window.dispatchEvent(new CustomEvent("pixie-state", { detail: "draft-ready" }));
    } catch (reason) {
      setError(String(reason));
    } finally {
      window.clearTimeout(analysisNotice);
      setBusy(false);
    }
  };
  const updateClip = (index: number, patch: Partial<MontageClip>) => {
    setTimeline((current) =>
      withOrder(
        current.map((clip, position) =>
          position === index ? { ...clip, ...patch } : clip,
        ),
      ),
    );
  };
  const replaceClip = async (index: number) => {
    const picked = await chooseFiles(false);
    if (!picked[0] || !mediaPattern.test(picked[0])) return;
    updateClip(index, {
      source: picked[0],
      kind: imagePattern.test(picked[0]) ? "photo" : "video",
      sourceIn: 0,
      sourceOut: timeline[index].duration,
      thumbnailPath: undefined,
      suggestedIns: [],
      reason: "manual replacement",
    });
  };
  const anotherSection = (index: number) => {
    const clip = timeline[index];
    if (!clip.suggestedIns.length) return;
    const current = clip.suggestedIns.findIndex(
      (value) => Math.abs(value - clip.sourceIn) < 0.05,
    );
    const next =
      clip.suggestedIns[
        (current + 1 + clip.suggestedIns.length) % clip.suggestedIns.length
      ];
    updateClip(index, { sourceIn: next, sourceOut: next + clip.duration });
  };
  const exportDraft = async () => {
    if (!timeline.length) return;
    window.dispatchEvent(new CustomEvent("pixie-state", { detail: "exporting" }));
    await enqueue({
      action: "video.photo_video",
      title: "SMART MONTAGE",
      inputs: [...media, ...music],
      options: {
        timeline,
        musicPaths: music,
        style,
        targetDuration: analysis?.targetDuration,
        size,
        fit,
        hdrMode,
        quality,
      },
      suffix: "smart-montage",
      extension: "mp4",
      group: true,
      outputTitle: "smart-montage",
    });
  };
  const energyBars = useMemo(() => {
    const values = analysis?.music.energy || [];
    if (!values.length) return [];
    const step = Math.max(1, Math.floor(values.length / 96));
    return values.filter((_, index) => index % step === 0).slice(0, 96);
  }, [analysis]);

  return (
    <div className="page workspace-page smart-montage">
      <button className="back-button" onClick={onBack}>
        ← {t(settings.language, "common.back")}
      </button>
      <header className="workspace-header">
        <span className="tool-icon large">{tool.icon}</span>
        <div>
          <div className="eyebrow">
            <span /> SMART MEDIA · LOCAL ANALYSIS
          </div>
          <h1>{toolTitle(settings.language, tool.id, tool.title)}</h1>
          <p>{toolDescription(settings.language, tool.id, tool.description)}</p>
        </div>
      </header>
      <div className="montage-flowline">
        {[
          l("加入媒體", "DROP MEDIA", "メディア追加"),
          l("加入音樂", "ADD MUSIC", "音楽追加"),
          "AUTO EDIT",
          l("微調", "FINE TUNE", "微調整"),
          l("匯出", "EXPORT", "書き出し"),
        ].map((label, index) => (
          <span
            className={
              timeline.length
                ? "done"
                : index < 2 && media.length && music.length
                  ? "done"
                  : ""
            }
            key={label}
          >
            <b>{index + 1}</b>
            {label}
          </span>
        ))}
      </div>
      <div className="montage-setup">
        <section>
          <div className="step-label">
            <b>1</b>
            <span>{l("相片 + 影片", "PHOTOS + VIDEOS", "写真 + 動画")}</span>
          </div>
          <DropZone
            files={media}
            onFiles={(paths) =>
              onFiles(paths.filter((path) => mediaPattern.test(path)))
            }
            multi
            language={settings.language}
            hint="MP4 · MOV · MKV · MTS · MXF · HEIC · HEIF · HIF · JPG · PNG…"
          />
          <button className="field-button" onClick={addMedia}>
            ＋ {l("加入更多媒體", "ADD MORE MEDIA", "メディアを追加")}
          </button>
        </section>
        <section>
          <div className="step-label">
            <b>2</b>
            <span>{l("音樂", "MUSIC", "音楽")}</span>
          </div>
          <div className="music-well">
            <span>♫</span>
            <div>
              <strong>
                {music.length
                  ? music.map(fileName).join(" · ")
                  : l(
                      "加入一首或多首音樂",
                      "ADD ONE OR MORE MUSIC TRACKS",
                      "1曲以上の音楽を追加",
                    )}
              </strong>
              <small>
                {l(
                  "本機分析節拍、強拍、能量與段落",
                  "Local beat, onset, energy and section analysis",
                  "ローカルでビート・強拍・エネルギーを解析",
                )}
              </small>
            </div>
            <button onClick={addMusic}>
              {t(settings.language, "common.add")}
            </button>
          </div>
          {music.length > 0 && (
            <div className="music-list">
              {music.map((path, index) => (
                <button
                  key={`${path}-${index}`}
                  onClick={() =>
                    setMusic((current) =>
                      current.filter((_, position) => position !== index),
                    )
                  }
                >
                  ♫ {fileName(path)} ×
                </button>
              ))}
            </div>
          )}
        </section>
      </div>
      <section className="auto-edit-panel">
        <div className="step-label">
          <b>3</b>
          <span>AUTO EDIT</span>
        </div>
        <div className="montage-options">
          <label>
            <span>{l("風格", "STYLE", "スタイル")}</span>
            <div className="segments">
              {["auto", "energetic", "cinematic", "memories"].map((value) => (
                <button
                  key={value}
                  className={style === value ? "selected" : ""}
                  onClick={() => setStyle(value)}
                >
                  {value.toUpperCase()}
                </button>
              ))}
            </div>
          </label>
          <label>
            <span>{l("目標長度", "TARGET LENGTH", "目標時間")}</span>
            <select
              value={target}
              onChange={(event) => setTarget(event.target.value)}
            >
              <option value="full">FULL SONG</option>
              <option value="15">15 SEC</option>
              <option value="30">30 SEC</option>
              <option value="60">60 SEC</option>
              <option value="90">90 SEC</option>
              <option value="custom">CUSTOM</option>
            </select>
          </label>
          {target === "custom" && (
            <label>
              <span>{l("秒數", "SECONDS", "秒")}</span>
              <input
                type="number"
                min="5"
                max="1800"
                value={customTarget}
                onChange={(event) =>
                  setCustomTarget(Number(event.target.value))
                }
              />
            </label>
          )}
        </div>
        <button
          className="pixel-button primary start-button"
          disabled={!media.length || !music.length || busy}
          onClick={() => autoEdit(false)}
        >
          {busy
            ? l("本機分析中…", "ANALYZING LOCALLY…", "ローカル解析中…")
            : "AUTO EDIT"}
        </button>
        <small className="offline-analysis">
          {l(
            "不會上傳媒體。使用低解析抽樣與快取，不建立大型永久代理檔。",
            "Nothing is uploaded. Low-resolution samples and cached metadata avoid full-resolution proxy files.",
            "アップロードしません。低解像度サンプルとキャッシュを使用します。",
          )}
        </small>
        {error && <p className="notice error">{error}</p>}
      </section>
      {analysis && (
        <>
          <section className="music-map">
            <header>
              <div>
                <strong>
                  {l("音樂節奏圖", "MUSIC RHYTHM MAP", "音楽リズムマップ")}
                </strong>
                <small>
                  {analysis.music.bpm.toFixed(1)} BPM ·{" "}
                  {formatTime(analysis.music.duration)} ·{" "}
                  {analysis.music.strongBeats.length}{" "}
                  {l("個強拍", "STRONG BEATS", "強拍")}
                </small>
              </div>
              <div>
                <span>
                  {analysis.analyzedMedia} {l("已分析", "ANALYZED", "解析済み")}
                </span>
                <span>{analysis.cacheHits} CACHE HITS</span>
                {analysis.rejectedMedia > 0 && (
                  <span className="bad">
                    {analysis.rejectedMedia}{" "}
                    {l("無法解碼", "REJECTED", "非対応")}
                  </span>
                )}
              </div>
            </header>
            <div className="waveform" aria-label="Music energy waveform">
              {energyBars.map((point, index) => (
                <i
                  key={index}
                  style={{ height: `${Math.max(8, point.value * 100)}%` }}
                />
              ))}
            </div>
          </section>
          <section className="draft-edit">
            <header>
              <div>
                <div className="step-label">
                  <b>4</b>
                  <span>DRAFT EDIT</span>
                </div>
                <p>
                  {l(
                    "拖曳排序；鎖定的片段在重新產生時保持不變。",
                    "Drag to reorder. Locked clips survive regeneration.",
                    "ドラッグで並べ替え。ロックしたクリップは再生成時も維持されます。",
                  )}
                </p>
              </div>
              <button
                className="pixel-button secondary"
                disabled={busy}
                onClick={() => autoEdit(true)}
              >
                ↻ REGENERATE
              </button>
            </header>
            <div className="draft-summary">
              <b>{formatTime(analysis.estimatedDuration)}</b>
              <span>{timeline.length} CLIPS</span>
              <span>AUTO CONCURRENCY · {analysis.concurrency}</span>
            </div>
            <div className="montage-timeline">
              {timeline.map((clip, index) => (
                <article
                  key={clip.id}
                  draggable
                  onDragStart={() => setDragging(index)}
                  onDragOver={(event) => event.preventDefault()}
                  onDrop={() => {
                    if (dragging == null || dragging === index) return;
                    const next = [...timeline];
                    const [moved] = next.splice(dragging, 1);
                    next.splice(index, 0, moved);
                    setTimeline(withOrder(next));
                    setDragging(undefined);
                  }}
                  className={clip.locked ? "locked" : ""}
                >
                  <div className="clip-thumb">
                    {clip.thumbnailPath ? (
                      <img src={convertFileSrc(clip.thumbnailPath)} alt="" />
                    ) : (
                      <span>{clip.kind === "photo" ? "▧" : "▶"}</span>
                    )}
                    <b>{clip.kind.toUpperCase()}</b>
                  </div>
                  <div className="clip-main">
                    <strong>{fileName(clip.source)}</strong>
                    <small>
                      {clip.reason} · SCORE {Math.round(clip.score * 100)}
                    </small>
                    <div className="clip-fields">
                      <label>
                        {l("長度", "DURATION", "長さ")}
                        <input
                          type="number"
                          min=".3"
                          step=".1"
                          value={Number(clip.duration.toFixed(2))}
                          onChange={(event) => {
                            const duration = Number(event.target.value);
                            updateClip(index, {
                              duration,
                              sourceOut: clip.sourceIn + duration,
                            });
                          }}
                        />
                      </label>
                      {clip.kind === "video" && (
                        <>
                          <label>
                            IN
                            <input
                              type="number"
                              min="0"
                              step=".1"
                              value={Number(clip.sourceIn.toFixed(2))}
                              onChange={(event) => {
                                const sourceIn = Number(event.target.value);
                                updateClip(index, {
                                  sourceIn,
                                  sourceOut: sourceIn + clip.duration,
                                });
                              }}
                            />
                          </label>
                          <label>
                            OUT
                            <input
                              type="number"
                              min=".1"
                              step=".1"
                              value={Number(clip.sourceOut.toFixed(2))}
                              onChange={(event) =>
                                updateClip(index, {
                                  sourceOut: Number(event.target.value),
                                  duration: Math.max(
                                    0.3,
                                    Number(event.target.value) - clip.sourceIn,
                                  ),
                                })
                              }
                            />
                          </label>
                        </>
                      )}
                    </div>
                  </div>
                  <select
                    aria-label="Transition"
                    value={clip.transition}
                    onChange={(event) =>
                      updateClip(index, {
                        transition: event.target
                          .value as MontageClip["transition"],
                      })
                    }
                  >
                    {["cut", "fade", "crossfade", "dissolve", "slide"].map(
                      (value) => (
                        <option key={value} value={value}>
                          {value.toUpperCase()}
                        </option>
                      ),
                    )}
                  </select>
                  <div className="clip-actions">
                    <button
                      title="Lock clip"
                      className={clip.locked ? "active" : ""}
                      onClick={() =>
                        updateClip(index, { locked: !clip.locked })
                      }
                    >
                      {clip.locked ? "🔒" : "🔓"}
                    </button>
                    <button
                      disabled={
                        clip.kind !== "video" || clip.suggestedIns.length < 2
                      }
                      onClick={() => anotherSection(index)}
                      title="Another suggested section"
                    >
                      ↻
                    </button>
                    <button onClick={() => replaceClip(index)} title="Replace">
                      ⇄
                    </button>
                    <button
                      onClick={() =>
                        setTimeline((current) =>
                          withOrder(
                            current.filter((_, position) => position !== index),
                          ),
                        )
                      }
                      title="Delete"
                    >
                      ×
                    </button>
                  </div>
                </article>
              ))}
            </div>
            <button className="field-button" onClick={addMedia}>
              ＋{" "}
              {l(
                "加入媒體後重新產生",
                "ADD MEDIA, THEN REGENERATE",
                "メディア追加後に再生成",
              )}
            </button>
          </section>
          <section className="montage-export">
            <div className="step-label">
              <b>5</b>
              <span>{l("匯出", "EXPORT", "書き出し")}</span>
            </div>
            <div className="montage-export-options">
              <label>
                {l("尺寸", "FRAME SIZE", "サイズ")}
                <select
                  value={size}
                  onChange={(event) => setSize(event.target.value)}
                >
                  <option value="1920x1080">16:9 · 1080P</option>
                  <option value="1080x1920">9:16 · VERTICAL</option>
                  <option value="1080x1080">1:1 · SQUARE</option>
                  <option value="3840x2160">16:9 · 4K</option>
                </select>
              </label>
              <label>
                HDR
                <select
                  value={hdrMode}
                  onChange={(event) => setHdrMode(event.target.value)}
                >
                  <option value="preserve">PRESERVE HDR WHEN UNIFORM</option>
                  <option value="sdr">HDR → SDR COMPATIBILITY</option>
                </select>
              </label>
              <label>
                {l("品質", "QUALITY", "品質")}
                <select
                  value={quality}
                  onChange={(event) => setQuality(event.target.value)}
                >
                  <option value="small">SMALLER</option>
                  <option value="balanced">BALANCED</option>
                  <option value="high">HIGH QUALITY</option>
                </select>
              </label>
              <label>
                {l("畫面配合", "FIT", "フィット")}
                <select
                  value={fit}
                  onChange={(event) => setFit(event.target.value)}
                >
                  <option value="blur">BLURRED BACKGROUND</option>
                  <option value="fit">FIT</option>
                  <option value="fill">FILL</option>
                </select>
              </label>
            </div>
            <button
              className="pixel-button primary start-button"
              disabled={!timeline.length}
              onClick={exportDraft}
            >
              ⚡{" "}
              {l(
                "匯出 Smart Montage",
                "EXPORT SMART MONTAGE",
                "SMART MONTAGEを書き出し",
              )}
            </button>
            <small>
              {l(
                "硬件加速：AUTO。無法使用 GPU 時會自動以 CPU 安全重試。",
                "Hardware acceleration: AUTO. A failed GPU path retries safely on CPU.",
                "ハードウェアアクセラレーション：AUTO。GPU失敗時はCPUで安全に再試行します。",
              )}
            </small>
          </section>
        </>
      )}
    </div>
  );
}
