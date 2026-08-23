import { useRef, useState } from "react";
import type { EnqueueSpec } from "../hooks/useQueue";
import { analyzeDownload, checkDownloaderUpdate, updateDownloader } from "../services/bridge";
import type { AppSettings, DownloadInfo, DownloaderUpdateStatus } from "../types";
import { formatBytes, formatTime } from "../utils/format";

function Toggle({ value, onChange, label }: { value: boolean; onChange: (value: boolean) => void; label: string }) {
  return <button type="button" role="switch" aria-checked={value} aria-label={label} className={`toggle ${value ? "on" : ""}`} onClick={() => onChange(!value)}><i /></button>;
}

export function DownloadPage({ settings, onSettings, enqueue }: { settings: AppSettings; onSettings: (settings: AppSettings) => void; enqueue: (spec: EnqueueSpec) => Promise<void> }) {
  const [noticeChecked, setNoticeChecked] = useState(false);
  const [url, setUrl] = useState(""); const [info, setInfo] = useState<DownloadInfo>();
  const [analyzing, setAnalyzing] = useState(false); const analysisId = useRef(0);
  const [error, setError] = useState(""); const [queued, setQueued] = useState(0);
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [mode, setMode] = useState<"video" | "audio">("video"); const [quality, setQuality] = useState("best");
  const [format, setFormat] = useState("mp4"); const [audioFormat, setAudioFormat] = useState("mp3");
  const [advanced, setAdvanced] = useState(false); const [formatId, setFormatId] = useState("");
  const [metadata, setMetadata] = useState(true); const [thumbnail, setThumbnail] = useState(false); const [subtitles, setSubtitles] = useState<string[]>([]);
  const [update, setUpdate] = useState<DownloaderUpdateStatus>(); const [updating, setUpdating] = useState(false);

  const analyze = async () => {
    if (!url.trim()) return; const id = ++analysisId.current; setAnalyzing(true); setError(""); setQueued(0); setInfo(undefined); setSelected(new Set());
    try { const result = await analyzeDownload(url.trim(), settings.ytDlpPath); if (analysisId.current === id) { setInfo(result); setFormatId(""); } }
    catch (reason) { if (analysisId.current === id) setError(String(reason)); }
    finally { if (analysisId.current === id) setAnalyzing(false); }
  };
  const cancelAnalyze = () => { analysisId.current += 1; setAnalyzing(false); setError("Analysis cancelled."); };
  const paste = async () => { try { setUrl(await navigator.clipboard.readText()); } catch { setError("Clipboard access is unavailable. Paste the URL into the field."); } };
  const toggleEntry = (index: number) => setSelected((current) => { const next = new Set(current); if (next.has(index)) next.delete(index); else next.add(index); return next; });
  const start = async (all = false) => {
    if (!info) return; setError(""); setQueued(0);
    const entries = info.isPlaylist ? info.entries.filter((entry) => all || selected.has(entry.index)) : [undefined];
    if (info.isPlaylist && !entries.length) { setError("Choose one or more playlist items, or use DOWNLOAD ALL."); return; }
    const outputFormat = mode === "audio" ? audioFormat : format;
    for (const entry of entries) {
      await enqueue({
        action: "download.media", title: mode === "audio" ? "DOWNLOAD AUDIO" : "DOWNLOAD VIDEO", inputs: [url.trim()],
        outputTitle: entry?.title || info.title, suffix: "download", extension: outputFormat,
        options: { mode, quality, format: outputFormat, formatId: advanced ? formatId : "", playlistItem: entry?.index, embedMetadata: metadata, saveThumbnail: thumbnail, subtitleLanguages: subtitles, forceCompatibleMp4: format === "mp4" },
      });
    }
    setQueued(entries.length);
  };
  const checkUpdate = async () => { setUpdating(true); setError(""); try { setUpdate(await checkDownloaderUpdate(settings.ytDlpPath)); } catch (reason) { setError(String(reason)); } finally { setUpdating(false); } };
  const installUpdate = async () => { setUpdating(true); setError(""); try { setUpdate(await updateDownloader()); } catch (reason) { setError(String(reason)); } finally { setUpdating(false); } };

  if (!settings.downloadNoticeDismissed) return <div className="page download-page"><header className="page-header"><span className="big-page-icon">↓</span><div><div className="eyebrow"><span /> RESPONSIBLE DOWNLOADS</div><h1>WEB MEDIA DOWNLOAD</h1><p>A real downloader with explicit choices and source-respecting safeguards.</p></div></header><section className="download-consent"><span className="consent-pix">⚑</span><div><h2>BEFORE YOU CONTINUE</h2><p>Download only public media you own or are authorized to save. Pixel Media Toolbox does not bypass DRM, logins, private access, subscriptions, regional controls, or website restrictions. You remain responsible for copyright, terms of service, and local law.</p><label><input type="checkbox" checked={noticeChecked} onChange={(event) => setNoticeChecked(event.target.checked)} /> I understand and will use this tool only for permitted downloads.</label><button className="pixel-button primary" disabled={!noticeChecked} onClick={() => onSettings({ ...settings, downloadNoticeDismissed: true })}>CONTINUE</button></div></section></div>;

  const visibleFormats = info?.formats.filter((entry) => mode === "audio" ? !!entry.audioCodec && !entry.videoCodec : !!entry.videoCodec) || [];
  return <div className="page download-page"><header className="page-header simple"><div><div className="eyebrow"><span /> PUBLIC MEDIA · EXPLICIT CHOICES</div><h1>WEB MEDIA DOWNLOAD</h1><p>Paste a supported public media or playlist URL, analyze it, then choose exactly what to save.</p></div><div className="engine-update"><small>DOWNLOAD ENGINE</small><button className="text-button" disabled={updating} onClick={checkUpdate}>{updating ? "CHECKING..." : "CHECK UPDATE"}</button>{update?.updateAvailable && update.managedBinary && <button className="text-button accent" disabled={updating} onClick={installUpdate}>INSTALL {update.latestVersion}</button>}</div></header>
    <div className="download-url"><label htmlFor="media-url">PUBLIC MEDIA URL</label><div><input id="media-url" type="url" value={url} placeholder="https://…" onChange={(event) => setUrl(event.target.value)} onKeyDown={(event) => { if (event.key === "Enter") void analyze(); }} /><button onClick={paste}>PASTE</button><button className="pixel-button primary" disabled={!url.trim() || analyzing} onClick={analyze}>{analyzing ? "ANALYZING..." : "ANALYZE"}</button>{analyzing && <button onClick={cancelAnalyze}>CANCEL</button>}</div><small>Authentication credentials in URLs and private/local network destinations are blocked.</small></div>
    {update && <div className={`notice ${update.updateAvailable ? "" : "success"}`}>{update.verified ? "✓ VERIFIED OFFICIAL RELEASE · " : ""}{update.message} CURRENT {update.currentVersion} · LATEST {update.latestVersion}</div>}
    {error && <div className="notice error">{error}</div>}
    {info && <div className="download-workbench">
      <section className="download-source"><div className="download-summary">{info.thumbnail ? <img src={info.thumbnail} alt="Media thumbnail supplied by the source" /> : <div className="thumbnail-placeholder">NO PREVIEW</div>}<div><span>{info.platform}</span><h2>{info.title}</h2><p>{info.uploader || "Uploader unavailable"}</p><small>{formatTime(info.duration)} {info.isPlaylist ? `· ${info.entries.length} ITEMS (analysis capped at 200)` : "· SINGLE ITEM"}</small></div></div>
        {info.isPlaylist && <div className="playlist-panel"><header><div><strong>PLAYLIST ITEMS</strong><small>{selected.size} selected</small></div><div><button onClick={() => setSelected(new Set(info.entries.map((entry) => entry.index)))}>SELECT ALL</button><button onClick={() => setSelected(new Set())}>CLEAR</button></div></header><div className="playlist-list">{info.entries.map((entry) => <label key={`${entry.index}-${entry.id}`}><input type="checkbox" checked={selected.has(entry.index)} onChange={() => toggleEntry(entry.index)} /><b>{entry.index}</b><span><strong>{entry.title}</strong><small>{formatTime(entry.duration)}</small></span></label>)}</div></div>}
      </section>
      <section className="download-options"><div className="controls-panel"><label className="control"><span>DOWNLOAD TYPE</span><div className="segments"><button className={mode === "video" ? "selected" : ""} onClick={() => setMode("video")}>VIDEO</button><button className={mode === "audio" ? "selected" : ""} onClick={() => setMode("audio")}>AUDIO ONLY</button></div></label>
        {mode === "video" ? <><label className="control"><span>QUALITY</span><select value={quality} onChange={(event) => setQuality(event.target.value)}><option value="best">BEST AVAILABLE</option><option value="1080">UP TO 1080P</option><option value="720">UP TO 720P</option><option value="480">UP TO 480P</option></select></label><label className="control"><span>CONTAINER</span><select value={format} onChange={(event) => setFormat(event.target.value)}><option value="mp4">MP4 · COMMONLY COMPATIBLE</option><option value="webm">WEBM</option></select></label></> : <label className="control"><span>AUDIO FORMAT</span><select value={audioFormat} onChange={(event) => setAudioFormat(event.target.value)}><option value="mp3">MP3</option><option value="m4a">M4A</option><option value="wav">WAV</option><option value="flac">FLAC</option></select></label>}
        <div className="setting-row compact"><label>EMBED AVAILABLE METADATA</label><Toggle label="Embed available metadata" value={metadata} onChange={setMetadata} /></div><div className="setting-row compact"><label>SAVE THUMBNAIL<small>Off by default</small></label><Toggle label="Save thumbnail" value={thumbnail} onChange={setThumbnail} /></div>
        {!!info.subtitleLanguages.length && <fieldset className="subtitle-picker"><legend>AVAILABLE SUBTITLES</legend>{info.subtitleLanguages.map((language) => <label key={language}><input type="checkbox" checked={subtitles.includes(language)} onChange={() => setSubtitles((current) => current.includes(language) ? current.filter((item) => item !== language) : [...current, language])} />{language}</label>)}</fieldset>}
        <div className="advanced-box"><button onClick={() => setAdvanced(!advanced)}>ADVANCED SOURCE FORMAT <span>{advanced ? "−" : "+"}</span></button>{advanced && <div><label className="control"><span>EXACT EXTRACTOR FORMAT</span><select value={formatId} onChange={(event) => setFormatId(event.target.value)}><option value="">SMART AUTOMATIC</option>{visibleFormats.map((item) => <option key={item.formatId} value={item.formatId}>{item.label}{item.fileSize ? ` · ${formatBytes(item.fileSize)}` : ""}</option>)}</select></label><p className="control-note">Only format IDs reported by this analysis are offered. Combining arbitrary yt-dlp expressions is intentionally unavailable.</p></div>}</div>
        <button className="pixel-button primary start-button" onClick={() => void start(false)}>{info.isPlaylist ? `DOWNLOAD SELECTED (${selected.size})` : "ADD DOWNLOAD TO QUEUE"}</button>{info.isPlaylist && <button className="pixel-button secondary start-button" onClick={() => void start(true)}>DOWNLOAD ALL {info.entries.length} ITEMS</button>}{queued > 0 && <div className="notice success">✓ ADDED {queued} {queued === 1 ? "JOB" : "JOBS"} TO THE PROCESSING QUEUE</div>}
      </div></section>
    </div>}
    <div className="download-legal-foot">NO DRM OR LOGIN BYPASS · NO PRIVATE CONTENT ACCESS · SITE AVAILABILITY CAN CHANGE · CANCEL ACTIVE JOBS FROM THE PROCESSING QUEUE</div>
  </div>;
}
