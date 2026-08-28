import { useEffect, useMemo, useState } from "react";
import { DropZone } from "./DropZone";
import { PixieHelpButton } from "./PixieHelpButton";
import { inspectMedia } from "../services/bridge";
import type { AppSettings, MediaInfo, ToolStatus } from "../types";
import type { EnqueueSpec } from "../hooks/useQueue";
import {
  canSmartRemux,
  destinationOrder,
  groupByMediaType,
  presetOptions,
  recommendedFormat,
  sharedConversionFormats,
  type ConversionDestination,
  type ConversionFormat,
  type ConversionPreset,
} from "../data/conversionCapabilities";
import { dispatchPixieHelp } from "../data/pixieHelp";
import { fileName, formatBytes, formatTime } from "../utils/format";
import { localized } from "../i18n";

const destinationIcon: Record<ConversionDestination, string> = {
  video: "▶", audio: "♫", image: "▧", animation: "✦",
};

export function UniversalConverter({ files, onFiles, settings, enqueue, toolStatus }: {
  files: string[];
  onFiles: (paths: string[]) => void;
  settings: AppSettings;
  enqueue: (spec: EnqueueSpec) => Promise<void>;
  toolStatus?: ToolStatus;
}) {
  const l = (zh: string, en: string, ja: string) => localized(settings.language, zh, en, ja);
  const [infos, setInfos] = useState<MediaInfo[]>([]);
  const [errors, setErrors] = useState<string[]>([]);
  const [analyzing, setAnalyzing] = useState(false);
  const [group, setGroup] = useState("");
  const [destination, setDestination] = useState<ConversionDestination>("video");
  const [format, setFormat] = useState<ConversionFormat>();
  const [preset, setPreset] = useState<ConversionPreset>("compatibility");
  const [advanced, setAdvanced] = useState(false);
  const [codec, setCodec] = useState("auto");
  const [resolution, setResolution] = useState("keep");
  const [fps, setFps] = useState(0);
  const [hdrMode, setHdrMode] = useState("preserve");
  const [busy, setBusy] = useState(false);
  const [queued, setQueued] = useState(false);

  useEffect(() => {
    if (!files.length) {
      setInfos([]); setErrors([]); setGroup(""); setFormat(undefined); return;
    }
    let alive = true;
    setAnalyzing(true); setQueued(false);
    Promise.all(files.map(async (path) => {
      try { return { info: await inspectMedia(path, settings.ffprobePath) }; }
      catch (error) { return { error: `${fileName(path)}: ${String(error)}` }; }
    })).then((results) => {
      if (!alive) return;
      const inspected = results.flatMap((result) => result.info ? [result.info] : []);
      setInfos(inspected);
      setErrors(results.flatMap((result) => result.error ? [result.error] : []));
      const firstGroup = inspected[0]?.mediaType || "";
      setGroup(firstGroup);
      dispatchPixieHelp({ contextId: "convert-detected", priority: "context", duration: 8000, label: "MEDIA DETECTED", image: "thinking" });
    }).finally(() => alive && setAnalyzing(false));
    return () => { alive = false; };
  }, [files, settings.ffprobePath]);

  const groups = useMemo(() => groupByMediaType(infos), [infos]);
  const activeInfos = groups[group] || [];
  const formats = useMemo(() => sharedConversionFormats(activeInfos, toolStatus), [activeInfos, toolStatus]);
  const destinations = destinationOrder.filter((value) => formats.some((candidate) => candidate.destination === value));

  useEffect(() => {
    if (!destinations.includes(destination)) setDestination(destinations[0] || "video");
  }, [destinations.join("|"), destination]);
  useEffect(() => {
    const visible = formats.filter((candidate) => candidate.destination === destination);
    if (!format || !visible.some((candidate) => candidate.id === format.id)) {
      setFormat(recommendedFormat(activeInfos[0], visible));
    }
  }, [destination, formats, activeInfos, format]);

  const visibleFormats = formats.filter((candidate) => candidate.destination === destination);
  const recommended = activeInfos[0] ? recommendedFormat(activeInfos[0], visibleFormats) : undefined;
  const remux = !!format && activeInfos.length > 0 && activeInfos.every((info) => canSmartRemux(info, format)) && codec === "auto" && resolution === "keep" && fps === 0;

  const start = async () => {
    if (!format || !activeInfos.length) return;
    setBusy(true); setQueued(false);
    try {
      const options: Record<string, unknown> = {
        ...presetOptions(preset, format),
        format: format.extension,
        codec: remux ? "auto" : codec === "auto" ? format.codec || "auto" : codec,
        advancedResolution: resolution,
        hdrMode,
        smartCopy: true,
      };
      if (fps > 0) options.fps = fps;
      await enqueue({
        action: format.action,
        title: `CONVERT → ${format.label}`,
        inputs: activeInfos.map((info) => info.path),
        options,
        suffix: format.id,
        extension: format.extension,
      });
      setQueued(true);
    } finally { setBusy(false); }
  };

  return <div className="page universal-converter">
    <header className="workspace-header convert-header">
      <span className="tool-icon large">⇄</span>
      <div><div className="eyebrow"><span /> {l("通用媒體轉換", "UNIVERSAL MEDIA CONVERTER", "ユニバーサル変換")}</div><h1>{l("轉換", "CONVERT", "変換")}</h1><p>{l("放入檔案，我們會先檢查實際內容，再只顯示有效輸出。", "Drop a file. Its real streams are inspected before valid outputs are shown.", "ファイルの実ストリームを解析し、有効な出力だけを表示します。")}</p></div>
    </header>
    <div className="convert-flow"><span className={files.length ? "done" : "active"}>1 {l("放入檔案", "DROP FILE", "ファイル追加")}</span><span className={infos.length ? "done" : files.length ? "active" : ""}>2 {l("分析", "ANALYZE", "解析")}</span><span className={format ? "active" : ""}>3 {l("選擇輸出", "CHOOSE OUTPUT", "出力選択")}</span><span>4 {l("轉換", "CONVERT", "変換")}</span></div>
    <DropZone files={files} onFiles={onFiles} language={settings.language} multi hint={l("影片、音訊、圖片或動畫；支援混合批次", "Video, audio, images or animation · mixed batches welcome", "動画・音声・画像・アニメーション／混在バッチ対応")}/>
    {analyzing && <div className="convert-analyzing"><i/><strong>{l("正在檢查實際媒體串流…", "INSPECTING ACTUAL MEDIA STREAMS…", "実メディアストリームを解析中…")}</strong></div>}
    {!!errors.length && <details className="notice error"><summary>{errors.length} {l("個檔案無法分析", "FILES COULD NOT BE ANALYZED", "ファイルを解析できません")}</summary>{errors.map((error) => <p key={error}>{error}</p>)}</details>}
    {!!infos.length && <div className="convert-workbench">
      <section className="convert-sources">
        <header><h2>{l("偵測到的媒體", "DETECTED MEDIA", "検出メディア")}</h2><span>{infos.length} FILES</span></header>
        {Object.entries(groups).length > 1 && <div className="convert-groups">{Object.entries(groups).map(([type, entries]) => <button key={type} className={group === type ? "active" : ""} onClick={() => setGroup(type)}><b>{type.toUpperCase()}</b><span>{entries.length}</span></button>)}</div>}
        <div className="convert-file-list">{activeInfos.map((info) => <article key={info.path}><span>{destinationIcon[info.mediaType === "unknown" ? "image" : info.mediaType]}</span><div><strong>{fileName(info.path)}</strong><small>{[info.mediaType.toUpperCase(), info.container, info.videoCodec || info.audioCodec, info.width && info.height ? `${info.width}×${info.height}` : "", info.duration ? formatTime(info.duration) : "", info.isHdr ? info.hdrKind || "HDR" : "", info.hasAlpha ? "ALPHA" : "", info.isAnimated ? "ANIMATED" : ""].filter(Boolean).join(" · ")}</small></div><b>{formatBytes(info.size)}</b></article>)}</div>
      </section>
      <section className="convert-output">
        <div className="convert-step-title"><b>2</b><div><h2>{l("它要變成甚麼？", "WHAT SHOULD IT BECOME?", "何に変換しますか？")}</h2><p>{l("只顯示這批檔案共同支援的輸出。", "Only outputs shared by this selected group are shown.", "選択グループで共通対応する出力のみ表示します。")}</p></div></div>
        <div className="destination-cards">{destinations.map((value) => <button key={value} className={destination === value ? "selected" : ""} onClick={() => { setDestination(value); dispatchPixieHelp({ contextId: "convert-recommended", priority: "context", duration: 7000, label: `${value.toUpperCase()} OUTPUT` }); }}><span>{destinationIcon[value]}</span><b>{value.toUpperCase()}</b><small>{formats.filter((item) => item.destination === value).length} {l("種輸出", "FORMATS", "形式")}</small></button>)}</div>
        <div className="format-cards">{visibleFormats.map((candidate) => <button key={candidate.id} className={format?.id === candidate.id ? "selected" : ""} onClick={() => setFormat(candidate)}><span>{candidate.label}</span>{candidate.id === recommended?.id && <em>{l("推薦", "RECOMMENDED", "おすすめ")}</em>}<small>{candidate.description}</small></button>)}</div>
        {remux && <div className="fast-remux">⚡ <div><strong>{l("快速 · 不損畫質", "FAST · NO QUALITY LOSS", "高速 · 画質劣化なし")}</strong><small>{l("串流相容，會直接重新封裝而不重新編碼。", "Compatible streams will be remuxed without transcoding.", "互換ストリームを再エンコードせずリマックスします。")}</small></div><PixieHelpButton optionId="smart-remux" label="SMART REMUX"/></div>}
        <div className="preset-cards">{(["compatibility", "small", "quality", "web", "lossless"] as ConversionPreset[]).map((value) => <button key={value} className={preset === value ? "selected" : ""} onClick={() => setPreset(value)}>{value === "compatibility" ? l("最佳兼容", "BEST COMPATIBILITY", "最高互換") : value === "small" ? l("較小檔案", "SMALLER FILE", "小さいファイル") : value === "quality" ? l("高品質", "HIGH QUALITY", "高品質") : value === "web" ? "WEB" : l("封存／無損", "ARCHIVE / LOSSLESS", "保存／ロスレス")}</button>)}</div>
        <details className="converter-advanced" open={advanced} onToggle={(event) => setAdvanced(event.currentTarget.open)}><summary>{l("進階設定", "ADVANCED", "詳細設定")}</summary><div><label>{l("編碼器", "CODEC", "コーデック")} <PixieHelpButton optionId="codec"/><select value={codec} onChange={(event) => setCodec(event.target.value)}><option value="auto">AUTO</option><option value="h264">H.264</option><option value="hevc">HEVC / H.265</option><option value="av1">AV1</option><option value="vp9">VP9</option></select></label><label>{l("解析度", "RESOLUTION", "解像度")}<select value={resolution} onChange={(event) => setResolution(event.target.value)}><option value="keep">KEEP SOURCE</option><option value="2160p">2160P</option><option value="1080p">1080P</option><option value="720p">720P</option></select></label><label>FPS<input type="number" min="0" max="120" value={fps} onChange={(event) => setFps(Number(event.target.value))}/></label><label>HDR <PixieHelpButton optionId="hdr-sdr"/><select value={hdrMode} onChange={(event) => setHdrMode(event.target.value)}><option value="preserve">PRESERVE</option><option value="sdr">HDR → SDR</option></select></label><label>{l("硬體", "HARDWARE", "ハードウェア")} <PixieHelpButton optionId="hardware-acceleration"/><select value={settings.hardwareAcceleration} disabled><option value={settings.hardwareAcceleration}>AUTO</option></select></label></div></details>
        <button className="pixel-button primary convert-start" disabled={!format || busy} onClick={start}>{busy ? l("加入佇列中…", "ADDING TO QUEUE…", "キューに追加中…") : `${l("轉換為", "CONVERT TO", "変換先")} ${format?.label || ""}`}</button>
        {queued && <div className="notice success">✓ {l("批次已加入處理佇列", "BATCH ADDED TO THE PROCESSING QUEUE", "バッチを処理キューに追加しました")}</div>}
      </section>
    </div>}
  </div>;
}
